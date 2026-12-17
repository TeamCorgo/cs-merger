# Modern File Dialog

Loading and saving open the modern Windows file dialog instead of the one from the 1990s. This
goes for saved games and for herc configurations.

Two things work a little differently:

- If the game can't handle the name or folder you choose, you get a warning and can choose again.
  The old dialog passed on a broken name.
- If the modern dialog can't be opened, the old one appears instead.

## Settings

In `settings.toml`, next to the game:

```toml
[modern_file_dialog]
enabled = true
```

## How it works

The game doesn't open the dialog itself. It asks `CWARSDLL.DLL`, which asks Windows. The mod
hooks the two Windows functions at the end, so it has no addresses in the game:

| Original, in `comdlg32.dll` | Replacement |
|---|---|
| `GetOpenFileNameA` | `open_file` |
| `GetSaveFileNameA` | `save_file` |

Both replacements do the same:

1. Open Windows' modern dialog, `IFileDialog`.
2. Copy the old dialog's settings to it, like the file types, the start folder and the file name.
3. Hand the result back the way the old dialog did, so the game doesn't notice the difference.

Worth knowing when you change the code:

- The game treats any file type but the first as if the player had cancelled. Choosing a file
  under "All files" therefore does nothing, with and without the mod.
- `CWARSDLL.DLL` attaches itself to the next window that opens, expecting the old dialog. The mod
  gives it a hidden window first, to keep it away from the modern one.

## Files

- `src/lib.rs`: the hooks, and the choice between the modern and the old dialog.
- `src/dialog.rs`: the modern dialog.
- `src/text.rs`: converts between the game's text and Windows' text.
