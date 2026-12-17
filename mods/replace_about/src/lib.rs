//! Replace About: shows our own two lines of text in the About dialog.

use injector_api::patches;

/// The game's version text, which is only a row of # in this build.
const GAME_VERSION: u32 = 0x004A_4270;
/// "Created: Dec 13 1996 13:51:31"
const GAME_BUILD_DATE: u32 = 0x0048_BEED;

// address: original => replacement
patches! {
    // First line. This address is inside the instruction that passes the text
    // on, so other places that use the game's version text keep the original.
    0x0047_81FB: GAME_VERSION => c"Revival and V1.3".as_ptr();
    // Second line. Only the About dialog uses this.
    0x004A_425C: GAME_BUILD_DATE => c"V1.3 2026.12.17".as_ptr();
}
