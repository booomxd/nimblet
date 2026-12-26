//! The app's own folder, `%APPDATA%\nimblet`, and the JSON files in it.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::{fs, io};

pub fn home() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("nimblet"))
}

/// Keeps what was saved before the app was renamed.
pub fn move_in() {
    if let Some(home) = home().filter(|h| !h.exists()) {
        // There is usually nothing to move.
        let _ = fs::rename(home.with_file_name("claude-native"), home);
    }
}

/// `None` if there is no such file.
pub fn load(file: &Path) -> io::Result<Option<Value>> {
    match fs::read(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        bytes => Ok(Some(serde_json::from_slice(&bytes?)?)),
    }
}

pub fn save(file: &Path, all: &Value) -> io::Result<()> {
    fs::create_dir_all(file.parent().unwrap_or(Path::new(".")))?;
    // Written next to it first, so that a crash cannot leave half a file.
    let new = file.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&new, format!("{all:#}"))?;
    fs::rename(&new, file)
}
