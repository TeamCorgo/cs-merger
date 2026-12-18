//! What players can choose in `settings.toml`.

use injector_api::settings;

settings! {
    /// Sharp keeps the hard edges of the pixels, smooth blends them.
    LOOK: Look { Sharp, Smooth } = Sharp;
    /// How battles look. Wide: enlarged, and showing more of the map as far as the
    /// shape of the window allows. Enlarged: enlarged, with the map as in the game.
    /// Original: as in the game, 640 x 480 and not enlarged.
    BATTLES: Battles { Wide, Enlarged, Original } = Wide;
}
