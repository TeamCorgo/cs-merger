# Fit Zoom

Enlarges the game to fill its window, and keeps its shape. In battles, it also shows more of the
map when the window is wider or taller than the original 640 x 480. You can choose to have battles
only enlarged, or left as they are in the game.

The mouse, the right-click menu, the line of help text and the movies are adjusted to match. In
windowed mode, the window opens at a bigger size.

## Settings

In `settings.toml`, next to the game:

```toml
[fit_zoom]
enabled = true
look = "sharp"
battles = "wide"
```

- `look`: `"sharp"` keeps the hard edges of the pixels, `"smooth"` blends them.
- `battles`: how the battle map looks. The base screens, and battle popups like the pilot's page,
  are always enlarged.

| `battles` | Enlarged | More of the map |
|---|---|---|
| `"wide"` | Yes | Yes, as far as the shape of the window allows |
| `"enlarged"` | Yes | No |
| `"original"` | No: 640 x 480, centred in the window | No |

## How it works

The game draws a small picture and copies it to the window as it is. The mod chooses the size of
that picture in battles, chooses where it goes in the window, and enlarges it on the way there.

These are the functions it hooks:

| Original | What it does | Replacement |
|---|---|---|
| `0x0047822D` | Sets the size of the picture | `choose_battle_size` |
| `0x0047831C` | Decides where the picture goes | `place_enlarged` |
| `0x00480BB0` | Copies the picture to the window | `copy_enlarged` |
| `0x0047D900` | Takes in the mouse position | `set_mouse_scaled` |
| `0x004766A9` | Writes the line of help text | `show_help_line_below` |
| `TrackPopupMenu` in `user32.dll` | Opens the right-click menu | `track_popup_menu_scaled` |
| `MoveWindow` in `user32.dll` | Places the movies | `move_movie` |

Worth knowing when you change the code:

- The picture can be at most 1200 pixels high, because the game can't handle more.
- The art for the bottom bar and the left column in battles has a fixed length. In bigger pictures
  the game leaves a black gap after it, which `src/art.rs` fills.
- The game has an unfinished zoom of its own, which gets the mouse position wrong. The mod keeps
  it switched off.
- The game asks for a picture of -1 x -1 when the battle map comes on screen, and for another size
  when it goes: at the end of a battle, or for a popup. That is how the mod knows that the map is
  on screen. With `battles = "original"`, it places the map centred at its own size, and the rest
  enlarged. The game doesn't place a 640 x 480 picture again when only the screen changes, so the
  mod does it itself each time.

## Files

- `src/lib.rs`: the hooks and their replacements.
- `src/settings.rs`: what players can choose.
- `src/game.rs`: the game's variables that the mod uses.
- `src/layout.rs`: calculates sizes and positions.
- `src/picture.rs`: gets the picture from Windows, and the enlarged one to the window.
- `src/render.rs`: enlarges the picture, sharp or smooth.
- `src/art.rs`: fills the gaps in the battle screen.
