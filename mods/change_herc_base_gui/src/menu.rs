//! The Herc Base menu's table of controls, with our items added at the end.
//!
//! The screen has a table of 24 controls, which the game draws, hit-tests and
//! passes the mouse to. While the screen is open, it uses a copy of that table
//! with our items after the game's own. Every item has its place there, also if
//! its setting is off. It is then hidden.

use crate::game::{self, MainMenuScreen};
use crate::{auto_link, quick_repair, save_career};
use std::ffi::{c_char, CStr};
use std::ptr::{addr_of_mut, null_mut};

/// One of our items.
pub struct Item {
    pub text: &'static CStr,
    /// The line of help at the bottom of the screen.
    pub status: &'static CStr,
    /// The help after a click with the right mouse button.
    pub help: &'static CStr,
    /// The row of the menu that it is in, or level with. Herc Bay is row 0, the
    /// one above it -1.
    pub row: i32,
    /// In the menu's column, like the game's items, or on the right of the
    /// screen.
    pub side: Side,
    /// The width of the item on the right if the font of the menu isn't loaded.
    pub width_without_font: i32,
    /// Whether the player wants it, in `settings.toml`.
    pub wanted: fn() -> bool,
    pub click: unsafe fn(MainMenuScreen),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    /// Below or above the game's items, as wide as they are.
    Menu,
    /// On the right of the screen, as wide as its text.
    Right,
}

/// In the order of the table.
const ITEMS: [&Item; 3] = [&auto_link::ITEM, &quick_repair::ITEM, &save_career::ITEM];

/// The screen's own table of controls, and how many there are.
const GAME_CONTROLS: usize = 0x0048_E5A4;
const GAME_CONTROL_COUNT: usize = 0x18;
const CONTROL_COUNT: usize = GAME_CONTROL_COUNT + ITEMS.len();

/// The game's menu items that ours are made from and placed by.
const BIODERM_FACILITY: usize = 1;
const HERC_BAY: usize = 2;

/// A menu item of the game (0x2C bytes).
#[repr(C, align(4))]
struct MenuItem([u8; 0x2C]);

static mut CONTROLS: [MenuItem; ITEMS.len()] = [const { MenuItem([0; 0x2C]) }; ITEMS.len()];
static mut TABLE: [*mut u8; CONTROL_COUNT] = [null_mut(); CONTROL_COUNT];

unsafe fn table() -> *mut *mut u8 {
    addr_of_mut!(TABLE).cast()
}

/// The memory of one of our items.
unsafe fn control(number: usize) -> *mut u8 {
    addr_of_mut!(CONTROLS).cast::<MenuItem>().add(number).cast()
}

/// The game's own control at this place in its table.
unsafe fn game_control(index: usize) -> *mut u8 {
    (GAME_CONTROLS as *const *mut u8).add(index).read()
}

/// Whether the player wants any of our items.
pub fn any_wanted() -> bool {
    ITEMS.iter().any(|item| (item.wanted)())
}

/// Whether the screen uses our table.
pub unsafe fn has_items(screen: MainMenuScreen) -> bool {
    screen.controls() == table()
}

/// Has the screen use our table, the first time this is done after it opens.
pub unsafe fn add_items(screen: MainMenuScreen) {
    let own = GAME_CONTROLS as *mut *mut u8;
    // The game's table, but with our count: a screen that was closed without
    // taking our items away. The game expects 24 again.
    if screen.controls() == own && screen.control_count() == CONTROL_COUNT {
        screen.set_controls(own, GAME_CONTROL_COUNT);
    }
    if screen.controls() != own || screen.control_count() != GAME_CONTROL_COUNT {
        return;
    }
    table().copy_from_nonoverlapping(own, GAME_CONTROL_COUNT);
    for (number, item) in ITEMS.iter().enumerate() {
        create(control(number), item);
        table()
            .add(GAME_CONTROL_COUNT + number)
            .write(control(number));
    }
    screen.set_controls(table(), CONTROL_COUNT);
    screen.invalidate_controls();
}

