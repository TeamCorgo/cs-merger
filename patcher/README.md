# CSTORM patcher

Makes a patched copy of `CSTORM.EXE` that loads `injector.dll` at startup. Written in Rust,
runs in Docker.

Run it with `build.sh` in the folder above:

```
bash build.sh
```

It reads `CSTORM.EXE` next to `build.sh` and saves to `output`. For other places, change `INPUT`
and `OUTPUT` at the top of `build.sh`, or set them for one time only:

```
INPUT=/mnt/c/Games/CStorm/CSTORM.EXE OUTPUT=/mnt/c/Games/Modded bash build.sh
```

The original is mounted read-only and never changed. A patched exe from before is
replaced, but the patcher refuses to write over an original `CSTORM.EXE`.

## What it changes

- Adds an import of `InjectorVersion` from `injector.dll`.
- Raises the stack reserve from 48 KB to 1 MB, so Rust hooks have room.
- Clears the PE checksum, which Windows ignores for normal programs.

It only accepts the exe with this SHA-256, and leaves any other file alone:
`b9d950fe3682885943ae1e7fe1b68a1b1e7b9b0c6d44fa426459eb879965b181`

## What injector.dll must provide

A patched game won't start unless `injector.dll` is beside it, is 32-bit
(`i686-pc-windows-msvc`), and exports this exact name:

```rust
#[no_mangle]
pub extern "C" fn InjectorVersion() -> u32 {
    1
}
```

Both names are constants at the top of `src/patch.rs`.
