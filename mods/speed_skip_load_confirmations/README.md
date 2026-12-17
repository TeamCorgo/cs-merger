# Skip Load Confirmations

Loading a saved game goes straight to the base or the battle.

Without the mod, a box says "Game loaded successfully." after every load. It only has a Done
button, so it just costs a click. All other messages still appear, also when loading fails.

## Settings

In `settings.toml`, next to the game:

```toml
[speed_skip_load_confirmations]
enabled = true
```

## How it works

The mod hooks one function:

| Original | Replacement |
|---|---|
| `ShowMessageViaUiDll` at `0x00477295` | `show_message_unless_loaded` |

The game uses this function for many messages. The replacement shows them all with the original,
except when the text contains "Game loaded successfully." `LoadGameFromFile` shows that in two
places:

| Called at | Message |
|---|---|
| `0x004795F5` | Game loaded successfully. Returning to Herc Base. |
| `0x00479633` | Game loaded successfully. Entering the battlefield. |

The game reads these texts from its data files. If a version of the game has them in another
language, the mod doesn't recognise them and the box appears as usual.
