//! What players can choose in `settings.toml`.

use injector_api::settings;

settings! {
    /// Sharp keeps the hard edges of the pixels, smooth blends them.
    LOOK: Look { Sharp, Smooth } = Sharp;
    /// Show more of the map in battles, as far as the shape of the window allows.
    WIDE_BATTLES: bool = true;
}
