//! What players can choose in `settings.toml`.

use injector_api::settings;

settings! {
    /// The mouse's Back and Forward side buttons act like the , and . keys.
    MOUSE_SIDE_BUTTONS: bool = true;
    /// In Herc Upgrade, the , and . keys switch to the previous and next Herc, and so
    /// do the side buttons if they are on. Changes are kept, as Done keeps them.
    HERC_UPGRADE_KEYS: bool = true;
    /// In Herc Upgrade, < and > buttons switch to the previous and next Herc.
    /// Changes are kept, as Done keeps them.
    HERC_UPGRADE_BUTTONS: bool = true;
}
