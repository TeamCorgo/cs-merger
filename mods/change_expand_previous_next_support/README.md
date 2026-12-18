# Expand Previous/Next Support

The `,` and `.` keys choose the previous and next unit on more screens, and the mouse's Back and
Forward side buttons act like them:

| Screen | Back or `,` | Forward or `.` |
|---|---|---|
| Battle | Previous unit | Next unit |
| Bio Room | Previous pilot | Next pilot |
| Herc Upgrade | Previous Herc | Next Herc |

- **Battle and Bio Room**: the game already does this for the keys. The mod adds the side buttons.
- **Herc Upgrade**: the game doesn't do this, so the mod adds the keys, and the side buttons with
  them. It also adds `<` and `>` buttons to the screen, to the right of Done and Cancel. It wraps around
  at either end of the fleet, and keeps your changes to the Herc, as Done does. Holding a key down
  switches once, not again and again.

The other Herc Bay screens still don't react to `,` and `.`, so the buttons do nothing there.

The buttons act like those keys on an English keyboard, whatever keyboard you have.

The side buttons, the keys in Herc Upgrade and the `<` and `>` buttons each have a setting, so any
of them can be switched off.

## Settings

In `settings.toml`, next to the game:

```toml
[change_expand_previous_next_support]
enabled = true

# The mouse's Back and Forward side buttons act like the , and . keys.
mouse_side_buttons = true

# In Herc Upgrade, the , and . keys switch to the previous and next Herc, and so
# do the side buttons if they are on. Changes are kept, as Done keeps them.
herc_upgrade_keys = true

# In Herc Upgrade, < and > buttons switch to the previous and next Herc.
# Changes are kept, as Done keeps them.
herc_upgrade_buttons = true
```

## How it works

The mod hooks three functions:

| Original | Replacement | What it adds |
|---|---|---|
| `MainWndProc` at `0x004797F4` | `handle_side_buttons` | The side buttons, on every screen |
| `HandleHercUpgradeInput` at `0x004199E8` | `switch_herc_or_handle_input` | `,` and `.`, and the `<` and `>` buttons, in Herc Upgrade |
| `OpenHercUpgradeScreen` at `0x004194C4` | `open_with_buttons` | The `<` and `>` buttons |

### The side buttons

`MainWndProc` handles the messages that Windows sends to the game's window. It only knows the left
and right mouse buttons, so it leaves the side buttons (`WM_XBUTTONDOWN` and `WM_XBUTTONUP`) to
Windows. When `mouse_side_buttons` is on, the replacement takes those, and passes all other
messages to the original. When it is off, all messages go to the original.

For a side button, the replacement hands the original the messages that a key press makes:

| Button | Messages |
|---|---|
| Goes down | `WM_KEYDOWN`, then `WM_CHAR` |
| Goes up | `WM_KEYUP` |

The key is `,` for Back (the first side button) and `.` for Forward (the second):

| Key | Virtual key code | Scan code | Character |
|---|---|---|---|
| `,` | `0xBC` | `0x33` | `,` |
| `.` | `0xBE` | `0x34` | `.` |

The original then does what it does for the key: `WM_KEYDOWN` notes that the key is down and
checks the menu's shortcuts, `WM_CHAR` puts the scan code and the character in the game's queue of
keys, and `WM_KEYUP` notes that the key is up again. Screens recognise a key by either one:

- `HandleBattleHotkeys` chooses the previous or next unit for scan code `0x33` or `0x34`.
- Buttons with a key, like those in the Bio Room, match its scan code or its character
  (`IsControlHotkeyPressed`).
- Herc Upgrade, with this mod, uses the scan code.

The mod gives both, so it doesn't depend on the keyboard layout. A real key press would also come
from Windows, which makes the character from the layout.

For a side button, the replacement returns 1. That tells Windows the button was handled, so it
doesn't also send the command for Back or Forward.

### Herc Upgrade

The game runs `HandleHercUpgradeInput` once a frame while Herc Upgrade is open. The replacement
switches the Herc when all of these are true, and otherwise leaves the frame to the original:

- The key of this frame (scan code at `0x004BB780`) is `,` or `.`, and isn't a repeat.
- `herc_upgrade_keys` is on.
- The screen shows the Herc: its mode (`+0x1A2`) is 1 or 2. Not the shop (5), the repair or sell
  question (3, 4) or a message (6).
- The fleet has at least two Hercs (`0x004AE07B`).

The game has no way to switch the Herc on this screen, so the replacement does what Done and Herc
Manage would do together:

1. `CommitHercUpgradeChanges` (`0x0041B539`): keeps the changes, as Done does.
2. `CloseHercUpgradeScreen` (`0x00419875`).
3. Selects the other Herc in Herc Manage (`0x004B5B50 + 0x50`, from 0), wrapping around.
4. `OpenHercUpgradeScreen` (`0x004194C4`) with the Herc's chassis, from `GetHercByIndex` and
   `GetHercChassisId`. Herc Manage would take the chassis from its list, which only has the rows
   on screen.

