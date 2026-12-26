//! Asks GitHub which version is the newest. Nothing is downloaded or installed.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

pub const PAGE: &str = "https://github.com/booomxd/nimblet/releases/latest";
const ASK: &str = "https://api.github.com/repos/booomxd/nimblet/releases/latest";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The newest version, with the curl that is part of Windows.
pub fn newest() -> Result<String, String> {
    let windows = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let curl = PathBuf::from(windows).join(r"System32\curl.exe");
    let output = Command::new(curl)
        .args(["-fsS", "--max-time", "15", "--user-agent", "nimblet", ASK])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    let release: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    let tag = release["tag_name"].as_str().unwrap_or_default();
    let version = tag.trim_start_matches('v');
    match parts(version) {
        Some(_) => Ok(version.to_owned()),
        None => Err("GitHub's answer had no version in it".to_owned()),
    }
}

/// Whether `version` is newer than this one.
pub fn is_newer(version: &str) -> bool {
    parts(version) > parts(VERSION)
}

fn parts(version: &str) -> Option<[u32; 3]> {
    let numbers: Option<Vec<u32>> = version.split('.').map(|n| n.parse().ok()).collect();
    numbers?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_number() {
        assert!(parts("0.10.0") > parts("0.9.3"));
        assert!(is_newer("999.0.0") && !is_newer(VERSION) && !is_newer("0.0.1"));
        for odd in ["", "1.2", "1.2.3-beta", "1.2.x", "../../x"] {
            assert!(!is_newer(odd), "{odd}");
        }
    }

    #[test]
    #[ignore = "asks GitHub"]
    fn github_names_the_newest_version() {
        assert!(parts(&newest().unwrap()).is_some());
    }
}
