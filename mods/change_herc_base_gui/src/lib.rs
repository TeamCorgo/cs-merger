//! Herc Base GUI: adds items to the single-player Herc Base menu, each with a
//! setting in `settings.toml`.
//!
//! - Auto Link Bioderms: one click unlinks every Bioderm, then links the best
//!   Bioderms to the best Hercs. The same as Unlink All and then Autolink on the
//!   Bioderm Link screen, without going there.
//! - Quick Repair: the game's own Special > Quickly repair everything.
//! - Save Career: saves the career, the same as Ctrl+S.

mod auto_link;
mod game;
mod menu;
mod quick_repair;
mod save_career;
mod settings;

use game::MainMenuScreen;
use injector_api::hooks;

// original => replacement
hooks! {
    // Game function HandleMainMenuInput: handles the mouse and keys on the Herc
    // Base screen, once a frame. Returns the result of the item that was used, or 0.
    0x0040_8360: extern "C" fn handle_input(screen: MainMenuScreen) -> i32
        => handle_input_with_items;
    // Game function CloseMainMenuScreen: closes the Herc Base screen.
    0x0040_791F: extern "C" fn close(screen: MainMenuScreen)
        => close_and_remove_items;
}

extern "C" fn handle_input_with_items(screen: MainMenuScreen) -> i32 {
    unsafe {
        if screen.input().is_null() {
            return original::handle_input(screen);
        }
        if menu::any_wanted() && game::is_single_player() {
            menu::add_items(screen);
        }
        if !menu::has_items(screen) {
            return original::handle_input(screen);
        }
        menu::show_or_hide();

        let result = original::handle_input(screen);
        if menu::click(screen, result) {
            return 0;
        }
        menu::show_help(screen);
        result
    }
}

extern "C" fn close_and_remove_items(screen: MainMenuScreen) {
    unsafe {
        original::close(screen);
        menu::remove_items(screen);
    }
}
