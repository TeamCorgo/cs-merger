//! The game's own data and functions that we use.

use std::ffi::{c_char, c_void, CStr};
use std::mem::transmute;
use std::ptr::null_mut;

/// The scan codes of the , and . keys.
pub const COMMA: u8 = 0x33;
pub const PERIOD: u8 = 0x34;

/// The scan code of the key that the game took from its queue this frame, or 0.
pub unsafe fn key_of_this_frame() -> u8 {
    (0x004B_B780 as *const u32).read_volatile() as u8
}

/// The game's data isn't always aligned.
unsafe fn read<T: Copy>(data: *mut u8, offset: usize) -> T {
    data.add(offset).cast::<T>().read_unaligned()
}

/// The Herc Upgrade screen (always the one at 0x004B700C).
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct HercUpgradeScreen(*mut u8);

impl HercUpgradeScreen {
    /// The game's mouse and keys for the screen. Null while it is closed.
    pub unsafe fn input(self) -> *mut c_void {
        read(self.0, 0x10)
    }

    /// Whether the screen is open and shows the Herc: not the shop, a question
    /// or a message.
    pub unsafe fn shows_herc(self) -> bool {
        const OPENED: u8 = 1;
        const MAIN_VIEW: u8 = 2;
        let mode: u8 = read(self.0, 0x1A2);
        !self.input().is_null() && (mode == OPENED || mode == MAIN_VIEW)
    }

    /// The Herc's place in the fleet, from 0.
    pub unsafe fn herc(self) -> u8 {
        read(self.0, 0x3DC)
    }

    /// Game function CommitHercUpgradeChanges: keeps the changes, as Done does.
    pub unsafe fn keep_changes(self) {
        let function: extern "C" fn(HercUpgradeScreen) = transmute(0x0041_B539_usize);
        function(self);
    }

    /// Game function CloseHercUpgradeScreen.
    pub unsafe fn close(self) {
        let function: extern "C" fn(HercUpgradeScreen) -> i32 = transmute(0x0041_9875_usize);
        function(self);
    }

    /// Game function OpenHercUpgradeScreen: opens the screen for the Herc that is
    /// selected in Herc Manage.
    pub unsafe fn open(self, input: *mut c_void, chassis: u8) {
        let function: extern "C" fn(HercUpgradeScreen, *mut c_void, u32) =
            transmute(0x0041_94C4_usize);
        function(self, input, chassis.into());
    }

    /// The screen's table of controls, which the game draws, hit-tests and passes
    /// the mouse to.
    pub unsafe fn controls(self) -> *mut *mut u8 {
        read(self.0, 0x14)
    }

    pub unsafe fn set_controls(self, table: *mut *mut u8, count: usize) {
        self.0
            .add(0x14)
            .cast::<*mut *mut u8>()
            .write_unaligned(table);
        self.0.add(0x1C).cast::<u32>().write_unaligned(count as u32);
    }

    /// Game function InvalidateShellScreenControls: has the game draw every
    /// control again the next time it draws the screen.
    pub unsafe fn invalidate_controls(self) {
        let function: extern "C" fn(HercUpgradeScreen) = transmute(0x0042_5F1C_usize);
        function(self);
    }

    /// The place in the table of the control under the mouse this frame, or -1.
    pub unsafe fn control_under_mouse(self) -> u32 {
        read(self.0, 0x4C5)
    }
}

/// Game function LoadResourceFile: a file of the game's data, or null.
pub unsafe fn load_resource(name: &CStr) -> *mut u8 {
    const RESOURCES: usize = 0x0051_1ECC;
    const NOT_FATAL: u32 = 0;
    let function: extern "C" fn(usize, *const c_char, u32, *mut u8, u32) -> *mut u8 =
        transmute(0x0047_C920_usize);
    function(RESOURCES, name.as_ptr(), NOT_FATAL, null_mut(), 0)
}

/// The width and height of an image in a file of images (`.bmx`).
pub unsafe fn image_size(images: *const u8, image: i32) -> (i32, i32) {
    let header = images.add(4 + image as usize * 12);
    let width = header.add(4).cast::<u16>().read_unaligned();
    let height = header.add(6).cast::<u16>().read_unaligned();
    (width.into(), height.into())
}

/// Game function InitPixelHitButton: a button that is its image, and reacts to
/// the mouse only on its pixels. It gives its result when the mouse button is
/// let go on it, and has no key.
pub unsafe fn init_pixel_button(control: *mut u8, image: i32) {
    let function: extern "C" fn(*mut u8, i32, i32, u32) = transmute(0x0045_3800_usize);
    function(control, image, 0, 0);
}

/// The images that the game's controls draw.
const GUI_IMAGES: usize = 0x004B_B748;

pub unsafe fn gui_images() -> *mut u8 {
    (GUI_IMAGES as *const *mut u8).read_volatile()
}

