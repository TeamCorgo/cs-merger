//! What players can choose in `settings.toml`.

use injector_api::settings;

settings! {
    /// Adds Auto Link Bioderms to the Herc Base menu. One click unlinks every
    /// Bioderm, then links the best Bioderms to the best Hercs.
    HERC_BASE_AUTO_LINK: bool = true;
    /// Auto Link Bioderms first shows which Bioderm goes in which Herc, and asks
    /// yes or no. Off: it links them at once.
    HERC_BASE_AUTO_LINK_CONFIRM: bool = true;
    /// Adds Quick Repair to the Herc Base menu. It does the same as Special > Quickly
    /// repair everything: it says what repairing every Herc and treating every
    /// Bioderm costs, and does it if you say yes.
    HERC_BASE_QUICK_REPAIR: bool = true;
    /// Adds Save Career to the Herc Base menu, above Herc Bay. It saves your
    /// career.
    HERC_BASE_SAVE_CAREER: bool = true;
}
