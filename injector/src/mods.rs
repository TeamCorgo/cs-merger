//! Loads the mods, and switches on those that the player wants.

use crate::config::{settings_of, Config};
use crate::registry::{Mod, MODS};
use crate::{hook, patch};
use injector_api as api;
use std::ffi::{CStr, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::null_mut;
use std::sync::atomic::Ordering;
use std::{env, io, slice};
use windows_sys::s;
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA, LoadLibraryW};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_SETFOREGROUND};

/// Reads the player's settings, and makes the changes of every mod that is on.
/// Problems are reported at the end, and the game carries on.
pub fn load_enabled() {
    let problems = match env::current_exe() {
        Ok(game) => load_all(&game),
        Err(error) => vec![format!("Could not find the game's folder: {error}")],
    };
    if !problems.is_empty() {
        show(&problems.join("\n\n"));
    }
}

/// Returns what went wrong.
fn load_all(game: &Path) -> Vec<String> {
    let file = game.with_file_name("settings.toml");
    let mut config = Config::load(&file);

    for m in MODS {
        // Loading a mod doesn't change the game yet. Also done for mods that
        // are off, because only the mod knows its settings.
        let path = game.with_file_name("mods").join(format!("{}.dll", m.name));
        let module = Module::load(&path);
        let enabled = read_settings(&mut config, m, module.as_ref().ok());
        if enabled {
            if let Err(error) = module.and_then(|module| module.apply()) {
                let problem = format!("The mod {} doesn't work: {error}", m.name);
                config.problems.push(problem);
            }
        }
    }
    // Windows may not allow this in the game's folder. The mods work without
    // the file, so that is no problem.
    let _ = config.save(&file);
    config.problems
}

/// Tells the mod what the player chose, and returns whether the mod is on.
fn read_settings(config: &mut Config, m: &Mod, module: Option<&Module>) -> bool {
    let own = module.map_or(&[][..], Module::settings);
    let numbers = config.read(m.name, m.about, &settings_of(own));
    for (setting, &number) in own.iter().zip(&numbers[1..]) {
        setting.chosen.store(number, Ordering::Relaxed);
    }
    numbers[0] == 1
}

/// A mod's DLL. It exports up to three lists, which come from the `settings!`,
/// `hooks!` and `patches!` macros.
struct Module(HMODULE);

impl Module {
    fn load(path: &Path) -> io::Result<Self> {
        let module = unsafe { LoadLibraryW(wide(path.as_os_str()).as_ptr()) };
        if module.is_null() {
            let error = io::Error::last_os_error();
            return Err(io::Error::other(format!("{}: {error}", path.display())));
        }
        Ok(Self(module))
    }

    fn settings(&self) -> &'static [api::Setting] {
        let Some(function) = (unsafe { GetProcAddress(self.0, s!("mod_settings")) }) else {
            return &[];
        };
        let function: extern "C" fn() -> api::SettingList =
            unsafe { std::mem::transmute(function) };
        let list = function();
        unsafe { slice::from_raw_parts(list.first, list.count) }
    }

    /// Makes the mod's changes to the game.
    fn apply(&self) -> io::Result<()> {
        let mod_hooks = unsafe { GetProcAddress(self.0, s!("mod_hooks")) };
        let mod_patches = unsafe { GetProcAddress(self.0, s!("mod_patches")) };
        if mod_hooks.is_none() && mod_patches.is_none() {
            return Err(io::Error::other("it has no hooks! or patches! list"));
        }
        if let Some(function) = mod_hooks {
            let function: extern "C" fn() -> api::HookList =
                unsafe { std::mem::transmute(function) };
            install_hooks(function())?;
        }
        if let Some(function) = mod_patches {
            let function: extern "C" fn() -> api::PatchList =
                unsafe { std::mem::transmute(function) };
            apply_patches(function())?;
        }
        Ok(())
    }
}

fn install_hooks(list: api::HookList) -> io::Result<()> {
    for h in unsafe { slice::from_raw_parts(list.first, list.count) } {
        let address = find(&h.function)?;
        unsafe { hook::install(address, h.replacement, h.original) }
            .map_err(|error| io::Error::other(format!("could not hook {address:#x}: {error:?}")))?;
    }
    Ok(())
}

/// The address of the function to hook.
fn find(function: &api::Function) -> io::Result<usize> {
    let (library, name) = match *function {
        api::Function::Game(address) => return Ok(address),
        api::Function::Windows { library, name } => (library, name),
    };
    let address = unsafe {
        let module = LoadLibraryA(library.cast());
        if module.is_null() {
            None
        } else {
            GetProcAddress(module, name.cast())
        }
    };
    address.map(|a| a as usize).ok_or_else(|| {
        let (library, name) = unsafe { (CStr::from_ptr(library), CStr::from_ptr(name)) };
        io::Error::other(format!("could not find {name:?} in {library:?}"))
    })
}

fn apply_patches(list: api::PatchList) -> io::Result<()> {
    for p in unsafe { slice::from_raw_parts(list.first, list.count) } {
        unsafe { patch::apply(p.address, p.original, p.replacement as u32) }.map_err(|error| {
            io::Error::other(format!("could not patch {:#x}: {error}", p.address))
        })?;
    }
    Ok(())
}

fn show(text: &str) {
    let text = wide(text.as_ref());
    let title = wide("Mods".as_ref());
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_ICONWARNING | MB_SETFOREGROUND,
        );
    }
}

/// Windows expects UTF-16 text ending in a zero.
fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}
