//! Finds every `mods/<name>/src/settings.rs`, so a new one can't be forgotten.

use std::path::Path;
use std::{env, fs};

fn main() {
    let mods = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../mods");
    println!("cargo::rerun-if-changed={}", mods.display());

    let (mut modules, mut arms) = (String::new(), String::new());
    for entry in fs::read_dir(&mods).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        let file = entry.path().join("src/settings.rs");
        if file.exists() {
            modules += &format!("#[allow(dead_code)]\n#[path = {file:?}]\nmod {name};\n");
            arms += &format!("{name:?} => {name}::SETTINGS,\n");
        }
    }
    let code = format!(
        "{modules}
        pub fn of(name: &str) -> &'static [injector_api::Setting] {{
            match name {{ {arms} _ => &[] }}
        }}"
    );
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("settings.rs");
    fs::write(out, code).unwrap();
}
