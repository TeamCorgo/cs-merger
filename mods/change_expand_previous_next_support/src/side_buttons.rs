//! The mouse's Back and Forward side buttons act like the , and . keys.
//!
//! The game's window only knows the left and right buttons, so Windows handles
//! the side buttons itself. We hand the game the messages of a key press
//! instead, the same ones it gets from the keyboard, and each screen reacts as
//! it already does.

use crate::game::{COMMA, PERIOD};
use crate::{original, settings};
use std::ffi::c_void;

/// Windows' messages for the side buttons, which have the button in the high
/// half of `w`.
const WM_XBUTTONDOWN: u32 = 0x020B;
const WM_XBUTTONUP: u32 = 0x020C;
const XBUTTON1: usize = 1; // Back
const XBUTTON2: usize = 2; // Forward

/// Windows' messages for a key.
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;

/// A key as the game sees it. Its screens recognise a key by its scan code or
/// by its character, so the game gets both.
struct Key {
    /// Windows' virtual key code.
    code: usize,
    scan_code: u8,
    character: u8,
}

const COMMA_KEY: Key = Key {
    code: 0xBC,
    scan_code: COMMA,
    character: b',',
};

const PERIOD_KEY: Key = Key {
    code: 0xBE,
    scan_code: PERIOD,
    character: b'.',
};

pub extern "system" fn handle_side_buttons(
    window: *mut c_void,
    message: u32,
    w: usize,
    l: isize,
) -> isize {
    let key = match (message, w >> 16) {
        _ if !settings::MOUSE_SIDE_BUTTONS.get() => None,
        (WM_XBUTTONDOWN | WM_XBUTTONUP, XBUTTON1) => Some(COMMA_KEY),
        (WM_XBUTTONDOWN | WM_XBUTTONUP, XBUTTON2) => Some(PERIOD_KEY),
        _ => None,
    };
    let Some(key) = key else {
        return unsafe { original::handle_message(window, message, w, l) };
    };
    unsafe {
        if message == WM_XBUTTONDOWN {
            press(window, &key);
        } else {
            release(window, &key);
        }
    }
    // Tells Windows that the button was handled, so it doesn't also send the
    // command for Back or Forward.
    1
}

/// What the game gets when a key goes down: the key, and then the character
/// that Windows makes of it.
unsafe fn press(window: *mut c_void, key: &Key) {
    let once = 1 | isize::from(key.scan_code) << 16;
    original::handle_message(window, WM_KEYDOWN, key.code, once);
    original::handle_message(window, WM_CHAR, key.character.into(), once);
}

unsafe fn release(window: *mut c_void, key: &Key) {
    // Bit 30: the key was down. Bit 31: it is going up.
    let up = 1 | isize::from(key.scan_code) << 16 | 0xC000_0000_u32 as i32 as isize;
    original::handle_message(window, WM_KEYUP, key.code, up);
}
