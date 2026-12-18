# Skip Herc Bay Animations

Skips the intro and door animations in three places at the base:

- the intro of Manage Hercs
- the intro of Purchase New Herc
- the doors of the Bio Room's stations, Biovat, Medvat, VR Training and Link, opening and closing

The screens appear at once, as they look when the animation has finished.

## Settings

In `settings.toml`, next to the game:

```toml
[speed_skip_herc_bay_animations]
enabled = true
```

## How it works

### Manage Hercs and Purchase New Herc

At a graphics detail level of 50 or lower, the game itself skips these two intros. In each place,
it compares the detail level with 50 and jumps to its low-detail path. The mod changes three of
those jumps from "if 50 or lower" (`jle`, `0x7E`) to "always" (`jmp`, `0xEB`), so the game runs its
own code for low detail:

| Function | Address | Low-detail path |
|---|---|---|
| `AnimateHercManageScreen` | `0x0041886F` | Draws the finished picture instead of the intro |
| `CompleteHercManageIntroAnimation` | `0x00418783` | Goes on without waiting for the intro |
| `FinishHercBuyIntro` | `0x00416DAD` | Stops the intro and draws the finished screen |

### The Bio Room's doors

The mod hooks one function:

| Original | Replacement |
|---|---|
| `AnimateBioRoom` at `0x0040C8F1` | `animate_bio_room_fast` |

The doors can't just be skipped. Each one paints the station and its colours, and the next
animation only draws its changes on top. So when a door opens or closes, the mod plays all of it in
one frame, without its sounds: for each picture, it marks the next one as due now (`+0x48` of the
animation player at room `+0x74`) and draws it, until the animation reports that it has finished.
Then the original runs, sees the door finished, and goes on as usual.

A station's side panel slides away while its door closes, and the next station waits until it has
gone (`0x004AFFBC` is 0 again). While the panel is still there, the door closes as normal, so the
room never goes back to its idle state before the panel has gone.

| | Without the mod | With the mod |
|---|---|---|
| Manage Hercs intro | 2.4 s | 0.04 s |
| Purchase New Herc intro | 1.0 s | 0.04 s |
| Medvat door opening | 2.2 s | 0.03 s |
| Medvat door closing | 2.4 s | 0.2 s, the time the side panel takes |

| File | What is in it |
|---|---|
| `src/lib.rs` | The patches, the hook and the replacement |
| `src/game.rs` | The game's data and functions that it uses |
