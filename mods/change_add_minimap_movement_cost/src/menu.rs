//! Show Movement Cost in the Mini-Map menu.

use std::ffi::c_void;
use windows_sys::s;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMenuItemCount, GetMenuItemID, GetMenuState, GetSubMenu, InsertMenuA, MF_BYCOMMAND,
    MF_BYPOSITION, MF_DISABLED, MF_GRAYED, MF_STRING,
};

/// The menu command of our item. The game's own commands don't use it.
pub const SHOW_MOVEMENT_COST: u32 = 0x7F01;

/// The last of the game's own minimap views.
const SHOW_ORE_LOCATIONS: u32 = 0x75AC;

/// Puts our item right after Show Ore Locations, wherever that is in `menu`.
/// It is enabled or greyed out like that one. The game never changes either
/// of them later, only the whole Mini-Map menu.
pub unsafe fn add_item(menu: *mut c_void) {
    let Some((popup, place)) = find(menu, SHOW_ORE_LOCATIONS) else {
        return;
    };
    let state = GetMenuState(popup, SHOW_ORE_LOCATIONS, MF_BYCOMMAND) & (MF_GRAYED | MF_DISABLED);
    InsertMenuA(
        popup,
        place + 1,
        MF_BYPOSITION | MF_STRING | state,
        SHOW_MOVEMENT_COST as usize,
        s!("Show Movement Cost"),
    );
}

/// The menu or submenu that has `command`, and the item's place in it.
unsafe fn find(menu: *mut c_void, command: u32) -> Option<(*mut c_void, u32)> {
    for place in 0..GetMenuItemCount(menu).max(0) {
        if GetMenuItemID(menu, place) == command {
            return Some((menu, place as u32));
        }
        let submenu = GetSubMenu(menu, place);
        if !submenu.is_null() {
            if let Some(found) = find(submenu, command) {
                return Some(found);
            }
        }
    }
    None
}
