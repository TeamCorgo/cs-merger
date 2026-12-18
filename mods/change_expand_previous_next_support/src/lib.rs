//! Expand Previous/Next Support: the , and . keys choose the previous and next unit on
//! more screens, and the mouse's Back and Forward side buttons act like them.
//! Herc Upgrade also gets < and > buttons for it. Each of the three can be
//! switched off in `settings.toml`.
//!
//! - In battle they choose the previous or next unit, and in the Bio Room the
//!   pilot. The game already does this for the keys.
//! - In Herc Upgrade they switch to the previous or next Herc. The game doesn't
//!   do this on its own.

mod buttons;
mod game;
mod herc_upgrade;
mod settings;
mod side_buttons;

use buttons::open_with_buttons;
use game::HercUpgradeScreen;
use herc_upgrade::switch_herc_or_handle_input;
use injector_api::hooks;
use side_buttons::handle_side_buttons;
use std::ffi::c_void;

// original => replacement
hooks! {
    // Game function MainWndProc: handles the messages that Windows sends to the
    // game's window.
    0x0047_97F4: extern "system" fn handle_message(window: *mut c_void, message: u32, w: usize, l: isize) -> isize
        => handle_side_buttons;
    // Game function HandleHercUpgradeInput: handles the mouse and keys on the
    // Herc Upgrade screen, once a frame. Returns the button that was used, or 0.
    0x0041_99E8: extern "C" fn handle_herc_upgrade_input(screen: HercUpgradeScreen) -> u32
        => switch_herc_or_handle_input;
    // Game function OpenHercUpgradeScreen: opens Herc Upgrade for the Herc that
    // is selected in Herc Manage, with the chassis of that Herc.
    0x0041_94C4: extern "C" fn open_herc_upgrade_screen(screen: HercUpgradeScreen, input: *mut c_void, chassis: u32)
        => open_with_buttons;
}
