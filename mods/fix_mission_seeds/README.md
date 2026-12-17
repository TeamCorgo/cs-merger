# Fix Mission Seeds

Gives every new mission its own random seed, so the missions you can choose from are no longer
copies of each other.

A mission's seed decides its situation, its script and its map. The game uses the clock as the
seed, but Windows only moves that clock every 10 to 16 milliseconds. The game makes nine missions
in a row, and a modern PC is fast enough to make several before the clock moves on. Those get the
same seed.

Missions that are already in a saved game stay as they are. Two missions can still be on the same
planet by chance, but each one has its own map.

## Settings

In `settings.toml`, next to the game:

```toml
[fix_mission_seeds]
enabled = true
```

## How it works

The mod hooks one function:

| Original | Replacement |
|---|---|
| `InitMissionParams` at `0x00465525` | `init_mission_with_random_seed` |

The replacement does the same as the original, except for the seed:

| | Seed |
|---|---|
| Original | `GetTickCount() + 1` |
| Replacement | A random number from 1 to `0x7FFFFFFF` |

The random numbers start from Windows' own, through Rust's standard library. Seeds are always
positive, because the game adds small numbers to them and its random numbers get stuck if the
result is 0.

The campaign, Quick Start, hotseat and multiplayer all use this function. In multiplayer, the host
sends the finished mission with its seed to the other players, so only the host needs the mod.
