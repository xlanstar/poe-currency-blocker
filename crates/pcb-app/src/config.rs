//! Files in the per-user config directory, see `docs/app.md`.

use std::path::PathBuf;
use std::{fs, io};

fn dir() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("poe-currency-blocker"))
}

/// Reads `name`, treating a missing file or config directory as empty.
pub fn read(name: &str) -> String {
    let Some(path) = dir().map(|dir| dir.join(name)) else {
        return String::new();
    };
    match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => {
            eprintln!("failed to read {}: {err}", path.display());
            String::new()
        }
    }
}

/// Writes `name`; does nothing without a config directory.
pub fn write(name: &str, contents: &str) -> io::Result<()> {
    let Some(dir) = dir() else {
        return Ok(());
    };
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(name), contents)
}
