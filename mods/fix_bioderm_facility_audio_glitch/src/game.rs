//! The game's own data that we use.

/// Mouse buttons: bit 0x10 is the left button now, 0x40 the left button last frame.
const MOUSE_BUTTONS: *const u32 = 0x004B_B788 as _;
/// The key that this frame's key event is for, as a scan code. 0 for none.
const KEY_SCAN_CODE: *mut i32 = 0x004B_B780 as _;
/// The character that goes with it.
const KEY_CHARACTER: *mut i32 = 0x004B_B784 as _;
/// Which keys are down, by scan code. Windows messages keep it up to date.
const KEYS_DOWN: *const [u8; 256] = 0x0051_4334 as _;
/// The screen the base is on (`ShellState.nScreen`).
const SCREEN: *const i32 = (0x004A_7058 + 79) as _;

/// The Bio Room, and the panels of its four stations.
const BIO_ROOM_SCREENS: [i32; 5] = [0x08, 0x0C, 0x0F, 0x10, 0x11];

/// Scan codes of the station keys: M, V, L and B.
const STATION_KEYS: [usize; 4] = [0x32, 0x2F, 0x26, 0x30];

pub unsafe fn left_button_pressed() -> bool {
    MOUSE_BUTTONS.read_volatile() & 0x50 == 0x10
}

pub unsafe fn key_pressed() -> usize {
    (KEY_SCAN_CODE.read_volatile() & 0xFF) as usize
}

/// Makes the game act as if no key was pressed this frame.
pub unsafe fn forget_key() {
    KEY_SCAN_CODE.write_volatile(0);
    KEY_CHARACTER.write_volatile(0);
}

pub unsafe fn keys_down() -> [bool; 256] {
    KEYS_DOWN.read_volatile().map(|down| down != 0)
}

pub unsafe fn in_bio_room() -> bool {
    BIO_ROOM_SCREENS.contains(&SCREEN.read_unaligned())
}

pub fn is_station_key(key: usize) -> bool {
    STATION_KEYS.contains(&key)
}
