//! The list of mods. A new mod has to be added here.
//!
//! Players switch mods on and off in `settings.toml`. New mods start switched on.

pub struct Mod {
    /// The mod is loaded from `mods/<name>.dll`, next to the game.
    pub name: &'static str,
    /// Tells players in `settings.toml` what the mod does.
    pub about: &'static str,
}

/// Loaded from top to bottom.
pub const MODS: &[Mod] = &[
    Mod {
        name: "direct_exit",
        about: "Exit Game closes the game at once, without the ad for CyberStorm 2.",
    },
    Mod {
        name: "replace_about",
        about: "Shows our own text in the About window.",
    },
    Mod {
        name: "modern_file_dialog",
        about: "Loading and saving use the modern Windows file window.",
    },
    Mod {
        name: "fit_zoom",
        about: "Enlarges the game to fill its window.",
    },
    Mod {
        name: "fix_mission_seeds",
        about: "Every new mission is different, instead of some being copies of each other.",
    },
    Mod {
        name: "fix_reaction_baiting",
        about: "Enemies no longer waste shots on attacks with a weapon that can't fire.",
    },
    Mod {
        name: "change_persistent_wrecks",
        about: "Wrecks stay on the map. In network games, all players need the same choice here.",
    },
    Mod {
        name: "speed_skip_load_confirmations",
        about: "No more box that says a saved game was loaded.",
    },
    Mod {
        name: "change_halt_movement_on_reaction_fire",
        about: "Your walking unit stops when an enemy shoots at it, hit or miss.",
    },
    Mod {
        name: "speed_general_menu",
        about: "Shortcuts on the Top Menu: Load Career on the General Menu, and Start Career first on the Single Player page.",
    },
    Mod {
        name: "fix_bioderm_facility_audio_glitch",
        about: "In the Bio Room, holding the mouse button or a key opens a station once, not again and again.",
    },
    Mod {
        name: "speed_skip_cutscenes",
        about: "Promotion videos don't play by themselves, except the last one. Watch them in Communications.",
    },
    Mod {
        name: "speed_skip_herc_bay_animations",
        about: "The Herc Manage and Herc Buy intros, and the Bio Room doors, finish at once.",
    },
    Mod {
        name: "change_add_minimap_movement_cost",
        about: "Adds Mini-Map > Show Movement Cost in battle: hexes coloured by what it costs to move onto them.",
    },
    Mod {
        name: "change_expand_previous_next_support",
        about: "The , and . keys, and the mouse's Back and Forward buttons, choose the previous and next unit, pilot or Herc. Herc Upgrade also gets < and > buttons.",
    },
    Mod {
        name: "change_herc_base_gui",
        about: "Adds items to the Herc Base menu: Auto Link, which unlinks every Bioderm and links the best ones to the best Hercs, Quick Repair and Save Career.",
    },
];
