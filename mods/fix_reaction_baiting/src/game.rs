//! The game's own data and functions that we use.

use std::mem::{transmute, MaybeUninit};

const WEAPONS: usize = 8;

/// The game's data about the battle.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Combat(*mut u8);

/// The game's data about a unit in the battle.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Unit(*mut u8);

/// Who attacks what, from where. Only the game looks inside.
#[repr(C, align(4))]
pub struct Targeting(MaybeUninit<[u8; 0xB4]>);

/// The game's data isn't always aligned.
unsafe fn read<T: Copy>(data: *mut u8, offset: usize) -> T {
    data.add(offset).cast::<T>().read_unaligned()
}

impl Unit {
    unsafe fn id(self) -> i32 {
        read(self.0, 0x00)
    }

    pub unsafe fn owner(self) -> i32 {
        read(self.0, 0x08)
    }

    /// 0 if there is none.
    unsafe fn target(self) -> i32 {
        read(self.0, 0x0C)
    }

    unsafe fn can_act(self) -> bool {
        let alive: u8 = read(self.0, 0x88);
        let removed: u8 = read(self.0, 0x89);
        alive != 0 && removed == 0
    }
}

impl Combat {
    /// The selected unit, if it is able to do something.
    pub unsafe fn ready_unit(self) -> Option<Unit> {
        let unit = Unit(read(self.0, 0x38));
        (!unit.0.is_null() && unit.can_act()).then_some(unit)
    }

    pub unsafe fn is_network_game(self) -> bool {
        read::<i32>(self.0, 0x2C2) != 0
    }

    pub unsafe fn viewing_player(self) -> i32 {
        read(self.0, 0x986)
    }

    pub unsafe fn active_player_is_human(self) -> bool {
        read::<i32>(self.0, 0x992) != 0
    }

    /// Where the game keeps its thoughts about each weapon.
    unsafe fn evaluation(self) -> *mut u8 {
        self.0.add(0x9A6)
    }

    /// Why the weapon can't fire, or 0 if it can. Filled in by `choose_weapon`.
    unsafe fn problem_with(self, weapon: usize) -> i32 {
        read(self.0, 0xA85 + weapon * 0x6E)
    }

    /// Game function ShowBattlePopup.
    pub unsafe fn show_weapons_popup(self) {
        const WEAPONS_POPUP: i32 = 2;
        let function: extern "C" fn(Combat, i32) = transmute(0x0044_A190_usize);
        function(self, WEAPONS_POPUP);
    }

    /// Game function BuildTargetingInfo. Gives nothing if the unit has no target.
    pub unsafe fn targeting(self, unit: Unit) -> Option<Targeting> {
        if unit.target() == 0 {
            return None;
        }
        let function: extern "C" fn(Combat, *mut Targeting, i32, i32) =
            transmute(0x0045_A9F0_usize);
        let mut targeting = Targeting(MaybeUninit::zeroed());
        function(self, &mut targeting, unit.id(), unit.target());
        Some(targeting)
    }

    /// Game function ChooseWeaponToFire. Gives nothing if no weapon will do.
    pub unsafe fn choose_weapon(self, targeting: &Targeting) -> Option<i32> {
        let function: extern "C" fn(*mut u8, *const Targeting, i32, i32) -> i32 =
            transmute(0x0045_D830_usize);
        let weapon = function(self.evaluation(), targeting, 0, 0);
        (weapon >= 0).then_some(weapon)
    }

    /// Game functions EvaluateAllWeapons and CheckWeaponCanFire.
    pub unsafe fn can_fire(self, targeting: &Targeting, weapon: i32) -> bool {
        let evaluate: extern "C" fn(*mut u8, *const Targeting, i32) = transmute(0x0045_D6B0_usize);
        let check: extern "C" fn(*mut u8, i32) -> i32 = transmute(0x0045_CC60_usize);
        evaluate(self.evaluation(), targeting, 0);
        check(self.evaluation(), weapon) == 0
    }

    /// Game function FireUnitWeapon. Returns 1 if the weapon fired, or 0.
    pub unsafe fn fire_weapon(self, unit: Unit, weapon: i32) -> i32 {
        const ROLL_TO_HIT: i32 = -1;
        let function: extern "C" fn(Combat, Unit, i32, i32, i32) -> i32 =
            transmute(0x0045_2980_usize);
        function(self, unit, unit.target(), weapon, ROLL_TO_HIT)
    }

    /// Game function TryTargetReturnFire.
    pub unsafe fn target_returns_fire(self) {
        let function: extern "C" fn(Combat) -> i32 = transmute(0x0044_F520_usize);
        function(self);
    }

    /// Game function PlayVoiceMessage, with one message if some weapon could have
    /// fired, and another if none could.
    pub unsafe fn say_no_weapon_chosen(self) {
        let some_could_fire = (0..WEAPONS).any(|weapon| self.problem_with(weapon) == 0);
        let message = if some_could_fire { 0x18A } else { 0x18B };
        let function: extern "C" fn(i32, i32) = transmute(0x0046_CBC6_usize);
        function(message, 0);
    }
}

/// Game function StepLfsrRandom, with the game's main random numbers.
pub unsafe fn coin_flip() -> bool {
    const GAME_RANDOM: usize = 0x0051_445C;
    let function: extern "C" fn(usize) -> u32 = transmute(0x0047_E160_usize);
    function(GAME_RANDOM) % 2 != 0
}
