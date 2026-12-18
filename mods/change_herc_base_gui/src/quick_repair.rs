//! Quick Repair: runs the game's own Special > Quickly repair everything. It
//! asks what repairing every Herc, and healing, detoxing and stabilising every
//! Bioderm costs, and does it on Yes. The mod adds no repair logic, it only
//! gives that menu command a button.

use crate::game::{self, MainMenuScreen};
use crate::menu::{Item, Side};
use crate::settings;

pub static ITEM: Item = Item {
    text: c"Quick Repair",
    status: c"Quickly repair everything",
    help: c"Quick Repair\n\nRepairs every Herc and heals, detoxes and stabilises every Bioderm, all at once. It first shows what that costs, and asks Yes or No.",
    // Level with Launch Mission.
    row: 3,
    side: Side::Right,
    width_without_font: 114,
    wanted: || settings::HERC_BASE_QUICK_REPAIR.get(),
    click: repair,
};

/// What a click does: the game's Special > Quickly repair everything, which
/// also draws the Herc Base's status box again.
unsafe fn repair(_screen: MainMenuScreen) {
    const QUICKLY_REPAIR_EVERYTHING: usize = 0x7CF8;
    game::post_command(QUICKLY_REPAIR_EVERYTHING);
}
