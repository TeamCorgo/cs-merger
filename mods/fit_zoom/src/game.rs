//! The game's own variables and functions that we use.

use std::ffi::c_void;
use std::mem::transmute;
use windows_sys::Win32::Graphics::Gdi::HDC;

/// A number in the game's memory.
pub struct Var(usize);

impl Var {
    pub unsafe fn get(&self) -> i32 {
        (self.0 as *const i32).read_volatile()
    }

    pub unsafe fn set(&self, value: i32) {
        (self.0 as *mut i32).write_volatile(value);
    }
}

/// Position on the screen and size of the inside of the game's window.
pub const WINDOW_X: Var = Var(0x0051_2548);
pub const WINDOW_Y: Var = Var(0x0051_254C);
const WINDOW_WIDTH: Var = Var(0x0051_2550);
const WINDOW_HEIGHT: Var = Var(0x0051_2554);

/// Whether battles use the whole window.
pub const WINDOW_SIZED_BATTLES: Var = Var(0x0051_25B8);

/// How the game itself would place its picture in the window: at its own size,
/// or enlarged.
pub const VIEWPORT_MODE: Var = Var(0x0051_2568);

/// Size of the picture that the game draws.
pub const PICTURE_WIDTH: Var = Var(0x0051_38AC);
pub const PICTURE_HEIGHT: Var = Var(0x0051_38B0);

/// Where that picture goes in the window, and how big it is there.
pub const DRAWN_X: Var = Var(0x0051_38C8);
pub const DRAWN_Y: Var = Var(0x0051_38CC);
pub const DRAWN_WIDTH: Var = Var(0x0051_38D0);
pub const DRAWN_HEIGHT: Var = Var(0x0051_38D4);
pub const ADJUST_MOUSE: Var = Var(0x0051_38D8);

/// The game's picture and the window it belongs to.
#[repr(C)]
pub struct Surface {
    _unknown: [u32; 2],
    pub window: HDC,
    pub picture: HDC,
}

/// The game's main window.
pub unsafe fn window() -> *mut c_void {
    (0x0051_253C as *const *mut c_void).read_volatile()
}

pub unsafe fn is_scaled() -> bool {
    DRAWN_WIDTH.get() != PICTURE_WIDTH.get() || DRAWN_HEIGHT.get() != PICTURE_HEIGHT.get()
}

/// Width and height of the window, without the line of help text if it is on.
pub unsafe fn space_for_picture() -> (i32, i32) {
    let help_line_height: extern "C" fn() -> i32 = transmute(0x0047_65E6_usize);
    (WINDOW_WIDTH.get(), WINDOW_HEIGHT.get() - help_line_height())
}

type MciSendString = extern "system" fn(*const u8, *mut u8, u32, *const c_void) -> u32;

/// The movie function the game itself uses, from its table of imports.
pub unsafe fn mci_send_string() -> MciSendString {
    (0x0051_50A4 as *const MciSendString).read()
}
