mod patch;

use patch::{State, DLL_EXPORT, DLL_NAME};
use std::path::Path;
use std::{fs, process::ExitCode};

const EXE_NAME: &str = "CSTORM.EXE";
/// Where `build.sh` puts the original exe, and the folder for the result.
const INPUT: &str = "/input/CSTORM.EXE";
const OUTPUT_DIR: &str = "/output";

type Result<T> = std::result::Result<T, String>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let exe = read(Path::new(INPUT))?;
    let patched = patch::patch(&exe).ok_or_else(|| match patch::identify(&exe) {
        State::Patched => format!("{EXE_NAME} is already patched, the original is needed"),
        _ => unknown(&exe),
    })?;

    // There is no backup, so never write over an original exe.
    let output = Path::new(OUTPUT_DIR).join(EXE_NAME);
    if output.exists() && patch::identify(&read(&output)?) == State::Original {
        return Err(format!(
            "the output folder has an original {EXE_NAME}, which would be lost. \
             Move it away, or choose another folder"
        ));
    }
    write(&output, &patched)?;
    println!("Saved the patched {EXE_NAME}.");

    // The DLL is built separately, so its absence is a reminder and not an error.
    if !Path::new(OUTPUT_DIR).join(DLL_NAME).exists() {
        println!("Note: it won't start until {DLL_NAME} is in the same folder.");
        println!("{DLL_NAME} must export a function named {DLL_EXPORT}.");
    }
    Ok(())
}

fn unknown(exe: &[u8]) -> String {
    format!(
        "this {EXE_NAME} is not a version the patcher knows (SHA-256 {})",
        patch::sha256(exe)
    )
}

/// Writes to a temporary file first, so a failure can't leave a half-written exe.
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = path.with_extension("tmp");
    let written = fs::write(&temp, bytes).and_then(|()| fs::rename(&temp, path));
    written.map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("can't write {}: {e}", path.display())
    })
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("can't read {}: {e}", path.display()))
}
