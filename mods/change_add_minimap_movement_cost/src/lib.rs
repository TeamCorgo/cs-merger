//! Show Movement Cost: adds Mini-Map > Show Movement Cost in battle. It colours
//! each explored hex by how costly it is to move onto, with the colours of Show
//! Elevation: the cheapest terrain looks like the lowest ground, and the most
//! costly like the highest.
//!
//! The game has five minimap views, numbered 0 to 4. This adds view 5.

mod cost;
mod game;
mod menu;

use game::{Area, Combat, Minimap};
use injector_api::hooks;
use std::ffi::c_void;

/// Our view of the minimap.
const MOVEMENT_COST: i32 = 5;

// original => replacement
hooks! {
    // Game function RenderAllMinimapHexes: draws the whole minimap.
    0x0042_E760: extern "C" fn draw_minimap(minimap: Minimap)
        => draw_minimap_with_costs;
    // Game function DrawMinimapHexCallback: draws one hex of it. Always returns 0.
    0x0042_E4D0: extern "C" fn draw_minimap_hex(area: Area) -> i32
        => draw_minimap_hex_or_cost;
    // Game function HandleBattleHotkeys: handles keys and menu commands in battle.
    0x0044_BCD0: extern "C" fn handle_battle_input(combat: Combat)
        => handle_show_movement_cost;
    // The game loads its menu with this, once at startup.
    "LoadMenuA" in "user32.dll": extern "system" fn load_menu(instance: *mut c_void, name: *const u8) -> *mut c_void
        => load_menu_with_item;
}

extern "system" fn load_menu_with_item(instance: *mut c_void, name: *const u8) -> *mut c_void {
    unsafe {
        let menu = original::load_menu(instance, name);
        if !menu.is_null() {
            menu::add_item(menu);
        }
        menu
    }
}

extern "C" fn handle_show_movement_cost(combat: Combat) {
    unsafe {
        if game::command() == menu::SHOW_MOVEMENT_COST {
            game::show_minimap_view(MOVEMENT_COST);
            combat.redraw_minimap();
        }
        original::handle_battle_input(combat);
    }
}

extern "C" fn draw_minimap_with_costs(minimap: Minimap) {
    unsafe {
        if minimap.view() == MOVEMENT_COST {
            cost::prepare(minimap);
        }
        original::draw_minimap(minimap);
    }
}

/// Draws our view. The game draws its own, and knows nothing of ours.
extern "C" fn draw_minimap_hex_or_cost(area: Area) -> i32 {
    unsafe {
        let minimap = game::minimap_being_drawn();
        if minimap.view() != MOVEMENT_COST {
            return original::draw_minimap_hex(area);
        }
        let Some(hex) = area.hex() else {
            return 0;
        };
        let colour = if game::is_explored(hex) {
            cost::colour(area.grid().hex(hex))
        } else {
            game::unexplored_colour()
        };
        let (x, y) = position(minimap, area, hex);
        if game::scale_being_drawn() == 2 {
            game::plot_2x2(x, y, colour);
        } else {
            let size = minimap.scale();
            game::fill_square(x - size / 2, y - size / 2, size, colour);
        }
    }
    0
}

/// Where the hex goes on the screen. The same as in `DrawMinimapHexCallback`.
unsafe fn position(minimap: Minimap, area: Area, hex: usize) -> (i32, i32) {
    if game::scale_being_drawn() == 2 {
        return game::kept_position(hex);
    }
    let (column, row) = area.column_and_row();
    let (center_column, center_row) = minimap.area().grid().center_column_and_row();
    let mut offset = [column - center_column, row - center_row];
    game::rotate(&mut offset, minimap.facing());

    let scale = minimap.scale();
    let (center_x, center_y) = minimap.center();
    (
        offset[0] * scale + center_x,
        offset[1] * (scale >> 1) + center_y,
    )
}
