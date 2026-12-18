//! Auto Link Bioderms: one click unlinks every Bioderm, then links the best
//! Bioderms to the best Hercs. The same as Unlink All and then Autolink on the
//! Bioderm Link screen, without going there. If the player wants, they first
//! see which Bioderm goes in which Herc, and say yes or no.

use crate::game::{self, MainMenuScreen};
use crate::menu::{Item, Side};
use crate::settings;
use std::ffi::{CStr, CString};

pub static ITEM: Item = Item {
    text: c"Auto Link Bioderms",
    status: c"Unlink all, then AutoLink every Herc",
    help: c"Auto Link Bioderms\n\nUnlinks every Bioderm, then links the best Bioderms to the best Hercs. The same as Unlink All and then Autolink on the Bioderm Link screen.",
    // Level with Herc Command Center.
    row: 2,
    side: Side::Right,
    // About as wide as the text in the menu's font: 18 letters, at the width of
    // those of Auto Link and Quick Repair.
    width_without_font: 166,
    wanted: || settings::HERC_BASE_AUTO_LINK.get(),
    click: link,
};

/// What a click does. The game works out the new links. If the player wants to
/// be asked, they see them and say yes or no. The new links stay with the sounds
/// of Autolink on the Bioderm Link screen (`AutoCrewHercsFromStandby`), or on No
/// the links are put back as they were. Then the Herc Base's status box is drawn
/// again, as the game's own Special > AutoLink does.
unsafe fn link(screen: MainMenuScreen) {
    const AUTOLINK: i32 = 399;
    const PAUSE: i32 = 500;
    const ENGAGED: i32 = 100;

    let before = game::links();
    game::unassign_all_pilots();
    let ask = settings::HERC_BASE_AUTO_LINK_CONFIRM.get();
    if !game::auto_assign_pilots() {
        game::set_links(&before);
        if ask {
            game::show_message(NOTHING_TO_LINK);
        }
        return;
    }
    if !ask || game::ask_yes_no_scrolling(&question()) {
        game::play_sound(AUTOLINK);
        game::play_voice(0, PAUSE);
        game::play_voice(ENGAGED, 0);
    } else {
        game::set_links(&before);
    }
    screen.refresh_status();
}

const NOTHING_TO_LINK: &CStr =
    c"There is nothing to link. Auto Link Bioderms needs at least one Herc and one Bioderm.";

/// The question, with each Herc and the Bioderm it gets.
unsafe fn question() -> CString {
    let mut text = b"Link the Bioderms like this?\n".to_vec();
    let count = game::herc_count();
    for herc in 1..=count {
        text.extend_from_slice(b"\n");
        text.extend_from_slice(&game::herc_name(herc));
        text.extend_from_slice(b": ");
        match game::bioderm_of(herc) {
            Some(bioderm) => text.extend_from_slice(&game::bioderm_name(bioderm)),
            None => text.extend_from_slice(b"no Bioderm"),
        }
    }
    // Names don't contain a zero, so there is none to remove.
    CString::new(text).unwrap_or_default()
}
