# Persistent Wrecks

Destroyed units stay on the map as wrecks for the whole battle. Without the mod, they disappear at
the start of the next turn.

Wrecks are only there to look at. Units can walk over them, and they don't count as enemies for the
mission or for the computer's units.

In network games, every player needs the same choice, on or off. The game compares the units on
each PC, and treats a wreck that only exists on one of them as an error.

## Settings

In `settings.toml`, next to the game:

```toml
[change_persistent_wrecks]
enabled = true
```

## How it works

The mod changes two places in the game:

| Function | Address | Original | Replacement |
|---|---|---|---|
| `StartPlayerTurn` | `0x0044FC5A` | Removes wrecks from the battle | Leaves wrecks alone |
| `UpdateActorCellOccupancy` | `0x004576D0` | Puts everything on its hex | `occupy_hex_unless_wreck`: the same, but not for wrecks |

### Start of a turn

`StartPlayerTurn` is a long function, so the mod changes only the 4 bytes that matter. For each
unit, the game makes two checks, and each of them can remove the unit:

1. Is it a wreck?
2. Is it a Cybrid without a living pilot?

With the mod, the game goes straight to the next unit when it finds a wreck. That skips both checks,
because a Cybrid's wreck would otherwise still be removed by the second one.

### Loading a saved battle

When the game loads a battle, it puts every unit back on its hex. A wreck would then block that hex
for other units, so the mod leaves wrecks out.
