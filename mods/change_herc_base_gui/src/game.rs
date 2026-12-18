//! The game's own data and functions that we use.

use std::ffi::{c_char, c_void, CStr};
use std::mem::transmute;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMenuState, PostMessageA, MF_BYCOMMAND, MF_DISABLED, MF_GRAYED, WM_COMMAND,
};

/// The game's data isn't always aligned.
unsafe fn read<T: Copy>(data: *mut u8, offset: usize) -> T {
    data.add(offset).cast::<T>().read_unaligned()
}

/// The Herc Base screen (always the one at 0x004AEBE0).
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct MainMenuScreen(*mut u8);

impl MainMenuScreen {
    /// The game's mouse and keys for the screen. Null while it is closed.
    pub unsafe fn input(self) -> *mut c_void {
        read(self.0, 0x10)
    }

    /// The screen's table of controls, which the game draws, hit-tests and passes
    /// the mouse to.
    pub unsafe fn controls(self) -> *mut *mut u8 {
        read(self.0, 0x14)
    }

    pub unsafe fn control_count(self) -> usize {
        read::<u32>(self.0, 0x1C) as usize
    }

    pub unsafe fn set_controls(self, table: *mut *mut u8, count: usize) {
        self.0
            .add(0x14)
            .cast::<*mut *mut u8>()
            .write_unaligned(table);
        self.0.add(0x1C).cast::<u32>().write_unaligned(count as u32);
    }

    /// Game function InvalidateShellScreenControls: has the game draw every
    /// control again.
    pub unsafe fn invalidate_controls(self) {
        let function: extern "C" fn(MainMenuScreen) = transmute(0x0042_5F1C_usize);
        function(self);
    }

    /// Draws the status box again, with the counts of Hercs, Bioderms and linked
    /// Hercs. The same as the game's own Special > AutoLink does after linking.
    pub unsafe fn refresh_status(self) {
        // Game functions RefreshMainMenuStatusText, SetDrawColors and
        // OutlineSurfaceBox.
        let refresh: extern "C" fn(MainMenuScreen) = transmute(0x0040_79B5_usize);
        let colours: extern "C" fn(usize, i32, i32) = transmute(0x0047_B930_usize);
        let outline: extern "C" fn(usize, i32, i32, i32, i32) = transmute(0x0047_BAD0_usize);
        refresh(self);
        self.invalidate_controls();
        // Draw anywhere on the screen.
        let bounds = (SCREEN + 0x84) as *const [i32; 4];
        let clip = (SCREEN + 0x74) as *mut [i32; 4];
        clip.write(bounds.read());
        colours(SCREEN, 0xC4, 0xC4);
        outline(SCREEN, 0x25C, 0x81, 0x19, 0x0B);
    }

    /// Game function GetShellScreenClickedControl: the place in the table of the
    /// control under the mouse, or -1.
    pub unsafe fn control_under_mouse(self) -> i32 {
        const MOUSE: usize = 0x004B_B78C;
        let function: extern "C" fn(MainMenuScreen, usize) -> i32 = transmute(0x0042_604D_usize);
        function(self, MOUSE)
    }
}

/// The picture of the screen, which the game draws into.
const SCREEN: usize = 0x0051_3888;

/// Whether the game is a single-player career.
pub unsafe fn is_single_player() -> bool {
    const GAME_MODE: usize = 0x004C_9772;
    const CAREER: u32 = 1;
    (GAME_MODE as *const u32).read_unaligned() == CAREER
}

/// Game function GetTextWidth: the width of the text in one of the game's
/// fonts, or `None` if that font isn't loaded.
pub unsafe fn text_width(font: u8, text: &CStr) -> Option<i32> {
    const FONTS: usize = 0x0048_F368;
    let font = (FONTS as *const *const *const c_void)
        .add(font.into())
        .read();
    if font.is_null() || font.read().is_null() {
        return None;
    }
    let function: extern "C" fn(*const *const c_void, *const c_char) -> i32 =
        transmute(0x0047_CC10_usize);
    Some(function(font, text.as_ptr()))
}

/// A control's flags. Three of them say how it is shown: hidden is 5.
unsafe fn flags(control: *mut u8) -> *mut u32 {
    control.add(0x14).cast()
}

const DISPLAY: u32 = 0x00E0_0000;
const HIDDEN: u32 = 0x00A0_0000;

pub unsafe fn is_hidden(control: *mut u8) -> bool {
    flags(control).read() & DISPLAY == HIDDEN
}

/// Shown as usual: not hidden, and not highlighted either. The game only lets
/// the mouse use a control that is.
pub unsafe fn is_shown(control: *mut u8) -> bool {
    flags(control).read() & DISPLAY == 0
}

pub unsafe fn hide(control: *mut u8) {
    let flags = flags(control);
    flags.write(flags.read() & !DISPLAY | HIDDEN);
}

/// Shows the control, and has the game draw it again.
pub unsafe fn show(control: *mut u8) {
    let flags = flags(control);
    flags.write(flags.read() & !DISPLAY);
    // Not drawn yet.
    let drawn = control.add(0x17);
    drawn.write(drawn.read() & !1);
}

/// The Herc Base screen's help: the line at the bottom of the screen, and the
/// help after a click with the right mouse button.
const HELP: usize = 0x004A_E928;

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

/// The player's company in a career.
const COMPANY: usize = 0x004C_934C;

