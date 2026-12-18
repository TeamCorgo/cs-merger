# cs-merger

A technical preview of merging Revival with V1.3, for MissionForce: CyberStorm.

A patched copy of `CSTORM.EXE` loads our DLL at startup, and that loads the mods. The mods change
the game while it runs.

| Folder | What it does |
|---|---|
| [`patcher`](patcher/README.md) | Makes a copy of the game's exe that imports `injector.dll` |
| [`injector`](injector/README.md) | Loads the mods that are switched on, and gives them an API to hook into the game |
| `mods/*` | The mods. Each one becomes its own DLL |

Each program is written in Rust and compiled inside Docker, so you don't need to install Rust.

## Mods

| Mod | What it does |
|---|---|
| [`direct_exit`](mods/direct_exit/README.md) | Exit Game closes the game at once, without the ad for CyberStorm 2 |
| [`replace_about`](mods/replace_about/README.md) | Shows our own text in the About window |
| [`modern_file_dialog`](mods/modern_file_dialog/README.md) | Loading and saving use the modern Windows file window |
| [`fit_zoom`](mods/fit_zoom/README.md) | Enlarges the game to fill its window, and shows more of the map in battles |
| [`fix_mission_seeds`](mods/fix_mission_seeds/README.md) | Every new mission is different, instead of some being copies of each other |
| [`fix_reaction_baiting`](mods/fix_reaction_baiting/README.md) | Enemies no longer waste shots on attacks with a weapon that can't fire |
| [`change_persistent_wrecks`](mods/change_persistent_wrecks/README.md) | Wrecks stay on the map for the whole battle |
| [`speed_skip_load_confirmations`](mods/speed_skip_load_confirmations/README.md) | No more box that says a saved game was loaded |
| [`change_halt_movement_on_reaction_fire`](mods/change_halt_movement_on_reaction_fire/README.md) | Your walking unit stops when an enemy shoots at it, hit or miss |
| [`speed_general_menu`](mods/speed_general_menu/README.md) | Load Career on the General Menu, and Start Career first on the Single Player page |
| [`fix_bioderm_facility_audio_glitch`](mods/fix_bioderm_facility_audio_glitch/README.md) | In the Bio Room, holding the mouse button or a key opens a station once |
| [`speed_skip_cutscenes`](mods/speed_skip_cutscenes/README.md) | Promotion videos don't play by themselves, except the last one |
| [`speed_skip_herc_bay_animations`](mods/speed_skip_herc_bay_animations/README.md) | The Manage and Purchase intros, and the Bio Room doors, finish at once |
| [`change_add_minimap_movement_cost`](mods/change_add_minimap_movement_cost/README.md) | Mini-Map > Show Movement Cost colours each hex by what it costs to move onto |
| [`change_expand_previous_next_support`](mods/change_expand_previous_next_support/README.md) | `,` and `.` choose the previous and next Herc in Herc Upgrade too, which also gets `<` and `>` buttons, and the mouse's Back and Forward buttons act like the keys |
| [`change_herc_base_gui`](mods/change_herc_base_gui/README.md) | Auto Link Bioderms, Quick Repair and Save Career on the Herc Base menu |

Each one demonstrates a different part of the merge:

- **`direct_exit`** switches an *address* in the game. It is easy to see whether it works, so it is
  a quick check that everything is installed correctly.
- **`replace_about`** changes *data* in the game, and is just as easy to check.
- **`modern_file_dialog`** is a complex one. It replaces the Windows functions that `CWARSDLL.DLL`
  calls, and covers saving and loading for both `.cbs` and `.hrc` files.
- **`fit_zoom`** shows that a feature from Revival, `csfit`, can be moved to the new format, which
  uses MinHook, without much trouble. It also has a setting that players can choose: a *sharp* or
  *smooth* look.
- **`fix_mission_seeds`** replaces a whole *function* of the game with a Rust version, to fix a bug
  in the original game.
- **`fix_reaction_baiting`** does the same for the *rules* of a battle. Its replacement calls many of
  the game's own functions, and changes only one step.
- **`change_persistent_wrecks`** changes a few bytes of *code* in the middle of a long function, and
  hooks a second function. One mod can do both.
- **`speed_skip_load_confirmations`** is the simplest kind of *hook*: it skips one case, and leaves
  the rest to the original function.
- **`change_halt_movement_on_reaction_fire`** runs the original function first, and then *adds* a
  step of its own.
- **`speed_general_menu`** rearranges the game's own *menu buttons*, without adding any, with a
  setting for each change.
- **`fix_bioderm_facility_audio_glitch`** fixes a bug in how the game reads the *mouse and keyboard*.
- **`speed_skip_cutscenes`** replaces one small *function* that about ten screens ask, so one change
  covers all of them.
- **`speed_skip_herc_bay_animations`** flips three *jumps* to use the game's own low-detail path, and
  fast-forwards *animations* that can't be skipped.
- **`change_add_minimap_movement_cost`** adds a *menu item* to the game's Windows menu, and a new
  minimap view that the game's own drawing code doesn't know about.
- **`change_expand_previous_next_support`** hooks the game's *window procedure*, and turns messages it
  doesn't know into ones it does. It also *reopens a screen* for another Herc, and *adds controls*
  to a screen's own table, with settings for each part.
- **`change_herc_base_gui`** adds *items to a menu* that the game builds from its layout file. Some
  call the game's own functions, others send one of its menu commands.

Players switch mods on and off, and change their settings, in `settings.toml` next to the game.
Changes apply the next time the game starts.

## Building

You need Docker, a shell like WSL, and your own original `CSTORM.EXE`. The game's files are not in
this repository.

1. Set the two paths at the top of `build.sh`: `INPUT` is the original exe, and `OUTPUT` is the
   folder for the result.
2. Run it:

   ```
   bash build.sh
   ```

The script does everything:

1. Compiles the injector and each mod, and writes `settings.toml` with the defaults.
2. Reads the original exe, and saves a patched copy that loads the injector. The original is never
   changed.
3. Places all of it in the output folder:

   ```
   CSTORM.EXE
   injector.dll
   settings.toml
   mods/<name>.dll
   ```

To play, these files have to be in the game's folder. Each build resets `settings.toml` in the
output folder to the defaults.
