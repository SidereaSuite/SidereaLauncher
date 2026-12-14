//! The launcher's own state file (`state.json` in its data folder): the settings, the time of the last check and, on Linux, which
//! versions of which AppImages it installed (macOS and Windows ask the system instead).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const FILE: &str = "state.json";

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinuxInstall {
    pub version: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default)]
    pub installed: BTreeMap<String, LinuxInstall>,
    /// Seconds since the Unix epoch.
    #[serde(default)]
    pub last_checked: Option<u64>,
    /// Look for updates when the launcher starts.
    #[serde(default = "yes")]
    pub auto_check: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            installed: BTreeMap::new(),
            last_checked: None,
            auto_check: true,
        }
    }
}

impl State {
    /// Reads the file; a missing or damaged one is an empty state (the launcher then finds the apps again, or shows none as installed).
    pub fn load(dir: &Path) -> Self {
        fs::read_to_string(dir.join(FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes through a temporary file, so a crash never leaves half a file.
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let tmp = dir.join(format!("{FILE}.tmp"));
        fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(io::Error::other)?,
        )?;
        fs::rename(tmp, dir.join(FILE))
    }
}

#[cfg(test)]
mod tests {
    use super::{LinuxInstall, State};

    #[test]
    fn a_saved_state_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = State {
            last_checked: Some(1_700_000_000),
            auto_check: false,
            ..State::default()
        };
        state.installed.insert(
            "show".into(),
            LinuxInstall {
                version: "1.1.0".into(),
                path: "/x/Siderea-Show.AppImage".into(),
            },
        );
        state.save(dir.path()).unwrap();
        assert_eq!(State::load(dir.path()), state);
    }

    #[test]
    fn a_missing_or_damaged_file_is_the_default_state() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(State::load(dir.path()), State::default());
        std::fs::write(dir.path().join("state.json"), "{ not json").unwrap();
        assert_eq!(State::load(dir.path()), State::default());
    }

    #[test]
    fn the_check_at_start_is_on_unless_the_file_says_otherwise() {
        assert!(State::default().auto_check);
        let state: State = serde_json::from_str("{}").unwrap();
        assert!(state.auto_check);
    }
}
