//! What the user can change about the app. Kept in `%APPDATA%\nimblet\settings.json`.

use crate::store;
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The CLI's name for the mode that never asks.
pub const BYPASS: &str = "bypassPermissions";

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub glass: bool,
    /// Text size in percent.
    pub scale: u32,
    pub wide: bool,
    /// Enter sends and Shift+Enter adds a line. Otherwise Enter adds one and Ctrl+Enter sends.
    pub enter_sends: bool,
    /// The permission mode chats start in. Never [`BYPASS`].
    pub mode: String,
    /// Minutes until Claude Code is stopped in a chat nobody uses. 0 means never.
    pub rest: u64,
    pub flash: bool,
    pub updates: bool,
    /// Whether [`BYPASS`] can be chosen.
    pub bypass: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            glass: true,
            scale: 100,
            wide: false,
            enter_sends: true,
            mode: "default".to_owned(),
            rest: 10,
            flash: true,
            updates: true,
            bypass: false,
        }
    }
}

impl Settings {
    pub fn file() -> Option<PathBuf> {
        Some(store::home()?.join("settings.json"))
    }

    pub fn load(file: &Path) -> io::Result<Self> {
        Ok(store::load(file)?.map_or_else(Self::default, |v| Self::from(&v)))
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        let all = json!({
            "glass": self.glass,
            "scale": self.scale,
            "wide": self.wide,
            "enterSends": self.enter_sends,
            "mode": self.mode,
            "restMinutes": self.rest,
            "flash": self.flash,
            "updates": self.updates,
            "allowBypass": self.bypass,
        });
        store::save(file, &all)
    }

    pub fn rest(&self) -> Option<Duration> {
        (self.rest > 0).then(|| Duration::from_secs(self.rest * 60))
    }
}

/// Anything missing or odd gets its usual value.
impl From<&Value> for Settings {
    fn from(v: &Value) -> Self {
        let usual = Self::default();
        let on = |name: &str, usual| v[name].as_bool().unwrap_or(usual);
        let scale = v["scale"].as_u64().unwrap_or(100).clamp(50, 300);
        let mode = v["mode"].as_str().unwrap_or_default();
        let known = ["default", "acceptEdits", "plan", "auto"].contains(&mode);
        Self {
            glass: on("glass", usual.glass),
            scale: scale as u32,
            wide: on("wide", usual.wide),
            enter_sends: on("enterSends", usual.enter_sends),
            mode: if known { mode.to_owned() } else { usual.mode },
            rest: v["restMinutes"].as_u64().unwrap_or(usual.rest).min(24 * 60),
            flash: on("flash", usual.flash),
            updates: on("updates", usual.updates),
            bypass: on("allowBypass", usual.bypass),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_kept_and_odd_values_are_not_taken() {
        let folder = std::env::temp_dir().join(format!("nimblet-settings-{}", std::process::id()));
        let file = folder.join("settings.json");
        assert_eq!(Settings::load(&file).unwrap(), Settings::default());
        let mine = Settings {
            glass: false,
            scale: 125,
            wide: true,
            enter_sends: false,
            mode: "plan".to_owned(),
            rest: 0,
            flash: false,
            updates: false,
            bypass: true,
        };
        mine.save(&file).unwrap();
        assert_eq!(Settings::load(&file).unwrap(), mine);
        assert_eq!(mine.rest(), None);
        std::fs::write(&file, "{").unwrap();
        assert!(Settings::load(&file).is_err());
        std::fs::remove_dir_all(folder).unwrap();

        // Chats never start without asking, whatever the file says.
        let odd = json!({"mode": BYPASS, "scale": 9000, "glass": "yes"});
        let odd = Settings::from(&odd);
        assert_eq!(
            (odd.mode.as_str(), odd.scale, odd.glass),
            ("default", 300, true)
        );
        assert!(!odd.bypass);
    }
}
