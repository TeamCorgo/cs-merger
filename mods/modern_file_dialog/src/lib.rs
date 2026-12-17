//! Modern File Dialog: load and save dialogs open as the modern Windows file
//! dialog instead of the 1990s one.
//!
//! The game asks CWARSDLL.DLL for a file, which asks Windows through the two
//! functions below. We answer those in the same way Windows would, so the game
//! doesn't notice the difference.

mod dialog;
mod text;

use injector_api::hooks;
use windows::core::GUID;
use windows::Win32::UI::Controls::Dialogs::{
    OFN_ALLOWMULTISELECT, OFN_ENABLETEMPLATE, OFN_ENABLETEMPLATEHANDLE, OPENFILENAMEA,
};
use windows::Win32::UI::Shell::{FileOpenDialog, FileSaveDialog};

// original function => replacement
hooks! {
    "GetOpenFileNameA" in "comdlg32.dll": extern "system" fn get_open_file_name(settings: *mut OPENFILENAMEA) -> i32
        => open_file;
    "GetSaveFileNameA" in "comdlg32.dll": extern "system" fn get_save_file_name(settings: *mut OPENFILENAMEA) -> i32
        => save_file;
}

extern "system" fn open_file(settings: *mut OPENFILENAMEA) -> i32 {
    match unsafe { show_modern(&FileOpenDialog, settings) } {
        Some(chosen) => chosen.into(),
        None => unsafe { original::get_open_file_name(settings) },
    }
}

extern "system" fn save_file(settings: *mut OPENFILENAMEA) -> i32 {
    match unsafe { show_modern(&FileSaveDialog, settings) } {
        Some(chosen) => chosen.into(),
        None => unsafe { original::get_save_file_name(settings) },
    }
}

/// Returns whether the player chose a file, or `None` if the modern dialog
/// can't be used and the old one is needed.
unsafe fn show_modern(kind: &GUID, settings: *mut OPENFILENAMEA) -> Option<bool> {
    // The game doesn't use these, and they work differently in the modern dialog.
    let unsupported = OFN_ALLOWMULTISELECT | OFN_ENABLETEMPLATE | OFN_ENABLETEMPLATEHANDLE;
    if settings.is_null() || (*settings).Flags.0 & unsupported.0 != 0 {
        return None;
    }
    dialog::show(kind, settings).ok()
}
