# CSTORM injector

`injector.dll` is loaded by the patched `CSTORM.EXE`, before the game's own code runs. It loads
the mods, reads the player's settings, and switches on the mods that the player wants.

`build.sh` in the folder above builds it in Docker, together with every mod in `mods/`. Keep
this layout when copying the files to the game folder:

```
CSTORM.EXE
injector.dll
settings.toml
mods/<name>.dll
```

## Settings

Each mod has a section in `settings.toml`, next to the game:

```toml
# What the mod does.
[my_mod]
enabled = true

# What the setting does.
# Choose from: "slow", "fast"
speed = "slow"
```

- Changes apply the next time the game starts.
- The injector adds missing mods and settings, and keeps what the player wrote.
- A value that doesn't work is reported in a popup, and the default is used.
- Without the file, the injector creates it with the defaults.

`build.sh` always writes the file with the defaults, also over an existing one. Leave it out
when updating a player's game, or they lose their choices.

## Adding a mod

1. Create `mods/my_mod/Cargo.toml`:

   ```toml
   [package]
   name = "my_mod"
   version.workspace = true
   edition.workspace = true
   publish.workspace = true

   [lib]
   crate-type = ["cdylib"]

   [dependencies]
   injector-api.workspace = true
   ```

2. Create `mods/my_mod/src/lib.rs`, with at least one of the lists below: `hooks!` or `patches!`.
3. Add the mod to `MODS` in `src/registry.rs`, with a line that tells players what it does.
4. Add it to `Cargo.lock`, or the build stops. From the folder above:

   ```
   docker run --rm -v "$PWD":/src -w /src rust:1.97-slim cargo update --workspace
   ```

### Hooks

`hooks!` replaces a whole function with a Rust function. The original is an address in the
game, or a function in a Windows DLL:

```rust
use injector_api::hooks;

// original function => replacement
hooks! {
    0x0040_1000: extern "C" fn add_points(player: i32, points: i32) -> i32
        => add_double_points;
    "Sleep" in "kernel32.dll": extern "system" fn sleep(milliseconds: u32)
        => sleep_less;
}

extern "C" fn add_double_points(player: i32, points: i32) -> i32 {
    unsafe { original::add_points(player, points * 2) }
}

extern "system" fn sleep_less(milliseconds: u32) {
    unsafe { original::sleep(milliseconds / 2) }
}
```

- `original::<name>` runs the original function. Leave it out to replace it completely.
- The address, arguments and `extern` must match the real function. Most game functions seem to
  be `extern "C"`. Functions that Windows calls are `extern "system"`.
- If two mods hook the same function, both run. The one lower in `MODS` runs first, and its
  `original` leads to the other one.

### Patches

`patches!` changes single 4-byte values in the game's memory:

```rust
use injector_api::patches;

// address: original => replacement
patches! {
    0x0040_2000: 100 => 200;
    0x0040_3000: 0x0048_0000 => c"A new text".as_ptr();
}
```

The second one makes the game use a text from the mod, by replacing the address of its own.
If the original value isn't there, nothing is changed and the player gets a popup.

### Settings of a mod

Every mod can be switched on and off. If players can choose more, list it in
`mods/my_mod/src/settings.rs`:

```rust
use injector_api::settings;

settings! {
    /// What the setting does.
    SPEED: Speed { Slow, Fast } = Slow;
    /// What this one does.
    SHOW_POINTS: bool = true;
}
```

Add `mod settings;` to `lib.rs`, and read what the player chose with `settings::SPEED.get()`.
The comments go into `settings.toml` as they are, and the names and values in lower case.

## Files

- `src/lib.rs`: takes over the game's startup.
- `src/registry.rs`: the list of mods.
- `src/mods.rs`: loads the mods, and switches on those that the player wants.
- `src/config.rs`: reads and writes `settings.toml`.
- `src/hook.rs`: does the hooking, using MinHook.
- `src/patch.rs`: changes single values.
- `api/`: the `hooks!`, `patches!` and `settings!` lists that mods and the injector share.
- `defaults/`: the tool that writes `settings.toml` for the build.
