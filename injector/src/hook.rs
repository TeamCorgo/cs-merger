//! Makes the game run our functions instead of the originals, using MinHook.

use minhook::{MinHook, MH_STATUS};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The newest replacement for each hooked function.
static NEWEST: Mutex<BTreeMap<usize, usize>> = Mutex::new(BTreeMap::new());

/// From now on, calls to the game's `function` run `replacement`.
/// `original` is set to the address that runs the original version.
///
/// Several mods may hook the same function. The last one runs first, and its
/// `original` leads to the mod before it, and so on until the real original.
///
/// # Safety
/// `function` must be the address of a function, and `replacement` must
/// have the same arguments, return type and calling convention.
pub unsafe fn install(
    function: usize,
    replacement: *const (),
    original: &AtomicUsize,
) -> Result<(), MH_STATUS> {
    let mut newest = NEWEST.lock().unwrap();

    // Already hooked: take over from the earlier replacement instead.
    let target = *newest.get(&function).unwrap_or(&function) as *mut _;
    let next = MinHook::create_hook(target, replacement as *mut _)?;
    original.store(next as usize, Ordering::Relaxed);
    MinHook::enable_hook(target)?;

    newest.insert(function, replacement as usize);
    Ok(())
}
