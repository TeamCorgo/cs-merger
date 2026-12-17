//! Persistent Wrecks: destroyed units stay on the map for the whole battle.
//!
//! The game removes wrecks at the start of each turn. If they stay, loading a saved
//! game would also put them back on their hexes, where they would block the way.

use injector_api::{hooks, patches};

/// The state of a sprite that shows a wreck.
const WRECK: u8 = 0x11;

/// In StartPlayerTurn, for each unit: "if it isn't a wreck, skip the next step",
/// which removes it. The rest of that step follows.
const REMOVE_WRECKS: u32 = u32::from_le_bytes([
    0x75, 0x07, // jne 0x44FC63: not a wreck, go on with the second check
    0xC6, 0x80, // the start of "removed = 1"
]);

/// "If it is a wreck, go to the next unit." This skips both places that remove units:
/// the one for wrecks, and the one after it for Cybrids without a living pilot.
const KEEP_WRECKS: u32 = u32::from_le_bytes([
    0x74, 0xE9, // je 0x44FC45: a wreck, go to the next unit
    0xEB, 0x05, // jmp 0x44FC63: not a wreck, go on with the second check
]);

// address: original => replacement
patches! {
    0x0044_FC5A: REMOVE_WRECKS => KEEP_WRECKS;
}

// original => replacement
hooks! {
    // Game function UpdateActorCellOccupancy: puts a unit or object on its hex.
    0x0045_76D0: extern "C" fn occupy_hex(sprite: *mut Sprite, id: i32)
        => occupy_hex_unless_wreck;
}

/// The start of the game's data about something on the map.
#[repr(C)]
struct Sprite {
    _unknown: [u8; 5],
    state: u8,
}

/// The game calls this for all units when it loads a saved battle.
extern "C" fn occupy_hex_unless_wreck(sprite: *mut Sprite, id: i32) {
    unsafe {
        if (*sprite).state != WRECK {
            original::occupy_hex(sprite, id);
        }
    }
}
