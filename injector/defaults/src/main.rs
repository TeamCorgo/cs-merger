//! Writes a `settings.toml` with the defaults, for the build. Uses the same
//! code as the injector, so it is the same file that the game would create.

#[allow(dead_code)] // Only the injector reads an existing file.
#[path = "../../src/config.rs"]
mod config;
#[path = "../../src/registry.rs"]
mod registry;
/// The settings of each mod, put together by `build.rs`.
mod settings {
    include!(concat!(env!("OUT_DIR"), "/settings.rs"));
}

use config::Config;
use std::path::Path;
use std::{env, io};

fn main() -> io::Result<()> {
    let file = env::args().nth(1).expect("usage: default-settings <file>");
    let mut config = Config::new();
    for m in registry::MODS {
        config.read(m.name, m.about, &config::settings_of(settings::of(m.name)));
    }
    config.save(Path::new(&file))
}