pub unsafe fn set_gui_images(images: *mut u8) {
    (GUI_IMAGES as *mut *mut u8).write_volatile(images);
}

/// The number of the text of the first control while the game draws a screen.
/// Each control's label is the text after the one before.
const FIRST_LABEL: usize = 0x004B_B75C;

pub unsafe fn first_label() -> i32 {
    (FIRST_LABEL as *const i32).read_volatile()
}

pub unsafe fn set_first_label(number: i32) {
    (FIRST_LABEL as *mut i32).write_volatile(number);
}

/// A control's flags. Three of them hide the control: the game neither draws it
/// nor passes it the mouse.
unsafe fn flags(control: *mut u8) -> *mut u32 {
    control.add(0x14).cast()
}

const HIDDEN: u32 = 0x00E0_0000;

/// Shows the control if it was hidden, and has the game draw it again the next
/// time it draws the screen's controls, even if nothing about it changed.
pub unsafe fn show_control(control: *mut u8) {
    let flags = flags(control);
    flags.write(flags.read() & !HIDDEN);
    // Not drawn yet.
    let drawn = control.add(0x17);
    drawn.write(drawn.read() & !1);
}

/// Hides the control the way the game hides its own, and puts the screen's
/// background back where it was. Returns whether it was shown until now.
pub unsafe fn hide_control(control: *mut u8) -> bool {
    const SCREEN: usize = 0x0051_3888;
    const SCREEN_CHANGES: usize = SCREEN + 0x94;
    const BACKGROUND: i32 = 1;
    const FRONT: i32 = 0;

    let flags = flags(control);
    if flags.read() & HIDDEN != 0 {
        return false;
    }
    flags.write(flags.read() & !HIDDEN | 0x00A0_0000);

    let place = control.cast::<i32>();
    let (x, y, width, height) = (
        place.read(),
        place.add(1).read(),
        place.add(2).read(),
        place.add(3).read(),
    );
    // Game functions CopyBufferRect and AddDirtyRectXYWH.
    let copy: extern "C" fn(usize, i32, i32, i32, i32, i32, i32, i32, i32) =
        transmute(0x0047_BEA0_usize);
    let changed: extern "C" fn(usize, i32, i32, i32, i32) = transmute(0x0047_AC80_usize);
    copy(SCREEN, BACKGROUND, FRONT, x, y, x, y, width, height);
    changed(SCREEN_CHANGES, x, y, width, height);
    true
}

/// The Herc Upgrade screen's help: the line at the bottom of the screen, and the
/// help after a click with the right mouse button.
const HELP: usize = 0x004B_6D04;

/// Shows our own text on the line of help at the bottom of the screen, instead
/// of the text that the game would choose for the control under the mouse.
pub unsafe fn show_status(text: &CStr) {
    const NONE: i32 = -1;
    ((HELP + 0x20) as *mut i32).write_volatile(NONE);
    // Game function SetStatusTextString.
    let function: extern "C" fn(*const c_char) = transmute(0x0047_62C5_usize);
    function(text.as_ptr());
}

/// Whether the right mouse button was clicked this frame. The game then won't
/// show its own help for it.
pub unsafe fn take_right_click() -> bool {
    let clicked = (HELP + 0x24) as *mut i32;
    let was = clicked.read_volatile() != 0;
    clicked.write_volatile(0);
    was
}

/// Game function ShowMessageViaUiDll: a box with the text and a Done button.
pub unsafe fn show_message(text: &CStr) {
    let function: extern "C" fn(*const c_char) = transmute(0x0047_7295_usize);
    function(text.as_ptr());
}

/// The copy of the player's company that the base screens change, until the
/// player keeps the changes.
const WORKING_COMPANY: usize = 0x004A_70B8;

/// The number of Hercs in the fleet.
pub unsafe fn herc_count() -> i32 {
    ((WORKING_COMPANY + 0x6FC3) as *const i32).read_unaligned()
}

/// Selects the Herc in Herc Manage, by its place in the fleet from 0.
pub unsafe fn select_herc(herc: u8) {
    const HERC_MANAGE_SCREEN: usize = 0x004B_5B50;
    ((HERC_MANAGE_SCREEN + 0x50) as *mut u8).write_volatile(herc);
}

/// Game functions GetHercByIndex and GetHercChassisId: the chassis of a Herc,
/// by its place in the fleet from 0.
pub unsafe fn chassis_of(herc: i32) -> u8 {
    let herc_by_index: extern "C" fn(usize, i32) -> *const u8 = transmute(0x0043_C40E_usize);
    let chassis_id: extern "C" fn(*const u8) -> u32 = transmute(0x0043_9D02_usize);
    // The game counts its Hercs from 1.
    chassis_id(herc_by_index(WORKING_COMPANY, herc + 1)) as u8
}