/// Has the screen use the game's own table again. The game reads the place of
/// each of its 24 controls from its layout file when the screen opens next.
pub unsafe fn remove_items(screen: MainMenuScreen) {
    if has_items(screen) {
        screen.set_controls(GAME_CONTROLS as *mut *mut u8, GAME_CONTROL_COUNT);
    }
}

/// Makes an item from a copy of Bioderm Facility, which brings the way it is
/// drawn, its font and its colours.
unsafe fn create(control: *mut u8, item: &Item) {
    const SCREEN_WIDTH: i32 = 640;
    const MARGIN: i32 = 6;
    const NO_KEY: u32 = 0;

    let bioderm_facility = game_control(BIODERM_FACILITY);
    let herc_bay = game_control(HERC_BAY);
    control.copy_from_nonoverlapping(bioderm_facility, 0x2C);

    control
        .add(0x20)
        .cast::<*const c_char>()
        .write(item.text.as_ptr());
    control.add(0x18).cast::<u32>().write(NO_KEY);
    // As the game resets a menu item: not pressed or drawn yet.
    let state = control.add(0x16).cast::<u16>();
    state.write(state.read() & 0xFEF9);
    // The state of the last time it was drawn.
    control.add(0x24).cast::<u32>().write(0);
    // Shown, not highlighted: Bioderm Facility is highlighted while the mouse is
    // on its building, also right after coming back from it.
    game::show(control);

    let (x, width) = match item.side {
        // Where Herc Bay is, and as wide.
        Side::Menu => (rectangle(herc_bay).0, rectangle(herc_bay).2),
        // Menu text starts at the left of the item and is cut off at its right,
        // so the item must be as wide as its text to line up on the right.
        Side::Right => {
            let width = game::text_width(control.add(0x2A).read(), item.text)
                .map_or(item.width_without_font, |width| width + 9);
            (SCREEN_WIDTH - MARGIN - width, width)
        }
    };
    // The rows are as far apart as Herc Bay (row 0) and Bioderm Facility (row 1).
    let herc_bay_y = rectangle(herc_bay).1;
    let row_height = rectangle(bioderm_facility).1 - herc_bay_y;
    let place = control.cast::<i32>();
    place.write(x);
    place.add(1).write(herc_bay_y + item.row * row_height);
    place.add(2).write(width);
}

/// A control's x, y and width.
unsafe fn rectangle(control: *mut u8) -> (i32, i32, i32) {
    let place = control.cast::<i32>();
    (place.read(), place.add(1).read(), place.add(2).read())
}

/// Hides each item whenever the game hides its menu, like when a message is
/// open, and while the player doesn't want it. Done once a frame, before the
/// game handles the mouse.
pub unsafe fn show_or_hide() {
    let menu_hidden = game::is_hidden(game_control(BIODERM_FACILITY));
    for (number, item) in ITEMS.iter().enumerate() {
        let control = control(number);
        if menu_hidden || !(item.wanted)() {
            game::hide(control);
        } else if !game::is_shown(control) {
            game::show(control);
        }
    }
}

/// The item for a result of the screen's input, if it is one of ours. A control
/// gives its place in the table + 1 when it is clicked.
unsafe fn item_of_result(result: i32) -> Option<&'static Item> {
    let number = (result as usize).checked_sub(GAME_CONTROL_COUNT + 1)?;
    ITEMS.get(number).copied()
}

/// Does what the item does, if the result is one of ours. Returns whether it
/// was.
pub unsafe fn click(screen: MainMenuScreen, result: i32) -> bool {
    let Some(item) = item_of_result(result) else {
        return false;
    };
    (item.click)(screen);
    true
}

/// The line of help at the bottom of the screen, and the help after a click
/// with the right mouse button, while the mouse is on one of our items. The game
/// would look them up by the item's place in the table, and it has none for
/// ours.
pub unsafe fn show_help(screen: MainMenuScreen) {
    let Some(item) = item_of_result(screen.control_under_mouse() + 1) else {
        return;
    };
    game::show_status(item.status);
    if game::take_right_click() {
        game::show_message(item.help);
    }
}
