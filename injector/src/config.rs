//! Reads the player's choices from `settings.toml`, and adds what is missing.

use injector_api as api;
use std::ffi::{c_char, CStr};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::{fs, io};
use toml_edit::{DocumentMut, Item, Table, TableLike};

const HEADER: &str = "\
# Settings for the mods. Changes apply the next time you start the game.
# Delete this file to go back to the defaults.
";

/// One thing that the player can choose.
pub struct Setting {
    pub name: String,
    /// Shown above the setting. Can have several lines.
    pub help: String,
    pub choices: Vec<String>,
    /// The number of the default in `choices`.
    pub default: usize,
}

impl Setting {
    /// The setting that every mod has.
    fn enabled() -> Self {
        Self {
            name: "enabled".into(),
            help: String::new(),
            choices: vec!["false".into(), "true".into()],
            default: 1,
        }
    }

    /// A mod's own setting, with the names as the player sees them.
    fn from_mod(setting: &api::Setting) -> Self {
        let text = |text: *const c_char| {
            let text = unsafe { CStr::from_ptr(text) };
            text.to_string_lossy().into_owned()
        };
        Self {
            name: text(setting.name).to_lowercase(),
            help: text(setting.help),
            choices: text(setting.choices)
                .to_lowercase()
                .split('|')
                .map(String::from)
                .collect(),
            default: setting.chosen.load(Ordering::Relaxed),
        }
    }

    fn is_yes_or_no(&self) -> bool {
        self.choices == ["false", "true"]
    }

    /// A choice the way it is written in the file.
    fn written(&self, number: usize) -> Item {
        if self.is_yes_or_no() {
            toml_edit::value(number == 1)
        } else {
            toml_edit::value(self.choices[number].as_str())
        }
    }
}

/// All settings of a mod: whether it is on, and then its own.
pub fn settings_of(own: &[api::Setting]) -> Vec<Setting> {
    let own = own.iter().map(Setting::from_mod);
    [Setting::enabled()].into_iter().chain(own).collect()
}

pub struct Config {
    document: DocumentMut,
    /// There is no file yet.
    new: bool,
    /// Whether the file has to be written.
    changed: bool,
    /// False if the player's file can't be read. Then leave it alone, so they
    /// can fix it.
    usable: bool,
    /// What to tell the player.
    pub problems: Vec<String>,
}

impl Config {
    /// For a file that doesn't exist yet.
    pub fn new() -> Self {
        Self {
            document: DocumentMut::new(),
            new: true,
            changed: false,
            usable: true,
            problems: Vec::new(),
        }
    }

    pub fn load(path: &Path) -> Self {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Self::new(),
            Err(e) => {
                return Self::unusable(format!(
                    "settings.toml can't be read, so all mods use their defaults.\n\
                     Is it open in another program, or not saved as UTF-8?\n\n{e}"
                ))
            }
        };
        // Some editors put an invisible mark at the start.
        match text.trim_start_matches('\u{feff}').parse() {
            Ok(document) => Self {
                document,
                new: false,
                ..Self::new()
            },
            Err(e) => Self::unusable(format!(
                "settings.toml has a mistake in it, so all mods use their defaults.\n\
                 Words need quotes, like \"smooth\". Only true and false don't.\n\n{e}"
            )),
        }
    }

    fn unusable(problem: String) -> Self {
        Self {
            usable: false,
            problems: vec![problem],
            ..Self::new()
        }
    }

    /// The number of the player's choice for each setting. Missing settings are
    /// added to the file, and wrong ones are reported and use the default.
    pub fn read(&mut self, name: &str, about: &str, settings: &[Setting]) -> Vec<usize> {
        let is_new = !self.document.contains_key(name);
        let item = self.document.entry(name).or_insert_with(|| {
            let mut section = Table::new();
            section
                .decor_mut()
                .set_prefix(format!("\n{}", comment(about)));
            Item::Table(section)
        });
        self.changed |= is_new;
        let Some(section) = item.as_table_like_mut() else {
            self.problems.push(format!(
                "{name} should be a section: [{name}] on a line of its own, and below it the settings."
            ));
            return settings.iter().map(|s| s.default).collect();
        };

        let mut numbers = Vec::new();
        for setting in settings {
            let number = match section.get(&setting.name) {
                Some(item) => choice(item, setting).unwrap_or_else(|| {
                    self.problems.push(wrong_value(name, setting, item));
                    setting.default
                }),
                None => {
                    add(section, setting);
                    self.changed = true;
                    setting.default
                }
            };
            numbers.push(number);
        }
        numbers
    }

    /// Writes the file if something was added.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.changed && self.usable {
            let header = if self.new { HEADER } else { "" };
            fs::write(path, format!("{header}{}", self.document))?;
        }
        Ok(())
    }
}

fn add(section: &mut dyn TableLike, setting: &Setting) {
    section.insert(&setting.name, setting.written(setting.default));
    let mut help = comment(&setting.help);
    if !help.is_empty() {
        help.insert(0, '\n');
    }
    if !setting.is_yes_or_no() {
        let choices: Vec<_> = setting.choices.iter().map(|c| format!("\"{c}\"")).collect();
        help += &format!("# Choose from: {}\n", choices.join(", "));
    }
    if let Some(mut key) = section.key_mut(&setting.name) {
        key.leaf_decor_mut().set_prefix(help);
    }
}

/// The number of the choice that `item` stands for, if it is one.
fn choice(item: &Item, setting: &Setting) -> Option<usize> {
    let value = match (item.as_str(), item.as_bool()) {
        (Some(text), _) => text.trim().to_lowercase(),
        (_, Some(yes)) => yes.to_string(),
        _ => return None,
    };
    setting.choices.iter().position(|c| *c == value)
}

fn wrong_value(section: &str, setting: &Setting, item: &Item) -> String {
    let choices: Vec<_> = (0..setting.choices.len())
        .map(|number| setting.written(number).to_string())
        .collect();
    format!(
        "{section}: {} = {} doesn't work.\nChoose from: {}. For now it is {}.",
        setting.name,
        item.to_string().trim(),
        choices.join(", "),
        choices[setting.default],
    )
}

/// Puts `# ` before each line.
fn comment(text: &str) -> String {
    text.lines()
        .map(|line| format!("# {}\n", line.trim()))
        .collect()
}
