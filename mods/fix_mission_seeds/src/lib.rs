//! Fix Mission Seeds: every new mission gets its own random seed.
//!
//! The game uses the clock as the seed. It makes several missions in a row, faster
//! than the clock moves on, so they can get the same seed and become the same mission.

use injector_api::hooks;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::mem::transmute;

// original => replacement
hooks! {
    // Game function InitMissionParams: starts a new mission.
    0x0046_5525: extern "C" fn init_mission_params(
        mission: *mut Mission, kind: i32, region: i32, world: i32, difficulty: i32, pay: i32,
    ) => init_mission_with_random_seed;
}

/// The start of the game's data about a mission. The game fills in the rest.
#[repr(C)]
struct Mission {
    region: i32,
    world: i32,
    kind: i32,
    difficulty: i32,
    pay: i32,
    /// Decides the rest of the mission, including its map.
    seed: i32,
    /// From 1 to 3.
    length: i32,
}

/// Does the same as the original, except for the seed.
extern "C" fn init_mission_with_random_seed(
    mission: *mut Mission,
    kind: i32,
    region: i32,
    world: i32,
    difficulty: i32,
    pay: i32,
) {
    let start = Mission {
        region,
        world,
        kind,
        difficulty,
        pay,
        seed: random_seed(), // original: the clock + 1
        length: unsafe { random_range(1, 3) },
    };
    unsafe {
        mission.write(start);
        finalize_mission_params(mission);
    }
}

/// A random number from 1 to 0x7FFF_FFFF.
///
/// The game adds various small numbers to the seed, and its random numbers get stuck
/// if the result is 0. That can't happen with a positive seed.
fn random_seed() -> i32 {
    // Rust gives every `RandomState` new keys, which start from Windows' own random
    // numbers. Hashing nothing with them leaves just a random number.
    let random = RandomState::new().build_hasher().finish();
    ((random >> 33) as i32).max(1)
}

/// Game function RandomRange, with the game's main random numbers.
unsafe fn random_range(min: i32, max: i32) -> i32 {
    const GAME_RANDOM: usize = 0x0051_445C;
    let function: extern "C" fn(usize, i32, i32) -> i32 = transmute(0x0047_E1A0_usize);
    function(GAME_RANDOM, min, max)
}

/// Game function FinalizeMissionParams. The original gives it only zeros too.
unsafe fn finalize_mission_params(mission: *mut Mission) {
    let function: extern "C" fn(*mut Mission, i32, i32, i32, i32, i32, i32) =
        transmute(0x0046_56A4_usize);
    function(mission, 0, 0, 0, 0, 0, 0);
}
