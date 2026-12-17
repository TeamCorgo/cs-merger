//! Fix Reaction Baiting: the target may only return fire if the attacker's shot
//! really happens.
//!
//! In the original, ordering an attack with an empty or recharging weapon gives the
//! target a 50% chance to fire anyway, so players can make the enemy waste its shots.
//! Network games never had this problem.

mod game;

use game::Combat;
use injector_api::hooks;

// original => replacement
hooks! {
    // Game function FireSelectedUnitWeapons: the selected unit attacks its target.
    0x0044_F290: extern "C" fn fire_selected_unit_weapons(
        combat: Combat, weapon: i32, voice: i32,
    ) -> i32 => attack_without_baiting;
}

/// Does the same as the original, except for the part marked as the fix.
///
/// `weapon` is 0 to 7, or negative to let the game choose. Returns 1 if the unit
/// fired, or 0.
extern "C" fn attack_without_baiting(combat: Combat, weapon: i32, voice: i32) -> i32 {
    unsafe {
        if combat.active_player_is_human() {
            combat.show_weapons_popup();
        }
        let weapon = if weapon < 0 {
            match choose_weapon(combat, voice != 0) {
                Some(weapon) => weapon,
                None => return 0,
            }
        } else {
            weapon
        };
        if combat.is_network_game() {
            attack_in_network_game(combat, weapon)
        } else {
            attack(combat, weapon)
        }
    }
}

/// With `voice`, the player hears why there is no weapon to fire.
unsafe fn choose_weapon(combat: Combat, voice: bool) -> Option<i32> {
    let unit = combat.ready_unit()?;
    let targeting = combat.targeting(unit)?;
    let weapon = combat.choose_weapon(&targeting);
    if weapon.is_none() && voice && unit.owner() == combat.viewing_player() {
        combat.say_no_weapon_chosen();
    }
    weapon
}

/// Network games already do it right: no shot, no return fire.
unsafe fn attack_in_network_game(combat: Combat, weapon: i32) -> i32 {
    let target_returns_fire = game::coin_flip();
    if fire(combat, weapon) == 0 {
        return 0;
    }
    if target_returns_fire {
        combat.target_returns_fire();
    }
    1
}

unsafe fn attack(combat: Combat, weapon: i32) -> i32 {
    let mut target_returns_fire = game::coin_flip();
    let we_fire_first = game::coin_flip();

    let mut fired = 0;
    if we_fire_first {
        fired = fire(combat, weapon);
    }

    // The fix. The original leaves out this check.
    let shot_happens = if we_fire_first {
        fired != 0
    } else {
        can_fire(combat, weapon)
    };
    if !shot_happens {
        target_returns_fire = false;
    }

    if target_returns_fire {
        combat.target_returns_fire();
    }
    if !we_fire_first {
        fired = fire(combat, weapon);
    }
    fired
}

/// Returns 0 if nothing was fired. The game then says why, if it was the player's unit.
unsafe fn fire(combat: Combat, weapon: i32) -> i32 {
    match combat.ready_unit() {
        Some(unit) => combat.fire_weapon(unit, weapon),
        None => 0,
    }
}

/// Asks the game's own check, which firing uses too, but without firing.
unsafe fn can_fire(combat: Combat, weapon: i32) -> bool {
    let Some(unit) = combat.ready_unit() else {
        return false;
    };
    let Some(targeting) = combat.targeting(unit) else {
        return false;
    };
    combat.can_fire(&targeting, weapon)
}
