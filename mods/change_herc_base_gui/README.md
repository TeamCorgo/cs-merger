# Herc Base GUI

Adds items to the single-player Herc Base menu. Each one has a setting.

## Auto Link Bioderms

Adds **Auto Link Bioderms** to the menu, on the right, level with Herc Command Center. One click
unlinks every Bioderm, then links the best Bioderms to the best Hercs. That is the same as pressing
Unlink All and then Autolink on the Bioderm Link screen, without going there.

With `herc_base_auto_link_confirm` on, a box first shows which Bioderm each Herc would get, and
asks Yes or No:

```
Link the Bioderms like this?

Herc name: Bioderm name
Herc name: no Bioderm
```

- **Yes**: the Bioderms stay linked like that, and you hear the sounds of Autolink on the Bioderm
  Link screen.
- **No**: every Bioderm goes back to the Herc it was in before.

The status box on the Herc Base is drawn again either way. The box lists every Herc, with a scroll
bar when they don't all fit. With no Herc or no Bioderm, a message says there is nothing to link,
and nothing changes.

With `herc_base_auto_link_confirm` off, a click links the Bioderms at once, with the sounds, and
shows no box. With nothing to link, nothing changes.

The line of help at the bottom of the screen says "Unlink all, then AutoLink every Herc". Clicking
the item with the right mouse button shows its help.

## Quick Repair

Adds **Quick Repair** to the menu, on the right, level with Launch Mission. Clicking it runs the
game's own Special > Quickly repair everything:

1. Works out what repairing every Herc costs, and healing, detoxing and stabilising every Bioderm.
2. Without enough credits, says so, with what it needs and what you have, and stops.
3. Otherwise shows the cost of the Hercs, the cost of the Bioderms, the total and your credits, and
   asks Yes or No.
4. On Yes, repairs the whole fleet and treats every Bioderm, then draws the status box again.

The mod adds no repair logic. It only gives that menu command a button. Like every Special command,
it also plays the game's voice for one.

The line of help says "Quickly repair everything". Clicking the item with the right mouse button
shows its help.

## Save Career

Adds **Save Career** to the menu, in the menu's column, right above Herc Bay. Clicking it saves the
career, with the window to choose where. It does nothing when Save is greyed out in the game's menu.

The line of help says "Save your career". Clicking the item with the right mouse button
shows its help.

## All items

They have no key. They are only there in a career, not in network or hotseat games, and they hide
when the game hides its menu, like when a message is open.

## Settings

In `settings.toml`, next to the game:

```toml
[change_herc_base_gui]
enabled = true

# Adds Auto Link Bioderms to the Herc Base menu. One click unlinks every
# Bioderm, then links the best Bioderms to the best Hercs.
herc_base_auto_link = true

# Auto Link Bioderms first shows which Bioderm goes in which Herc, and asks
# yes or no. Off: it links them at once.
herc_base_auto_link_confirm = true

# Adds Quick Repair to the Herc Base menu. It does the same as Special > Quickly
# repair everything: it says what repairing every Herc and treating every
# Bioderm costs, and does it if you say yes.
herc_base_quick_repair = true

# Adds Save Career to the Herc Base menu, above Herc Bay. It saves your
# career.
herc_base_save_career = true
```

## How it works

The mod hooks two functions:

| Original | Replacement |
|---|---|
| `HandleMainMenuInput` at `0x00408360` | `handle_input_with_items` |
| `CloseMainMenuScreen` at `0x0040791F` | `close_and_remove_items` |

The Herc Base screen (`0x004AEBE0`) calls `HandleMainMenuInput` once a frame. It returns the result
of the item that was clicked, or 0.

### Adding the items to the screen

The screen has a table of 24 (`0x18`) controls (`0x0048E5A4`), which the game draws, hit-tests and
passes the mouse to. The screen keeps where the table is at `+0x14`, and how many controls it has
at `+0x1C`. When it opens, the game reads the place of each of its 24 controls from
`MAINMENU.BOX`.

- **Adding**: the first frame the screen is open with its own table of 24, in a career (`0x004C9772`
  is 1) and with at least one of the settings on, the mod copies the table into one of 27, puts its
  items at the end, points the screen at it, and has every control drawn again
  (`InvalidateShellScreenControls`). Each item has its place, also if its setting is off. It is
  then hidden.
- **Taking away**: after `CloseMainMenuScreen`, the mod points the screen back at the game's own
  table, with 24 controls. Every way of closing the screen goes through that function, also the
  one into a battle.
- If the game's own table ever has the count 27, from a close the mod missed, the mod sets it back
  to 24 first.

A control gives its place in the table + 1 when it is clicked. The game has no use for these:

| Item | Place | Result |
|---|---|---|
| Auto Link Bioderms | 24 (`0x18`) | 25 (`0x19`) |
| Quick Repair | 25 (`0x19`) | 26 (`0x1A`) |
| Save Career | 26 (`0x1A`) | 27 (`0x1B`) |

