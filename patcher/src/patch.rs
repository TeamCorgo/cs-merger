//! The patch itself. Pure functions on bytes: no file access here.
//!
//! The import table is a list of 20-byte entries (one per DLL) ending in an
//! empty entry, with other data packed right behind it, so it can't grow in
//! place. We copy it into the zero padding at the end of `.idata`, append an
//! entry for our DLL and point the PE header at the copy.
//!
//! Every offset below is only valid for the one build identified by
//! `ORIGINAL_SHA256`, which is why nothing is changed unless the hash matches.

use sha2::{Digest, Sha256};

/// The DLL the game will load at startup.
pub const DLL_NAME: &str = "injector.dll";
/// The function `DLL_NAME` must export under exactly this name. The game never
/// calls it, but Windows refuses to start the game if it is missing.
pub const DLL_EXPORT: &str = "InjectorVersion";

const ORIGINAL_SHA256: &str = "b9d950fe3682885943ae1e7fe1b68a1b1e7b9b0c6d44fa426459eb879965b181";
/// What `patch` produces. Update this when changing anything about the patch:
/// `patch` stops and prints the new value if it doesn't match.
const PATCHED_SHA256: &str = "adceb243b6b29e4988fba17ceadef8b8ef50e2be924e08062f47aae4630a8789";

/// `.idata` section: where it sits in memory (RVA) and in the file.
const IDATA_RVA: u32 = 0x11_5000;
const IDATA_FILE: usize = 0xA_5A00;
const IDATA_END: usize = 0xA_6C00;

const OLD_TABLE: usize = IDATA_FILE;
const OLD_ENTRIES: usize = 6;
const ENTRY_SIZE: usize = 20;

/// Start of the zero padding we use for the new table.
const NEW_TABLE: usize = 0xA_6A90;

// Layout of the new block, relative to NEW_TABLE.
const TABLE_SIZE: usize = (OLD_ENTRIES + 2) * ENTRY_SIZE; // old + ours + empty
const LOOKUP: usize = TABLE_SIZE;
const ADDRESS: usize = LOOKUP + 8;
const EXPORT_NAME: usize = ADDRESS + 8; // 2-byte hint, then the name
const DLL_NAME_AT: usize = (EXPORT_NAME + 2 + DLL_EXPORT.len() + 1).next_multiple_of(2);
const BLOCK_SIZE: usize = DLL_NAME_AT + DLL_NAME.len() + 1;

const _: () = assert!(
    NEW_TABLE + BLOCK_SIZE <= IDATA_END,
    "names too long for the free space"
);

/// 32-bit PE header fields to change: (file offset, new value).
const HEADER_CHANGES: [(usize, u32); 4] = [
    // Checksum. Windows ignores it for normal programs; 0 means "not set".
    (0xD8, 0),
    // Stack reserve: 48 KB -> 1 MB, so Rust hooks have room to work.
    (0xE0, 0x10_0000),
    // Import table address and size.
    (0x100, rva(NEW_TABLE)),
    (0x104, TABLE_SIZE as u32),
];

#[derive(Debug, PartialEq)]
pub enum State {
    Original,
    Patched,
    Unknown,
}

/// Works out what an exe is by its hash.
pub fn identify(exe: &[u8]) -> State {
    match sha256(exe).as_str() {
        ORIGINAL_SHA256 => State::Original,
        PATCHED_SHA256 => State::Patched,
        _ => State::Unknown,
    }
}

/// Returns the patched exe, or `None` if `exe` isn't the known original.
pub fn patch(exe: &[u8]) -> Option<Vec<u8>> {
    if identify(exe) != State::Original {
        return None;
    }
    let patched = apply(exe);
    assert_eq!(sha256(&patched), PATCHED_SHA256, "update PATCHED_SHA256");
    Some(patched)
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn apply(exe: &[u8]) -> Vec<u8> {
    let mut out = exe.to_vec();
    for (offset, value) in HEADER_CHANGES {
        put(&mut out, offset, value);
    }

    out.copy_within(OLD_TABLE..OLD_TABLE + OLD_ENTRIES * ENTRY_SIZE, NEW_TABLE);

    let entry = NEW_TABLE + OLD_ENTRIES * ENTRY_SIZE;
    put(&mut out, entry, rva(NEW_TABLE + LOOKUP));
    put(&mut out, entry + 12, rva(NEW_TABLE + DLL_NAME_AT));
    put(&mut out, entry + 16, rva(NEW_TABLE + ADDRESS));

    // Both tables start out pointing at the name; Windows overwrites ADDRESS.
    put(&mut out, NEW_TABLE + LOOKUP, rva(NEW_TABLE + EXPORT_NAME));
    put(&mut out, NEW_TABLE + ADDRESS, rva(NEW_TABLE + EXPORT_NAME));

    put_bytes(&mut out, NEW_TABLE + EXPORT_NAME + 2, DLL_EXPORT.as_bytes());
    put_bytes(&mut out, NEW_TABLE + DLL_NAME_AT, DLL_NAME.as_bytes());
    out
}

/// Converts a file offset inside `.idata` to its address in memory.
const fn rva(file_offset: usize) -> u32 {
    IDATA_RVA + (file_offset - IDATA_FILE) as u32
}

fn put(buf: &mut [u8], offset: usize, value: u32) {
    put_bytes(buf, offset, &value.to_le_bytes());
}

fn put_bytes(buf: &mut [u8], offset: usize, bytes: &[u8]) {
    buf[offset..offset + bytes.len()].copy_from_slice(bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in with the same layout, since the real exe can't be shipped.
    fn fake_exe() -> Vec<u8> {
        let mut exe = vec![0; 0xB_3C00];
        exe[OLD_TABLE..OLD_TABLE + OLD_ENTRIES * ENTRY_SIZE].fill(0x11);
        exe
    }

    fn get(buf: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap())
    }

    fn text(buf: &[u8], rva: u32) -> &str {
        let start = (rva - IDATA_RVA) as usize + IDATA_FILE;
        let len = buf[start..].iter().position(|&b| b == 0).unwrap();
        std::str::from_utf8(&buf[start..start + len]).unwrap()
    }

    #[test]
    fn adds_our_dll_after_the_existing_imports() {
        let old = fake_exe();
        let new = apply(&old);
        let old_len = OLD_ENTRIES * ENTRY_SIZE;
        assert_eq!(new.len(), old.len());
        assert_eq!(
            new[NEW_TABLE..NEW_TABLE + old_len],
            old[OLD_TABLE..OLD_TABLE + old_len]
        );

        let entry = NEW_TABLE + old_len;
        assert_eq!(text(&new, get(&new, entry + 12)), DLL_NAME);
        let lookup = (get(&new, entry) - IDATA_RVA) as usize + IDATA_FILE;
        assert_eq!(text(&new, get(&new, lookup) + 2), DLL_EXPORT);
        assert_eq!(get(&new, lookup + 4), 0, "lookup table must be terminated");
        assert!(new[entry + ENTRY_SIZE..entry + 2 * ENTRY_SIZE]
            .iter()
            .all(|&b| b == 0));
    }

    #[test]
    fn unknown_files_are_refused() {
        for exe in [vec![], vec![0; 10], fake_exe(), apply(&fake_exe())] {
            assert_eq!(identify(&exe), State::Unknown);
            assert!(patch(&exe).is_none());
        }
    }
}
