//! General Menu: shortcuts on the Top Menu, each with a setting in
//! `settings.toml`.
//!
//! - Load Career: the General Menu shows Load Career right after Single Player,
//!   so loading a career takes one click less. It is the game's own Load Career
//!   button, so its hotkey, status bar text, help and result stay the same.
//! - Start Career first: on the Single Player page, Start Career and Load Career
//!   swap places.

mod settings;

use injector_api::hooks;

/// The General Menu's buttons, in the order they are shown, with the Y position of
/// each one inside the menu (`TOPMENU.BOX` has them 20 apart). The original starts
/// at 23 and has no Load Career; there is room for one more button above that.
const GENERAL_PAGE: [(usize, i32); 6] = [
    (SINGLE_PLAYER, 3),
    (LOAD_CAREER, 23),
    (1, 43),  // Multi Player
    (2, 63),  // View Intro
    (3, 83),  // View Credits
    (4, 103), // Exit Game
];

/// Where Load Career and Start Career are on the Single Player page, as in
/// `TOPMENU.BOX`. The General Menu moves Load Career, so it always has to be put
/// back.
const SINGLE_PLAYER_PAGE: [(usize, i32); 2] = [(LOAD_CAREER, 42), (START_CAREER, 62)];

/// The same, with the two swapped.
const SINGLE_PLAYER_PAGE_START_FIRST: [(usize, i32); 2] = [(START_CAREER, 42), (LOAD_CAREER, 62)];

const SINGLE_PLAYER: usize = 0;
const LOAD_CAREER: usize = 5;
const START_CAREER: usize = 6;

// original => replacement
hooks! {
    // Game function ConfigureTopMenuSubmenu: shows the buttons of the page the Top
    // Menu is on. It runs when the menu opens and whenever it changes pages.
    0x0040_88C4: extern "C" fn show_page(menu: *mut u8) => show_page_with_shortcuts;
}

extern "C" fn show_page_with_shortcuts(menu: *mut u8) {
    unsafe {
        original::show_page(menu);
        // The positions come from TOPMENU.BOX again each time the menu opens, so
        // there is nothing to undo when it closes.
        let top = menu.add(4).cast::<i32>().read_unaligned();
        match page(menu) {
            1 if settings::START_CAREER_FIRST.get() => place(top, &SINGLE_PLAYER_PAGE_START_FIRST),
            1 => place(top, &SINGLE_PLAYER_PAGE),
            // The original treats every page it doesn't know as the General Menu.
            2 | 3 => {}
            _ if settings::LOAD_CAREER.get() => {
                show(LOAD_CAREER);
                place(top, &GENERAL_PAGE);
            }
            _ => {}
        }
    }
}

/// The game's Top Menu buttons, 19 of them.
const BUTTONS: usize = 0x004A_F6C0;
const BUTTON_SIZE: usize = 44;

unsafe fn page(menu: *mut u8) -> u8 {
    menu.add(0x4C).read()
}

unsafe fn button(index: usize) -> *mut u8 {
    (BUTTONS + index * BUTTON_SIZE) as *mut u8
}

unsafe fn flags(index: usize) -> *mut u32 {
    button(index).add(0x14).cast()
}

/// What the game itself does to show a button: clear the bits that hide it, and the
/// one that says it is already drawn.
unsafe fn show(index: usize) {
    *flags(index) &= !(HIDDEN_BITS | DRAWN);
}

const HIDDEN_BITS: u32 = 0x00E0_0000;
const DRAWN: u32 = 0x0100_0000;

/// Moves buttons up or down. `top` is where the menu starts on the screen.
unsafe fn place(top: i32, buttons: &[(usize, i32)]) {
    for &(index, y) in buttons {
        button(index).add(4).cast::<i32>().write(top + y);
    }
}
