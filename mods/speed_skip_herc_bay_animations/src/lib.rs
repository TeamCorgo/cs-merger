//! Skip Herc Bay Animations: the intros of the Herc Manage and Herc Buy screens, and
//! the doors of the Bio Room's stations, finish at once.

mod game;

use game::Flic;
use injector_api::{hooks, patches};

/// In each place below, the game asks "is the detail level 50 or lower?" with
/// `cmp [detail], 50` and then a `jle` (0x7E) to its low-detail path, which shows the
/// finished screen without the animation. The mod makes that jump a `jmp` (0xEB), so
/// it is always taken. These are the last byte of the `cmp`, the jump, its distance,
/// and the first byte of the next instruction.
const fn always_low_detail(original: [u8; 4]) -> (u32, u32) {
    let jump = [original[0], 0xEB, original[2], original[3]];
    (u32::from_le_bytes(original), u32::from_le_bytes(jump))
}

const MANAGE_START: (u32, u32) = always_low_detail([0x32, 0x7E, 0x16, 0x68]);
const MANAGE_FINISH: (u32, u32) = always_low_detail([0x32, 0x7E, 0x66, 0x68]);
const BUY_FINISH: (u32, u32) = always_low_detail([0x32, 0x7E, 0x21, 0x68]);

// address: original => replacement
patches! {
    // AnimateHercManageScreen: draws the finished picture instead of the intro.
    0x0041_886E: MANAGE_START.0 => MANAGE_START.1;
    // CompleteHercManageIntroAnimation: goes on without waiting for the intro.
    0x0041_8782: MANAGE_FINISH.0 => MANAGE_FINISH.1;
    // FinishHercBuyIntro: stops the intro and draws the finished screen.
    0x0041_6DAC: BUY_FINISH.0 => BUY_FINISH.1;
}

// original => replacement
hooks! {
    // Game function AnimateBioRoom: plays the room, and waits for a station's door to
    // finish opening or closing.
    0x0040_C8F1: extern "C" fn animate_bio_room(room: *mut u8) => animate_bio_room_fast;
}

/// What the Bio Room is doing, by station: Biovat, Medvat, VR Training and Link.
const DOOR_OPENING: [u32; 4] = [0x01, 0x04, 0x10, 0x40];
const DOOR_CLOSING: [u32; 4] = [0x03, 0x0C, 0x30, 0xC0];

/// The doors can't just be skipped: each one paints the station and the room, and the
/// next animation only draws changes on top. So the mod plays the whole door in this
/// one frame, without sound, and the original then sees it finished.
extern "C" fn animate_bio_room_fast(room: *mut u8) {
    unsafe {
        let state = room.add(0x56).cast::<u32>().read_unaligned();
        let door = Flic(room.add(0x74));
        // A station's side panel slides away while its door closes, and the next
        // station waits for that. Until it has gone, the door closes as normal.
        let panel_gone = game::side_panel() == 0;
        if DOOR_OPENING.contains(&state) || (DOOR_CLOSING.contains(&state) && panel_gone) {
            door.play_to_end();
        }
        original::animate_bio_room(room);
    }
}
