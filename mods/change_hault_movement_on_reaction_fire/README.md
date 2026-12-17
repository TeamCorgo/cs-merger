# Halt Movement on Reaction Fire

When an enemy shoots at your unit while it walks, the unit stops on the hex it is on. It doesn't
matter whether the shot hits or misses. You can then decide what to do, instead of watching the unit
walk on through enemy fire.

Enemies that see the unit on the same hex still get their shots before it stops. The computer's
units don't stop when you shoot at them.

This only matters in battles with reaction fire:

| Game | Reaction fire |
|---|---|
| Network, hotseat | An option when you set up the game |
| Single player | Off, unless a hidden setting in the game's `CStorm.ini` turns it on |

## Settings

In `settings.toml`, next to the game:

```toml
[change_hault_movement_on_reaction_fire]
enabled = true
```

## How it works

The mod hooks one function:

| Original | Replacement |
|---|---|
| `FireWeaponAtActor` at `0x00452950` | `fire_at_unit_and_halt_it` |

The game only uses this function for reaction fire. The replacement fires with the original, and
then sets the target's stop flag (unit `+0x56`) to 3. The game does the same when a walking unit
spots an enemy.

It leaves the flag alone in these cases:

- **The weapon didn't fire.**
- **The target isn't the player's unit.**
- **The unit is on the last hex of its path.** It stops there anyway. The game would keep the flag,
  and stop the unit's next move after one hex.

| File | What is in it |
|---|---|
| `src/lib.rs` | The hook and the replacement |
| `src/game.rs` | The game's data that it uses |
