//! What players can choose in `settings.toml`.

use injector_api::settings;

settings! {
    /// Load Career is on the General Menu, right after Single Player, so loading a
    /// career takes one click less.
    LOAD_CAREER: bool = true;
    /// On the Single Player page, Start Career comes first, above Load Career.
    START_CAREER_FIRST: bool = true;
}
