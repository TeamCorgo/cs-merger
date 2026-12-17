//! Changes single values in the game's memory.

use std::io;
use std::ptr::{read_unaligned, write_unaligned};
use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{VirtualProtect, PAGE_EXECUTE_READWRITE};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

/// Changes the value at `address` from `original` to `replacement`.
/// Changes nothing and fails if `original` isn't what is there now.
///
/// # Safety
/// The game must be able to work with `replacement`, and must not be using the
/// value right now.
pub unsafe fn apply(address: usize, original: u32, replacement: u32) -> io::Result<()> {
    let value = address as *mut u32;

    // The game's code and tables are read-only, so unlock them while writing.
    let mut protection = 0;
    if VirtualProtect(value.cast(), 4, PAGE_EXECUTE_READWRITE, &mut protection) == 0 {
        return Err(io::Error::last_os_error());
    }
    let found = read_unaligned(value);
    if found == original {
        write_unaligned(value, replacement);
    }
    VirtualProtect(value.cast(), 4, protection, &mut protection);
    // The value may be part of an instruction.
    FlushInstructionCache(GetCurrentProcess(), value.cast(), 4);

    if found == original {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "expected {original:#x} there but found {found:#x}"
        )))
    }
}