Herc Manage resets its selection when you go back to it, so the new selection doesn't show there.

#### Repeats

Windows repeats a held key, which would race through the fleet. The mod remembers the last key it
switched with, while it is held down:

- When that key is no longer down on the keyboard, the mod forgets it. It checks with
  `GetAsyncKeyState(MapVirtualKeyA(scan code, MAPVK_VSC_TO_VK))`.
- A `,` or `.` that the mod still remembers is a repeat, and does nothing.

The side buttons don't repeat. They don't hold the key down either, so the mod forgets the key in
the next frame, and every click switches.

### The `<` and `>` buttons

They are the battle panel's buttons for the previous and next unit: the game's own pixel buttons
(`InitPixelHitButton`, `0x00453800`), with images `0x7F` and `0x82` of `simgui.bmx`.

They go to the right of the game's column of buttons, level with Done and Cancel. Their size comes
from their images (25 x 36). The column, from `hbupgrad.box`:

| Button | x | y | Width | Height |
|---|---|---|---|---|
| Repair | 264 | 385 | 65 | 20 |
| Sell | 264 | 407 | 65 | 20 |
| Done | 264 | 429 | 65 | 20 |
| Cancel | 264 | 451 | 65 | 20 |

| Button | x | y | Width | Height |
|---|---|---|---|---|
| `<` | 332 | 432 | 25 | 36 |
| `>` | 359 | 432 | 25 | 36 |

- **x**: 3 pixels after the column, which ends at 329, and 2 pixels between the buttons.
- **y**: centred on Done and Cancel, which cover y 429 to 471: 429 + (42 - 36) / 2.

The numbers are at the top of `src/buttons.rs`.

#### Adding them to the screen

The screen has a table of 98 (`0x62`) controls (`0x0048ED3C`), which the game draws, hit-tests and
passes the mouse to. The screen keeps where the table is at `+0x14`, and how many controls it has
at `+0x1C`.

When the screen opens, `LoadShellScreenLayout` reads the position of each control from
`hbupgrad.box`, which only has the game's own 98. So the replacement of `OpenHercUpgradeScreen`:

1. Points the screen back at the game's own table, with 98 controls.
2. Runs the original.
3. Copies the game's table into a table of 100, adds the two buttons at the end (98 and 99), and
   points the screen at that.

If `herc_upgrade_buttons` is off, or `simgui.bmx` can't be loaded, it leaves out step 3.

#### Their images

The Herc Bay doesn't load `simgui.bmx`, so the mod loads it once with `LoadResourceFile`
(`0x0047C920`), and keeps it. The game's controls draw from the images at `0x004BB748`, which are
the shell's here. The buttons use the game's pixel button methods, except two that the mod wraps:

| Method | What the mod changes while it runs |
|---|---|
| Draw (`0x004538F0`) | The images are those of `simgui.bmx`, and the button has no label |
| Hit test (`0x00453840`) | The images are those of `simgui.bmx` |

The game would take a control's label from the screen's texts, by its place in the table. Those
after the game's 98 belong to other screens. So while it draws a button, the mod sets the number of
the first label (`0x004BB75C`) so that the button's comes out as text 0, which is no text.

#### When they show

Once a frame, the buttons show when the screen shows the Herc (mode 1 or 2) and the fleet has at
least two Hercs. Otherwise they hide, like the game's own controls (flags `+0x14`, bits 21 to 23),
and the screen's background is put back where they were (`CopyBufferRect` from layer 1).

By then, the game may already have drawn its own controls in that place, like Yes and No when
selling a Herc, which reach x 355. So when the buttons hide, the mod has the game draw all its
controls again (`InvalidateShellScreenControls`), on top of the background that was put back.

A control is only drawn again when something about it changes. But on the main view,
`AnimateHercUpgradeScreen` draws the Herc's picture every frame, over this part of the screen too.
The game then has Repair, Sell, Done and Cancel drawn again, by clearing their drawn bit (flags
`+0x17`, bit 0). The mod does the same for its buttons every frame, or the picture would hide
them.

#### Clicks

A pixel button gives its place in the table + 1 when the mouse button is let go on it: 99 for `<`
and 100 for `>`. When the original gives one of those, the replacement switches the Herc, as the
keys do.

#### Help

The game would also look up the help for a control by its place in the table. After the original,
while the mouse is on one of the buttons, the replacement:

- Shows "Previous HERC (,)" or "Next HERC (.)" on the line of help at the bottom, with
  `SetStatusTextString`. It sets the screen's help (`0x004B6D24`) to -1, so the game doesn't write
  over it.
- After a click with the right mouse button (`0x004B6D28`), clears it and shows the button's help
  with `ShowMessageViaUiDll`.

| File | What is in it |
|---|---|
| `src/lib.rs` | The hooks |
| `src/side_buttons.rs` | The side buttons |
| `src/herc_upgrade.rs` | Switching the Herc in Herc Upgrade |
| `src/buttons.rs` | The `<` and `>` buttons |
| `src/settings.rs` | The settings |
| `src/game.rs` | The game's data and functions that it uses |
