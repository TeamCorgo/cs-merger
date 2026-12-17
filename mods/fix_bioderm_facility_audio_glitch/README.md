# Fix Bioderm Facility Audio Glitch

In the Bio Room (Bioderm Facility), holding the mouse button or a key on a station opens it once.
Without the mod, the click sound repeats very fast, and the station can open and close again and
again.

The Bio Room has four stations: Medvat, VR Training, Link and Biovat. You open each one by clicking
it in the room, or with a key (M, V, L, B).

- **Mouse:** the game checks whether the left button is *held*, not whether it was just pressed.
  Holding it on a station opens the station and plays the click sound on every frame. If you still
  hold it when the door has closed, the station opens again.
- **Keys:** Windows repeats a held key, and the game opens or closes the station for each repeat.

## Settings

In `settings.toml`, next to the game:

```toml
[fix_bioderm_facility_audio_glitch]
enabled = true
```

## How it works

The mod hooks two functions:

| Original | Replacement |
|---|---|
| `GetBioRoomHotspotAtCursor` at `0x0040CBBD` | `station_clicked` |
| `PollInputState` at `0x00427A40` | `read_input_without_repeats` |

**Mouse.** `GetBioRoomHotspotAtCursor` gives the station under the mouse. Its only caller opens or
closes that station whenever the left button is held. The replacement gives the station only on the
frame the button goes down, and "none" (-1) on all other frames.

**Keys.** `PollInputState` reads the keyboard and the mouse once per frame. After the original has
run, the replacement checks the key that was pressed. If it is M, V, L or B, the game is in the Bio
Room or one of its stations, and that key was already down on the previous frame, it is a repeat.
The mod then clears it, as if no key was pressed.

The check is done here, and not in the station's own input handler, because a station opens from
the room's screen and closes from its own. The station's handler never sees the first press, so it
couldn't tell that the next key event is a repeat, and would close the station again at once.
