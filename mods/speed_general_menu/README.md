# General Menu

Shortcuts on the Top Menu: the General Menu, which is its first page, and the Single Player page.
Each one has a setting.

## Load Career

Puts Load Career on the General Menu, right after Single Player, so loading a career takes one click
less.

| | General Menu | Single Player page |
|---|---|---|
| Without the mod | Single Player, Multi Player, View Intro, View Credits, Exit Game | Load Career, Start Career, Quick Encounter, Return to General Menu |
| With the mod | Single Player, **Load Career**, Multi Player, View Intro, View Credits, Exit Game | The same |

It is the game's own Load Career button, shown on both pages. It keeps its hotkey L, its status bar text and its
help, and it opens the same window to choose a saved career.

## Start Career first

On the Single Player page, Start Career and Load Career swap places, so Start Career comes first.

| | Single Player page |
|---|---|
| Without the mod | Load Career, Start Career, Quick Encounter, Return to General Menu |
| With the mod | **Start Career**, **Load Career**, Quick Encounter, Return to General Menu |

The buttons only move. Their hotkeys, status bar text, help and results stay the same.

## Settings

In `settings.toml`, next to the game:

```toml
[speed_general_menu]
enabled = true

# Load Career is on the General Menu, right after Single Player, so loading a
# career takes one click less.
load_career = true

# On the Single Player page, Start Career comes first, above Load Career.
start_career_first = true
```

## How it works

The mod hooks one function:

| Original | Replacement |
|---|---|
| `ConfigureTopMenuSubmenu` at `0x004088C4` | `show_page_with_shortcuts` |

The game calls this function when the Top Menu opens and each time it changes pages. It shows the
buttons of the current page. The replacement runs the original, and then:

- **On the General Menu**, if `load_career` is on, shows the Load Career button too, and moves the
  buttons so that it comes second. The General Menu starts one button higher, where `TOPMENU.BOX`
  has room for it.
- **On the Single Player page**, puts Load Career and Start Career where they belong. That is
  their places in `TOPMENU.BOX`, or the other's place if `start_career_first` is on. Load Career
  always has to be put back, because the General Menu moves it. Quick Encounter and Return to
  General Menu are as the original shows them.

The Single Player page shows buttons 5 to 8 of the game's list:

| Button | Number | y in `TOPMENU.BOX` |
|---|---|---|
| Load Career | 5 | 42 |
| Start Career | 6 | 62 |
| Quick Encounter | 7 | 82 |
| Return to General Menu | 8 | 102 |

Clicking the button already gives the result for Load Career, because a button's result is its
place in the game's list of buttons, and that doesn't change. Each time the menu opens, the game
reads the positions from `TOPMENU.BOX` again, so the mod has nothing to undo when it closes.
