//! The game uses the old one-byte Windows text, the modern dialog uses UTF-16.

use std::ffi::{c_char, CStr};
use windows::core::HSTRING;
use windows::Win32::Globalization::{
    MultiByteToWideChar, WideCharToMultiByte, CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS,
};

/// Reads a zero-terminated text. `None` if there is none or it is empty.
pub unsafe fn read(text: *const u8) -> Option<HSTRING> {
    if text.is_null() || *text == 0 {
        return None;
    }
    Some(from_game(CStr::from_ptr(text.cast::<c_char>()).to_bytes()))
}

fn from_game(text: &[u8]) -> HSTRING {
    let flags = MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0);
    unsafe {
        let length = MultiByteToWideChar(CP_ACP, flags, text, None);
        let mut wide = vec![0; length as usize];
        MultiByteToWideChar(CP_ACP, flags, text, Some(&mut wide));
        HSTRING::from_wide(&wide)
    }
}

/// `None` if the text has characters that the game can't handle.
pub fn to_game(text: &[u16]) -> Option<Vec<u8>> {
    let bytes = unsafe {
        let length = WideCharToMultiByte(CP_ACP, 0, text, None, None, None);
        let mut bytes = vec![0; length as usize];
        WideCharToMultiByte(CP_ACP, 0, text, Some(&mut bytes), None, None);
        bytes
    };
    // Windows silently swaps unknown characters for others, so compare.
    (*from_game(&bytes) == *text).then_some(bytes)
}
