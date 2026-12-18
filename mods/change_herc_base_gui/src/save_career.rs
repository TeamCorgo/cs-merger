//! Save Career: saves the career, as Ctrl+S does.

use crate::game::{self, MainMenuScreen};
use crate::menu::{Item, Side};
use crate::settings;

pub static ITEM: Item = Item {
    text: c"Save Career",
    status: c"Save your career",
    help: c"Save Career\n\nSaves your career, so you can carry on from here later.",
    // In the menu, above Herc Bay.
    row: -1,
    side: Side::Menu,
    // Only for items on the right.
    width_without_font: 0,
    wanted: || settings::HERC_BASE_SAVE_CAREER.get(),
    click: save,
};

/// What a click does: what Ctrl+S does. The game sends its window the command
/// of Save in the menu, if that is enabled (`HandleAcceleratorKey`).
unsafe fn save(_screen: MainMenuScreen) {
    const SAVE: u32 = 0x7531;
    if game::is_menu_command_enabled(SAVE) {
        game::post_command(SAVE as usize);
    }
}
