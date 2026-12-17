# Direct Exit

Closes the game at once when you quit from the title screen.

Without the mod, Exit Game and the Esc key first fade out the screen and show an ad for
CyberStorm 2, which stays until you press a key or click. The mod skips both.

## Settings

In `settings.toml`, next to the game:

```toml
[direct_exit]
enabled = true
```

## How it works

The title screen has a table that says where the game's code continues for each button. Exit
Game and Esc share one entry, and the mod changes only that:

| | Address |
|---|---|
| Table entry | `0x004052FC` |
| Original: show the ad, then quit | `0x0040561F` |
| Replacement: quit | `0x00405793` |

The replacement is the game's own way to quit. It also goes there when the picture for the ad,
`SEQUEL.ART`, is missing, so the game still shuts down normally.
