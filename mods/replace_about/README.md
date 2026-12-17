# Replace About

Shows our own two lines of text in the game's About window.

Without the mod, the first line is a row of `#` and the second is
"Created: Dec 13 1996 13:51:31".

## Settings

In `settings.toml`, next to the game:

```toml
[replace_about]
enabled = true
```

## Changing the text

Both lines are in `src/lib.rs`, after the `=>`. Change the part between the quotes and build
again:

```rust
c"Your text".as_ptr()
```

Keep it short, because the window doesn't get bigger. Use plain English letters, digits and
punctuation: the game can't show every other character.

## How it works

The game finds each text through an address. The mod replaces that address with the one of its
own text, and the window itself stays the same:

| Line | Where the address is | Original text |
|---|---|---|
| First | `0x004781FB` | `0x004A4270` |
| Second | `0x004A425C` | `0x0048BEED` |

Other places in the game use the row of `#` too. They keep it, because the first address is only
used by the About window.
