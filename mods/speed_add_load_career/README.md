# Load Career on the General Menu

Puts Load Career on the General Menu, right after Single Player, so loading a career takes one click
less.

| | General Menu | Single Player page |
|---|---|---|
| Without the mod | Single Player, Multi Player, View Intro, View Credits, Exit Game | Load Career, Start Career, Quick Encounter, Return to General Menu |
| With the mod | Single Player, **Load Career**, Multi Player, View Intro, View Credits, Exit Game | The same |

It is the game's own Load Career button, shown on both pages. It keeps its hotkey L, its status bar text and its
help, and it opens the same window to choose a saved career.

## Settings

In `settings.toml`, next to the game:

```toml
[speed_add_load_career]
enabled = true
```

## How it works

The mod hooks one function:

| Original | Replacement |
|---|---|
| `ConfigureTopMenuSubmenu` at `0x004088C4` | `show_page_with_load_career` |

The game calls this function when the Top Menu opens and each time it changes pages. It shows the
buttons of the current page. The replacement runs the original, and then:

- **On the General Menu**, shows the Load Career button too, and moves the buttons so that it comes
  second. The General Menu starts one button higher, where `TOPMENU.BOX` has room for it.
- **On the Single Player page**, puts Load Career back in its original place. Everything else there
  is as the original shows it.

Clicking the button already gives the result for Load Career, because a button's result is its
place in the game's list of buttons, and that doesn't change. Each time the menu opens, the game
reads the positions from `TOPMENU.BOX` again, so the mod has nothing to undo when it closes.
