//! Fix Bioderm Facility Audio Glitch: in the Bio Room, holding the mouse button or a
//! key on a station opens it once, instead of again and again with a click each time.

mod game;

use injector_api::hooks;
use std::sync::Mutex;

// original => replacement
hooks! {
    // Game function GetBioRoomHotspotAtCursor: the station under the mouse. Its only
    // caller opens or closes that station whenever the left button is held.
    0x0040_CBBD: extern "C" fn station_at_mouse() -> i32 => station_clicked;

    // Game function PollInputState: reads the keyboard and mouse once per frame.
    // The Bio Room opens a station from one screen and closes it from another, so
    // repeats are caught here, before either of them sees the key.
    0x0042_7A40: extern "C" fn read_input() => read_input_without_repeats;
}

/// What `station_at_mouse` gives for no station.
const NO_STATION: i32 = -1;

/// The station under the mouse, but only on the frame the left button goes down.
extern "C" fn station_clicked() -> i32 {
    unsafe {
        let station = original::station_at_mouse();
        if game::left_button_pressed() {
            station
        } else {
            NO_STATION
        }
    }
}

/// Which keys were down when the input was read last time.
static WAS_DOWN: Mutex<[bool; 256]> = Mutex::new([false; 256]);

/// Windows repeats a held key, and the game opens or closes a station for each
/// repeat. In the Bio Room, this drops a station key that was already down last
/// frame, so only the first press counts.
extern "C" fn read_input_without_repeats() {
    unsafe {
        original::read_input();
        let mut was_down = WAS_DOWN.lock().unwrap();
        let key = game::key_pressed();
        if game::in_bio_room() && game::is_station_key(key) && was_down[key] {
            game::forget_key();
        }
        *was_down = game::keys_down();
    }
}