### The items

Each item is a copy of Bioderm Facility (control 1, `0x2C` bytes). That brings the way it is drawn,
its font and its colours. Then the mod changes:

| What | Where | Value |
|---|---|---|
| Text | `+0x20` | "Auto Link Bioderms", "Quick Repair" or "Save Career" |
| Key | `+0x18` | 0, none |
| State | `+0x16` (`u16`) | `AND 0xFEF9`, as the game resets a menu item |
| State of the last draw | `+0x24` | 0 |
| Width | `+0x08` | On the right: the width of the text + 9, or 166 or 114 if its font isn't loaded. Save Career: as wide as Herc Bay |
| x | `+0x00` | On the right: 640 - 6 - width, 6 pixels from the edge. Save Career: Herc Bay's x |
| y | `+0x04` | Herc Bay's y + row x (Bioderm Facility's y - Herc Bay's y) |

- **Width**: menu text starts at the left of the item and is cut off at its right, so an item on
  the right must be exactly as wide as its text to line up there. The width comes from
  `GetTextWidth` (`0x0047CC10`), with the font at `0x0048F368` + the item's font number (`+0x2A`)
  x 4.
- **y**: in `MAINMENU.BOX`, Herc Bay (control 2) is row 0 at y 37, Bioderm Facility row 1 at 57,
  Herc Command Center row 2 at 77 and Launch Mission row 3 at 97. Auto Link Bioderms is in
  row 2 and Quick Repair in row 3, both on the right. Save Career is in row -1, in the menu's
  column above Herc Bay.

### Every frame

Before the game handles the mouse, each item copies whether Bioderm Facility is hidden (flags
`+0x14`, bits 21 to 23 are 5). That is how it hides with the menu. Otherwise the item is shown, with
those bits 0. It doesn't copy the highlight (2), which follows the building under the mouse: the
game only lets the mouse use a control whose bits are 0. An item whose setting is off stays hidden.

After the game, while the mouse is on an item (`GetShellScreenClickedControl` gives its place):

- The line of help shows the item's text (`SetStatusTextString`). The mod sets the screen's help
  (`0x004AE948`) to -1, so the game doesn't write over it.
- After a click with the right mouse button (`0x004AE94C`), the mod clears it and shows the item's
  help with `ShowMessageViaUiDll`.

### A click on Auto Link Bioderms

1. Saves the links of the career's company (`0x004C934C`): 2 bytes per Herc at `+0x6F3F`, the
   Bioderm's number and whether it is linked, `0x84` bytes in all.
2. `UnassignAllPilots` (`0x0043CD6C`), then `AutoAssignPilotsToHercs` (`0x0043C844`). If that links
   none, the mod puts the saved links back, says there is nothing to link (only with
   `herc_base_auto_link_confirm` on) and stops.
3. With `herc_base_auto_link_confirm` on, asks in the scrolling box of `CWARSDLL.DLL`, listing
   each Herc (`GetHercByIndex`, name at `+0`, up to 17 letters) with its Bioderm
   (`GetBiodermByIndex`, name at `+0`, up to 16 letters).
4. **Yes**, or without asking: the sounds of Autolink on the Bioderm Link screen
   (`AutoCrewHercsFromStandby`): sound 399 at once (`StartSoundEffect`, `0x0046C461`), then a
   pause of 500 ms and voice 100 (`PlayVoiceMessage`, `0x0046CBC6`). **No**: puts the saved links
   back.
5. Draws the status box again, as the game's own Special > AutoLink does after linking:
   `RefreshMainMenuStatusText` (`0x004079B5`), `InvalidateShellScreenControls`, the clip set to the
   whole screen, and `OutlineSurfaceBox` at 604, 129 (25 x 11) in colour `0xC4`. The mod doesn't
   send that command itself, because the game plays voice `0x1A4` for every Special command.

### A click on Quick Repair

The mod sends the game's window the command `0x7CF8`, Special > Quickly repair everything, as if it
was chosen from the menu (`PostMessageA` with `WM_COMMAND`). `DispatchShellCommand` does the rest,
also drawing the status box again. Like every Special command, it plays voice `0x1A4`.

### A click on Save Career

The mod does what Ctrl+S does (`HandleAcceleratorKey`): if Save (`0x7531`) is enabled in the game's
menu (`0x00512544`), it sends the game's window that command (`PostMessageA` with `WM_COMMAND`).
The game then saves with `SaveGameToFile`, as from its menu.

| File | What is in it |
|---|---|
| `src/lib.rs` | The hooks |
| `src/menu.rs` | The table of controls, and what the items have in common |
| `src/auto_link.rs` | The Auto Link Bioderms item |
| `src/quick_repair.rs` | The Quick Repair item |
| `src/save_career.rs` | The Save Career item |
| `src/settings.rs` | The settings |
| `src/game.rs` | The game's data and functions that it uses |
