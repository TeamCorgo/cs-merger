//! Skip Load Confirmations: loading a saved game goes straight to the base or the
//! battle, without a box that says it worked.

use injector_api::hooks;
use std::ffi::{c_char, CStr};

/// Both messages after loading start with this. The rest is either "Returning to
/// Herc Base." or "Entering the battlefield."
const LOADED: &str = "Game loaded successfully.";

// original => replacement
hooks! {
    // Game function ShowMessageViaUiDll: shows a box with a message and a Done button.
    0x0047_7295: extern "C" fn show_message(text: *const c_char)
        => show_message_unless_loaded;
}

extern "C" fn show_message_unless_loaded(text: *const c_char) {
    if !says_loaded(text) {
        unsafe { original::show_message(text) };
    }
}

fn says_loaded(text: *const c_char) -> bool {
    if text.is_null() {
        return false;
    }
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().contains(LOADED)
}
