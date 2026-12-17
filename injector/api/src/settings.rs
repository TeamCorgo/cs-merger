//! Settings that players can change in `settings.toml`.

use std::ffi::c_char;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A setting as the injector sees it. All texts are zero-terminated.
#[repr(C)]
pub struct Setting {
    pub name: *const c_char,
    /// Explains the setting to the player. One line of text per line.
    pub help: *const c_char,
    /// The values to choose from, separated by `|`.
    pub choices: *const c_char,
    /// The number of the chosen value. Holds the default until the injector
    /// has read the file.
    pub chosen: &'static AtomicUsize,
}

// The pointers are to fixed texts, which never change.
unsafe impl Sync for Setting {}

/// What a mod's `mod_settings` function returns.
#[repr(C)]
pub struct SettingList {
    pub first: *const Setting,
    pub count: usize,
}

/// A setting as its mod sees it.
pub struct Value<T> {
    pub chosen: AtomicUsize,
    kind: PhantomData<T>,
}

impl<T: Choice> Value<T> {
    pub const fn new(default: usize) -> Self {
        Self {
            chosen: AtomicUsize::new(default),
            kind: PhantomData,
        }
    }

    /// What the player chose, or else the default.
    pub fn get(&self) -> T {
        T::from_number(self.chosen.load(Ordering::Relaxed))
    }
}

/// Something to choose from: yes or no, or a list from [`settings!`](crate::settings!).
pub trait Choice {
    fn from_number(number: usize) -> Self;
}

impl Choice for bool {
    fn from_number(number: usize) -> Self {
        number != 0
    }
}

/// Declares a mod's settings, as `NAME: type = default`. This goes in the mod's
/// `src/settings.rs`, where the build looks for it to write `settings.toml`:
///
/// ```ignore
/// settings! {
///     /// How the enlarged picture looks.
///     LOOK: Look { Sharp, Smooth } = Sharp;
///     /// Show more of the map in battles.
///     WIDE_BATTLES: bool = true;
/// }
/// ```
///
/// Players see the names and values in lower case, with the comment above:
/// `look = "sharp"`. The mod reads them with `LOOK.get()` and
/// `WIDE_BATTLES.get()`.
#[macro_export]
macro_rules! settings {
    ($(
        $(#[doc = $help:literal])+
        $name:ident: $type:tt $({ $($choice:ident),+ $(,)? })? = $default:ident;
    )*) => {
        $(
            $(
                #[derive(Clone, Copy, Debug, PartialEq)]
                pub enum $type {
                    $($choice),+
                }

                impl $crate::Choice for $type {
                    fn from_number(number: usize) -> Self {
                        [$($type::$choice),+][number]
                    }
                }
            )?

            $(#[doc = $help])+
            pub static $name: $crate::Value<$type> =
                $crate::Value::new($crate::setting!(@number $type $default));
        )*

        pub static SETTINGS: &[$crate::Setting] = &[$(
            $crate::Setting {
                name: concat!(stringify!($name), "\0").as_ptr().cast(),
                help: concat!($($help, "\n",)+ "\0").as_ptr().cast(),
                choices: $crate::setting!(@choices $type $($($choice)+)?).as_ptr().cast(),
                chosen: &$name.chosen,
            },
        )*];

        /// The injector calls this to find out what the player can set.
        #[cfg(windows)]
        #[no_mangle]
        pub extern "C" fn mod_settings() -> $crate::SettingList {
            $crate::SettingList {
                first: SETTINGS.as_ptr(),
                count: SETTINGS.len(),
            }
        }
    };
}

/// Used by [`settings!`].
#[doc(hidden)]
#[macro_export]
macro_rules! setting {
    (@number bool $value:ident) => {
        $value as usize
    };
    (@number $type:tt $value:ident) => {
        $type::$value as usize
    };
    (@choices bool) => {
        "false|true\0"
    };
    (@choices $type:tt $first:ident $($other:ident)*) => {
        concat!(stringify!($first), $("|", stringify!($other),)* "\0")
    };
}
