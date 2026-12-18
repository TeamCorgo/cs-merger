//! The game's own data and functions that we use.

use std::mem::transmute;
use std::ptr::null;

/// Where the game draws the animations of the base before they reach the screen.
const BACK_BUFFER: usize = 0x0051_1948;

/// Which station's side panel is on the screen in the Bio Room, or 0 for none.
pub unsafe fn side_panel() -> u8 {
    (0x004A_FFBC as *const u8).read_volatile()
}

/// One of the game's animation players.
pub struct Flic(pub *mut u8);

impl Flic {
    /// Plays all of the animation now, without its sounds.
    pub unsafe fn play_to_end(&self) {
        const AT_MOST: usize = 2000;
        self.mute();
        for _ in 0..AT_MOST {
            // The time the next picture is due. 0 means now.
            self.0.add(0x48).cast::<u32>().write_unaligned(0);
            let playing = self.0.add(0x50).cast::<i32>().read_unaligned() != 0;
            if !playing || self.next_picture() & FINISHED != 0 {
                break;
            }
        }
    }

    /// Game function SetFlicSoundCues, with no sounds.
    unsafe fn mute(&self) {
        let function: extern "C" fn(*mut u8, *const u16) = transmute(0x0042_670D_usize);
        function(self.0, null());
    }

    /// Game function UpdateFlicAnimation. Returns flags.
    unsafe fn next_picture(&self) -> u32 {
        let function: extern "C" fn(*mut u8, usize) -> u32 = transmute(0x0042_6B21_usize);
        function(self.0, BACK_BUFFER)
    }
}

const FINISHED: u32 = 4;
