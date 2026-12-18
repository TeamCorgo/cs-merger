//! Halt Movement on Reaction Fire: when an enemy shoots at the player's walking unit,
//! hit or miss, the unit stops, so the player can react.

mod game;

use game::{Combat, Unit};
use injector_api::hooks;

// original => replacement
hooks! {
    // Game function FireWeaponAtActor: a unit fires at another unit. The game only
    // uses this for reaction fire, so the target is always a unit on the move.
    0x0045_2950: extern "C" fn fire_at_unit(
        combat: Combat, shooter: Unit, target: Unit, weapon: i32,
    ) -> i32 => fire_at_unit_and_halt_it;
}

/// Returns 1 if the weapon fired, or 0.
extern "C" fn fire_at_unit_and_halt_it(
    combat: Combat,
    shooter: Unit,
    target: Unit,
    weapon: i32,
) -> i32 {
    unsafe {
        let fired = original::fire_at_unit(combat, shooter, target, weapon);
        // A unit on its last hex stops anyway. The game would then keep our request,
        // and stop the unit's next move after one hex.
        if fired != 0 && target.owner() == combat.viewing_player() && target.has_hexes_to_go() {
            target.halt();
        }
        fired
    }
}
