//! In Herc Upgrade, the , and . keys and the < and > buttons switch to the
//! previous and next Herc in the fleet, wrapping around at either end.
//!
//! The game has no way to do this, so we do what Done and Herc Manage would do
//! together: keep the changes, close the screen, select the other Herc and open
//! the screen again for it.

use crate::game::{self, HercUpgradeScreen, COMMA, PERIOD};
use crate::{buttons, original, settings};
use std::sync::atomic::{AtomicU8, Ordering};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyA, MAPVK_VSC_TO_VK,
};

/// Returns the button that was used this frame, or 0.
pub extern "C" fn switch_herc_or_handle_input(screen: HercUpgradeScreen) -> u32 {
    unsafe {
        buttons::show_or_hide(screen);

        let step = match new_press() {
            Some(COMMA) => -1,
            Some(PERIOD) => 1,
            _ => 0,
        };
        if step != 0 && settings::HERC_UPGRADE_KEYS.get() && screen.shows_herc() {
            switch_herc(screen, step);
            return 0;
        }

        let result = original::handle_herc_upgrade_input(screen);
        if let Some(step) = buttons::step_of(screen, result) {
            if screen.shows_herc() {
                switch_herc(screen, step);
            }
            return 0;
        }
        buttons::show_help(screen);
        result
    }
}

/// The scan code of the last key that switched the Herc, while it is held
/// down. 0 if there is none.
static HELD_KEY: AtomicU8 = AtomicU8::new(0);

/// The key of this frame, if it is , or . and not a repeat of a key that is
/// still held down. Windows repeats a held key, which would race through the
/// fleet. The mouse's side buttons don't repeat, and don't hold the key down.
unsafe fn new_press() -> Option<u8> {
    let held = HELD_KEY.load(Ordering::Relaxed);
    if held != 0 && !is_down(held) {
        HELD_KEY.store(0, Ordering::Relaxed);
    }
    let key = game::key_of_this_frame();
    if key != COMMA && key != PERIOD {
        return None;
    }
    if key == HELD_KEY.load(Ordering::Relaxed) {
        return None;
    }
    HELD_KEY.store(key, Ordering::Relaxed);
    Some(key)
}

/// Whether the key with this scan code is down on the keyboard right now.
unsafe fn is_down(scan_code: u8) -> bool {
    let code = MapVirtualKeyA(scan_code.into(), MAPVK_VSC_TO_VK);
    GetAsyncKeyState(code as i32) as u16 & 0x8000 != 0
}

/// Opens the screen again for the Herc `step` places further in the fleet.
unsafe fn switch_herc(screen: HercUpgradeScreen, step: i32) {
    let count = game::herc_count();
    if count < 2 {
        return;
    }
    let herc = (i32::from(screen.herc()) + step).rem_euclid(count);

    // What Done does: keep the changes, and close the screen.
    let input = screen.input();
    screen.keep_changes();
    screen.close();

    // What Herc Manage does to open the screen: select the Herc, and open the
    // screen with its chassis.
    game::select_herc(herc as u8);
    screen.open(input, game::chassis_of(herc));
}