/// A box with the text, a scroll bar if the text is too long for it, and Yes
/// and No buttons. Returns whether the player chose Yes.
///
/// The same as game function AskYesNoViaUiDll, but with the scrolling box of
/// CWARSDLL.DLL (`CWDLL_MessageBoxScroll`), which the game only uses for long
/// texts with a Done button. Its buttons come from the same code as those of
/// the box that AskYesNoViaUiDll uses, so type 4 gives Yes and No there too.
pub unsafe fn ask_yes_no_scrolling(text: &CStr) -> bool {
    const YES_NO: u32 = 4;
    const NO_TIME_LIMIT: i32 = 0;
    const YES: u32 = 6;
    const CLICK: i32 = 0x19F;
    type MessageBoxScroll = extern "C" fn(*mut c_void, *const c_char, u32, i32) -> u32;

    let message_box: MessageBoxScroll = (0x0051_2518 as *const MessageBoxScroll).read();
    let window = (0x0051_253C as *const *mut c_void).read_volatile();
    // Game functions RestoreAndFocusMainWindow and ReadMsTimer.
    let restore_window: extern "C" fn() = transmute(0x0047_7EF3_usize);
    let now: extern "C" fn() -> u32 = transmute(0x0047_ABC0_usize);

    restore_window();
    let answer = message_box(window, text.as_ptr(), YES_NO, NO_TIME_LIMIT);
    // What the game does after each of its boxes: a click, and the mouse
    // ignored for 50 ms.
    play_sound(CLICK);
    (0x0051_2590 as *mut u32).write_volatile(now() + 50);
    answer == YES
}

/// Which Bioderm is in each Herc of the career's company: 2 bytes per Herc
/// (the Bioderm's number, and whether it is linked), for as many Hercs as the
/// company can have.
const LINKS: usize = COMPANY + 0x6F3F;
const LINKS_SIZE: usize = 0x84;

pub unsafe fn links() -> [u8; LINKS_SIZE] {
    (LINKS as *const [u8; LINKS_SIZE]).read_unaligned()
}

pub unsafe fn set_links(links: &[u8; LINKS_SIZE]) {
    (LINKS as *mut [u8; LINKS_SIZE]).write_unaligned(*links);
}

/// The number of Hercs in the career's company.
pub unsafe fn herc_count() -> usize {
    ((COMPANY + 0x6FC3) as *const i32).read_unaligned().max(0) as usize
}

/// The number of the Bioderm in a Herc, both from 1, if it has one.
pub unsafe fn bioderm_of(herc: usize) -> Option<usize> {
    let bioderm = (LINKS as *const u8).add((herc - 1) * 2).read();
    (bioderm != 0).then_some(bioderm.into())
}

/// Game function GetHercByIndex: a Herc's name, by its number from 1.
pub unsafe fn herc_name(herc: usize) -> Vec<u8> {
    const LONGEST: usize = 17;
    let function: extern "C" fn(usize, i32) -> *const u8 = transmute(0x0043_C40E_usize);
    name(function(COMPANY, herc as i32), LONGEST)
}

/// Game function GetBiodermByIndex: a Bioderm's name, by its number from 1.
pub unsafe fn bioderm_name(bioderm: usize) -> Vec<u8> {
    const LONGEST: usize = 16;
    let function: extern "C" fn(usize, i32) -> *const u8 = transmute(0x0043_BE65_usize);
    name(function(COMPANY, bioderm as i32), LONGEST)
}

/// The name at the start of a record, up to its zero or `longest` letters.
unsafe fn name(record: *const u8, longest: usize) -> Vec<u8> {
    if record.is_null() {
        return b"?".to_vec();
    }
    let letters = std::slice::from_raw_parts(record, longest);
    letters
        .iter()
        .copied()
        .take_while(|&letter| letter != 0)
        .collect()
}

/// Game function UnassignAllPilots: unlinks every Bioderm from its Herc.
pub unsafe fn unassign_all_pilots() {
    let function: extern "C" fn(usize) = transmute(0x0043_CD6C_usize);
    function(COMPANY);
}

/// Game function AutoAssignPilotsToHercs: links the best free Bioderms to the
/// best Hercs without one. Returns whether it linked any.
pub unsafe fn auto_assign_pilots() -> bool {
    let function: extern "C" fn(usize) -> i32 = transmute(0x0043_C844_usize);
    function(COMPANY) != 0
}

/// Game function StartSoundEffect: plays the sound now.
pub unsafe fn play_sound(sound: i32) {
    let function: extern "C" fn(i32, *const c_void) = transmute(0x0046_C461_usize);
    function(sound, std::ptr::null());
}

/// Game function PlayVoiceMessage: queues a voice line, with a pause of `delay`
/// milliseconds after it. Voice 0 is only the pause.
pub unsafe fn play_voice(voice: i32, delay: i32) {
    let function: extern "C" fn(i32, i32) = transmute(0x0046_CBC6_usize);
    function(voice, delay);
}

/// Sends the game's window a menu command, as if it was chosen from the menu.
pub unsafe fn post_command(command: usize) {
    let window = (0x0051_253C as *const *mut c_void).read_volatile();
    PostMessageA(window, WM_COMMAND, command, 0);
}

/// Whether a command of the game's menu is enabled. The game checks this before
/// it acts on a key for one, like Ctrl+S (`HandleAcceleratorKey`).
pub unsafe fn is_menu_command_enabled(command: u32) -> bool {
    let menu = (0x0051_2544 as *const *mut c_void).read_volatile();
    let state = GetMenuState(menu, command, MF_BYCOMMAND);
    state != u32::MAX && state & (MF_GRAYED | MF_DISABLED) == 0
}
