//! Direct Exit: quitting from the title screen closes the game at once, instead
//! of fading out and showing the CyberStorm 2 ad (SEQUEL.ART) first.

use injector_api::patches;

/// Fades out, shows the ad, waits for a key or click, then continues at `QUIT`.
const SHOW_AD_AND_QUIT: u32 = 0x0040_561F;
/// Shuts the game down normally. The game also comes here if the ad is missing.
const QUIT: u32 = 0x0040_5793;

// address: original => replacement
patches! {
    // The title screen's table of what to do for each button. This is the
    // entry for Exit Game, which the Esc key uses too.
    0x0040_52FC: SHOW_AD_AND_QUIT => QUIT;
}
