//! Entry point for all mods. Windows loads this DLL together with the game
//! because the patcher added it to the game's imports.

// The linker mentions that it found DllMain under its 32-bit name, which is harmless.
#![allow(linker_messages)]

mod config;
mod hook;
mod mods;
mod patch;
mod registry;

use std::ffi::c_void;
use std::ptr::null;
use std::sync::atomic::{AtomicUsize, Ordering};
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

/// Where the game must be in memory for the addresses in our hooks to be right.
const GAME_BASE: usize = 0x0040_0000;

/// The first function the game runs. Hooking it lets us load the mods before
/// any other game code.
const GAME_STARTUP: usize = 0x0048_38C1;
static ORIGINAL_STARTUP: AtomicUsize = AtomicUsize::new(0);

/// The patched exe imports this, which is what makes Windows load the DLL.
#[no_mangle]
pub extern "C" fn InjectorVersion() -> u32 {
    1
}

/// Windows calls this while it is still loading DLLs, when loading more DLLs or
/// showing windows can freeze the game. So only arrange for `start` to run later.
///
/// Returning 0 stops the game from starting.
#[no_mangle]
extern "system" fn DllMain(_: HMODULE, reason: u32, _: *mut c_void) -> i32 {
    if reason != DLL_PROCESS_ATTACH {
        return 1;
    }
    let ready = unsafe {
        GetModuleHandleW(null()) as usize == GAME_BASE
            && hook::install(GAME_STARTUP, start as *const (), &ORIGINAL_STARTUP).is_ok()
    };
    ready.into()
}

/// Runs in place of the game's startup code, then hands over to it.
extern "C" fn start() {
    mods::load_enabled();

    let original: extern "C" fn() =
        unsafe { std::mem::transmute(ORIGINAL_STARTUP.load(Ordering::Relaxed)) };
    original();
}
