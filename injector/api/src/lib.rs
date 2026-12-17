//! What a mod and the injector agree on: lists of what to replace in the game,
//! and of what the player can set.
//!
//! - [`hooks!`] replaces a whole function with a Rust function.
//! - [`patches!`] replaces a single value in the game's memory.
//! - [`settings!`] lists the mod's settings for `settings.toml`.
//!
//! A mod uses at least one of the first two, and each at most once. The injector
//! reads the lists and makes the changes, so mods never change the game themselves.

mod settings;

pub use settings::{Choice, Setting, SettingList, Value};

use std::ffi::c_char;
use std::sync::atomic::AtomicUsize;

/// Which function to hook.
#[repr(C)]
pub enum Function {
    /// One of the game's own, by address.
    Game(usize),
    /// One that a Windows DLL offers, by name. Both are zero-terminated.
    Windows {
        library: *const c_char,
        name: *const c_char,
    },
}

/// "When the game calls `function`, run `replacement` instead."
#[repr(C)]
pub struct Hook {
    pub function: Function,
    /// The mod's function that runs in its place.
    pub replacement: *const (),
    /// Filled in by the injector: where to call the original from now on.
    pub original: &'static AtomicUsize,
}

// The pointers are to code and fixed texts, which never change.
unsafe impl Sync for Hook {}

/// What a mod's `mod_hooks` function returns.
#[repr(C)]
pub struct HookList {
    pub first: *const Hook,
    pub count: usize,
}

/// "At `address`, change `original` to `replacement`."
#[repr(C)]
pub struct Patch {
    pub address: usize,
    /// What must be there now. If it isn't, nothing is changed.
    pub original: u32,
    /// Either a plain number or the address of something in the mod, like a text.
    pub replacement: *const (),
}

// `replacement` is only a number here, nothing is read through it.
unsafe impl Sync for Patch {}

/// What a mod's `mod_patches` function returns.
#[repr(C)]
pub struct PatchList {
    pub first: *const Patch,
    pub count: usize,
}

/// Declares the functions a mod hooks, as `original => replacement`. The
/// original is an address in the game, or a function in a Windows DLL:
///
/// ```ignore
/// hooks! {
///     0x0047_A517: extern "system" fn win_main(instance: usize) -> i32 => my_win_main;
///     "Sleep" in "kernel32.dll": extern "system" fn sleep(time: u32) => my_sleep;
/// }
/// ```
///
/// The replacement must have exactly the arguments, return type and `extern`
/// given here, or the mod won't compile. Inside it, `original::win_main(...)`
/// runs the original version.
#[macro_export]
macro_rules! hooks {
    ($(
        $function:literal $(in $library:literal)?: extern $abi:literal fn $name:ident($($arg:ident: $type:ty),* $(,)?) $(-> $ret:ty)?
            => $replacement:ident;
    )*) => {
        /// The original versions of the hooked functions.
        mod original {
            #[allow(unused_imports)]
            use super::*;

            #[allow(non_upper_case_globals)]
            pub mod addresses {
                $(pub static $name: ::std::sync::atomic::AtomicUsize =
                    ::std::sync::atomic::AtomicUsize::new(0);)*
            }

            $(
                #[allow(dead_code)]
                pub unsafe fn $name($($arg: $type),*) $(-> $ret)? {
                    let address = addresses::$name.load(::std::sync::atomic::Ordering::Relaxed);
                    let function: extern $abi fn($($type),*) $(-> $ret)? =
                        unsafe { ::std::mem::transmute(address) };
                    function($($arg),*)
                }
            )*
        }

        static HOOKS: &[$crate::Hook] = &[$(
            $crate::Hook {
                function: $crate::function!($function $(in $library)?),
                replacement: {
                    let same_signature: extern $abi fn($($type),*) $(-> $ret)? = $replacement;
                    same_signature as *const ()
                },
                original: &original::addresses::$name,
            },
        )*];

        /// The injector calls this to find out what to hook.
        #[no_mangle]
        pub extern "C" fn mod_hooks() -> $crate::HookList {
            $crate::HookList {
                first: HOOKS.as_ptr(),
                count: HOOKS.len(),
            }
        }
    };
}

/// Used by [`hooks!`].
#[doc(hidden)]
#[macro_export]
macro_rules! function {
    ($address:literal) => {
        $crate::Function::Game($address)
    };
    ($name:literal in $library:literal) => {
        $crate::Function::Windows {
            library: concat!($library, "\0").as_ptr().cast(),
            name: concat!($name, "\0").as_ptr().cast(),
        }
    };
}

/// Declares the 4-byte values a mod changes, as `address: original => replacement`:
///
/// ```ignore
/// patches! {
///     0x0040_52FC: 0x0040_561F => 0x0040_5793;
///     0x004A_425C: 0x0048_BEED => c"a new text".as_ptr();
/// }
/// ```
#[macro_export]
macro_rules! patches {
    ($($address:literal: $original:expr => $replacement:expr;)*) => {
        static PATCHES: &[$crate::Patch] = &[$(
            $crate::Patch {
                address: $address,
                original: $original,
                replacement: $replacement as *const (),
            },
        )*];

        /// The injector calls this to find out what to patch.
        #[no_mangle]
        pub extern "C" fn mod_patches() -> $crate::PatchList {
            $crate::PatchList {
                first: PATCHES.as_ptr(),
                count: PATCHES.len(),
            }
        }
    };
}
