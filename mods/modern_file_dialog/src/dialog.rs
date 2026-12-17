//! Shows the modern dialog with the settings of the old one.

use crate::text;
use std::env;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use windows::core::{w, Result, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Controls::Dialogs::{OFN_NOCHANGEDIR, OPENFILENAMEA};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Options that have the same value and meaning in both dialogs.
const SAME_OPTIONS: u32 = FOS_OVERWRITEPROMPT.0
    | FOS_NOVALIDATE.0
    | FOS_PATHMUSTEXIST.0
    | FOS_FILEMUSTEXIST.0
    | FOS_CREATEPROMPT.0
    | FOS_SHAREAWARE.0
    | FOS_NOREADONLYRETURN.0
    | FOS_NOTESTFILECREATE.0
    | FOS_NODEREFERENCELINKS.0;

/// Returns whether the player chose a file. An error means that the dialog
/// could not be shown, and that `settings` was not changed.
///
/// # Safety
/// `settings` must be valid for `GetOpenFileNameA`. It may be the older, shorter
/// version of the structure, so never read or write it as a whole.
pub unsafe fn show(kind: &GUID, settings: *mut OPENFILENAMEA) -> Result<bool> {
    use_up_mfc_hook();
    let _com = Com::start()?;
    let dialog: IFileDialog = CoCreateInstance(kind, None, CLSCTX_INPROC_SERVER)?;
    copy_settings(&dialog, settings)?;

    let owner = (*settings).hwndOwner;
    loop {
        match dialog.Show(Some(owner)) {
            Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => return Ok(false),
            result => result?,
        }
        if store_result(&dialog, settings)? {
            return Ok(true);
        }
        MessageBoxW(
            Some(owner),
            w!("The game can't use this name or folder. It is too long, or has characters the game doesn't know."),
            w!("CyberStorm"),
            MB_ICONWARNING,
        );
    }
}

unsafe fn copy_settings(dialog: &IFileDialog, settings: *const OPENFILENAMEA) -> Result<()> {
    // The folder change is ours to do, see `store_result`.
    let same = (*settings).Flags.0 & SAME_OPTIONS;
    dialog.SetOptions(FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | FILEOPENDIALOGOPTIONS(same))?;

    let filters = read_filters((*settings).lpstrFilter.0);
    let selected = (*settings).nFilterIndex.max(1);
    if !filters.is_empty() {
        let types: Vec<_> = filters
            .iter()
            .map(|(name, pattern)| COMDLG_FILTERSPEC {
                pszName: PCWSTR(name.as_ptr()),
                pszSpec: PCWSTR(pattern.as_ptr()),
            })
            .collect();
        dialog.SetFileTypes(&types)?;
        dialog.SetFileTypeIndex(selected)?;
    }

    // For a name typed without extension. Like the old dialog, prefer the
    // extension of the selected filter: the game says "cbm" for .cbs files too.
    if let Some(default) = text::read((*settings).lpstrDefExt.0) {
        let filter = filters.get(selected as usize - 1);
        let extension = filter.and_then(|(_, pattern)| filter_extension(pattern));
        dialog.SetDefaultExtension(&extension.unwrap_or(default))?;
    }

    if let Some(title) = text::read((*settings).lpstrTitle.0) {
        dialog.SetTitle(&title)?;
    }

    // The file name can include a folder, which then goes before the start folder.
    let file = text::read((*settings).lpstrFile.0).map(|f| PathBuf::from(f.to_os_string()));
    let file = file.as_deref();
    if let Some(name) = file.and_then(Path::file_name) {
        dialog.SetFileName(&HSTRING::from(name))?;
    }
    let file_folder = file.and_then(Path::parent).map(HSTRING::from);
    let start_folder = text::read((*settings).lpstrInitialDir.0);
    if let Some(folder) = file_folder.as_ref().and_then(|f| folder_item(f)) {
        dialog.SetFolder(&folder)?;
    } else if let Some(folder) = start_folder.as_ref().and_then(|f| folder_item(f)) {
        dialog.SetFolder(&folder)?;
    } else if let Ok(current) = env::current_dir() {
        // Only used until the player has chosen a folder once.
        if let Some(folder) = folder_item(&HSTRING::from(current.as_path())) {
            dialog.SetDefaultFolder(&folder)?;
        }
    }
    Ok(())
}

/// Fills in everything the old dialog would. Returns false, and changes
/// nothing, if the game can't handle the chosen path.
unsafe fn store_result(dialog: &IFileDialog, settings: *mut OPENFILENAMEA) -> Result<bool> {
    let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
    let path = name.to_hstring();
    CoTaskMemFree(Some(name.0.cast()));
    let path = PathBuf::from(path.to_os_string());

    let wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    let name_start = wide
        .iter()
        .rposition(|&c| c == u16::from(b'\\'))
        .map_or(0, |i| i + 1);
    let (Some(folder), Some(name)) = (
        text::to_game(&wide[..name_start]),
        text::to_game(&wide[name_start..]),
    ) else {
        return Ok(false);
    };
    let full = [folder.as_slice(), name.as_slice()].concat();
    let filter = dialog.GetFileTypeIndex()?;
    if !write((*settings).lpstrFile.0, (*settings).nMaxFile, &full) {
        return Ok(false);
    }

    (*settings).nFileOffset = folder.len() as u16;
    let dot = name.iter().rposition(|&c| c == b'.');
    (*settings).nFileExtension = dot.map_or(0, |dot| (folder.len() + dot + 1) as u16);
    write(
        (*settings).lpstrFileTitle.0,
        (*settings).nMaxFileTitle,
        &name,
    );
    // The game treats anything but filter 1 as if the player had cancelled.
    (*settings).nFilterIndex = filter;

    // The old dialog leaves the game in the chosen folder, unless told not to.
    if (*settings).Flags.0 & OFN_NOCHANGEDIR.0 == 0 {
        if let Some(folder) = path.parent() {
            let _ = env::set_current_dir(folder);
        }
    }
    Ok(true)
}

/// Writes a zero-terminated text if it fits into `size` bytes.
unsafe fn write(target: *mut u8, size: u32, text: &[u8]) -> bool {
    if target.is_null() || text.len() >= size as usize {
        return false;
    }
    target.copy_from_nonoverlapping(text.as_ptr(), text.len());
    *target.add(text.len()) = 0;
    true
}

/// Reads pairs of name and pattern, like "Saved games", "*.cbs". An empty name
/// ends the list.
unsafe fn read_filters(mut next: *const u8) -> Vec<(HSTRING, HSTRING)> {
    let mut filters = Vec::new();
    let mut read = || {
        let text = text::read(next)?;
        while *next != 0 {
            next = next.add(1);
        }
        next = next.add(1);
        Some(text)
    };
    while let (Some(name), Some(pattern)) = (read(), read()) {
        filters.push((name, pattern));
    }
    filters
}

/// "cbs" for "*.cbs", and nothing for "*.*".
fn filter_extension(pattern: &HSTRING) -> Option<HSTRING> {
    let pattern = pattern.to_string_lossy();
    let extension = pattern.split(';').next()?.strip_prefix("*.")?;
    let plain = !extension.is_empty() && !extension.contains(['*', '?']);
    plain.then(|| HSTRING::from(extension))
}

/// `None` if the folder doesn't exist.
fn folder_item(path: &HSTRING) -> Option<IShellItem> {
    if path.is_empty() {
        return None;
    }
    unsafe { SHCreateItemFromParsingName(path, None) }.ok()
}

/// CWARSDLL.DLL is built with MFC, which attaches itself to the next window
/// this thread creates, expecting that to be the old dialog. Give it a window
/// of our own, so it stays away from the windows of the modern dialog.
unsafe fn use_up_mfc_hook() {
    let window = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        w!("STATIC"),
        None,
        WS_POPUP,
        0,
        0,
        0,
        0,
        None::<HWND>,
        None,
        None,
        None,
    );
    if let Ok(window) = window {
        let _ = DestroyWindow(window);
    }
}

/// COM, which the modern dialog needs, for as long as this value exists.
struct Com;

impl Com {
    fn start() -> Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
