//! The `latest.json` of an app's Tauri updater: what is available, and which file is the right one for this system.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::platform::{Os, Target};

#[derive(Debug, Clone, Deserialize)]
pub struct Feed {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    pub pub_date: Option<String>,
    #[serde(default)]
    pub platforms: BTreeMap<String, FeedAsset>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FeedAsset {
    pub url: String,
    /// The minisign signature file, base64 encoded (as the Tauri updater reads it).
    pub signature: String,
}

/// The release notes of a version in both languages of the window.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Notes {
    pub en: String,
    pub de: String,
}

impl Feed {
    pub fn parse(json: &str) -> Result<Self> {
        let feed: Self = serde_json::from_str(json).map_err(|e| Error::Feed(e.to_string()))?;
        if feed.version.trim().is_empty() {
            return Err(Error::Feed("no version".into()));
        }
        // A download over plain http could be swapped on the way; the signature would catch it, but there is no reason to try.
        if let Some((key, _)) = feed
            .platforms
            .iter()
            .find(|(_, asset)| !asset.url.starts_with("https://"))
        {
            return Err(Error::Feed(format!("the address for {key} is not https")));
        }
        Ok(feed)
    }

    /// The file for this system: the entry named for the kind of bundle the launcher installs, else the plain platform entry.
    pub fn asset_for(&self, target: &Target) -> Option<&FeedAsset> {
        asset_keys(target)
            .iter()
            .find_map(|key| self.platforms.get(key))
    }

    pub fn notes(&self) -> Notes {
        split_notes(&self.notes)
    }
}

/// The keys of `platforms` to try, best first.
fn asset_keys(target: &Target) -> Vec<String> {
    let arch = &target.arch;
    match target.os {
        // The `.app.tar.gz`; a universal build is listed under every architecture.
        Os::Macos => vec![
            format!("darwin-{arch}-app"),
            "darwin-universal-app".into(),
            format!("darwin-{arch}"),
            "darwin-universal".into(),
        ],
        Os::Windows => vec![format!("windows-{arch}-nsis"), format!("windows-{arch}")],
        Os::Linux => vec![format!("linux-{arch}-appimage"), format!("linux-{arch}")],
    }
}

/// Splits the notes of a release into the `### English` and `### Deutsch` sections. Notes without such headings are the same text
/// in both languages; a missing language takes the other one.
pub fn split_notes(notes: &str) -> Notes {
    let mut english = String::new();
    let mut german = String::new();
    let mut found_english = false;
    let mut found_german = false;
    // 0 = before any heading, 1 = English, 2 = German
    let mut section = 0;
    for line in notes.lines() {
        match heading_language(line) {
            Some(Language::English) => {
                section = 1;
                found_english = true;
            }
            Some(Language::German) => {
                section = 2;
                found_german = true;
            }
            None => match section {
                1 => push_line(&mut english, line),
                2 => push_line(&mut german, line),
                _ => {}
            },
        }
    }
    let whole = notes.trim().to_owned();
    let english = english.trim().to_owned();
    let german = german.trim().to_owned();
    match (found_english, found_german) {
        (true, true) => Notes {
            en: english,
            de: german,
        },
        (true, false) => Notes {
            en: english.clone(),
            de: english,
        },
        (false, true) => Notes {
            en: german.clone(),
            de: german,
        },
        (false, false) => Notes {
            en: whole.clone(),
            de: whole,
        },
    }
}

enum Language {
    English,
    German,
}

fn heading_language(line: &str) -> Option<Language> {
    let title = line.trim().strip_prefix("###")?.trim().to_lowercase();
    match title.as_str() {
        "english" => Some(Language::English),
        "deutsch" | "german" => Some(Language::German),
        _ => None,
    }
}

fn push_line(text: &mut String, line: &str) {
    text.push_str(line);
    text.push('\n');
}

#[cfg(test)]
mod tests {
    use super::{Feed, split_notes};
    use crate::platform::{Os, Target};

    /// The shape of the real `latest.json` of Siderea Show 1.0.0 (notes shortened).
    const REAL_SHAPE: &str = r####"{
      "version": "1.0.0",
      "notes": "### English\n\n- View FITS files.\n- Auto stretch.\n\n### Deutsch\n\n- FITS-Dateien ansehen.\n- Auto-Stretch.",
      "pub_date": "2026-11-30T22:44:48.908Z",
      "platforms": {
        "linux-x86_64": {"url": "https://api.github.com/repos/o/r/releases/assets/1", "signature": "sig-linux"},
        "linux-x86_64-appimage": {"url": "https://api.github.com/repos/o/r/releases/assets/1", "signature": "sig-linux"},
        "linux-x86_64-deb": {"url": "https://api.github.com/repos/o/r/releases/assets/2", "signature": "sig-deb"},
        "windows-x86_64": {"url": "https://api.github.com/repos/o/r/releases/assets/3", "signature": "sig-win"},
        "windows-x86_64-nsis": {"url": "https://api.github.com/repos/o/r/releases/assets/3", "signature": "sig-win"},
        "darwin-aarch64": {"url": "https://api.github.com/repos/o/r/releases/assets/4", "signature": "sig-mac"},
        "darwin-x86_64": {"url": "https://api.github.com/repos/o/r/releases/assets/4", "signature": "sig-mac"},
        "darwin-universal": {"url": "https://api.github.com/repos/o/r/releases/assets/4", "signature": "sig-mac"},
        "darwin-aarch64-app": {"url": "https://api.github.com/repos/o/r/releases/assets/4", "signature": "sig-mac"}
      }
    }"####;

    fn target(os: Os, arch: &str) -> Target {
        Target {
            os,
            arch: arch.to_owned(),
        }
    }

    #[test]
    fn the_real_shape_of_a_feed_parses() {
        let feed = Feed::parse(REAL_SHAPE).unwrap();
        assert_eq!(feed.version, "1.0.0");
        assert_eq!(feed.pub_date.as_deref(), Some("2026-11-30T22:44:48.908Z"));
        assert_eq!(feed.platforms.len(), 9);
    }

    #[test]
    fn each_system_gets_its_own_file() {
        let feed = Feed::parse(REAL_SHAPE).unwrap();
        let signature = |os, arch| {
            feed.asset_for(&target(os, arch))
                .map(|a| a.signature.as_str())
        };
        assert_eq!(signature(Os::Macos, "aarch64"), Some("sig-mac"));
        assert_eq!(signature(Os::Windows, "x86_64"), Some("sig-win"));
        // The AppImage, not the .deb.
        assert_eq!(signature(Os::Linux, "x86_64"), Some("sig-linux"));
    }

    #[test]
    fn an_intel_mac_falls_back_to_the_universal_entry() {
        let feed = Feed::parse(REAL_SHAPE).unwrap();
        let asset = feed.asset_for(&target(Os::Macos, "x86_64"));
        assert_eq!(asset.map(|a| a.signature.as_str()), Some("sig-mac"));
    }

    #[test]
    fn a_system_without_an_entry_gets_none() {
        let feed = Feed::parse(REAL_SHAPE).unwrap();
        assert!(feed.asset_for(&target(Os::Linux, "aarch64")).is_none());
        assert!(feed.asset_for(&target(Os::Windows, "aarch64")).is_none());
    }

    #[test]
    fn a_feed_with_a_plain_http_address_is_refused() {
        let json = r#"{"version":"1.0.0","platforms":{"linux-x86_64":{"url":"http://example.org/a","signature":"s"}}}"#;
        assert!(Feed::parse(json).is_err());
    }

    #[test]
    fn a_feed_without_a_version_is_refused() {
        assert!(Feed::parse(r#"{"version":"","platforms":{}}"#).is_err());
        assert!(Feed::parse("not json").is_err());
    }

    #[test]
    fn the_notes_are_split_by_language() {
        let notes = Feed::parse(REAL_SHAPE).unwrap().notes();
        assert_eq!(notes.en, "- View FITS files.\n- Auto stretch.");
        assert_eq!(notes.de, "- FITS-Dateien ansehen.\n- Auto-Stretch.");
    }

    #[test]
    fn notes_without_headings_are_the_same_in_both_languages() {
        let notes = split_notes("- Fixed a crash.\n");
        assert_eq!(notes.en, "- Fixed a crash.");
        assert_eq!(notes.de, "- Fixed a crash.");
    }

    #[test]
    fn a_missing_language_takes_the_other_one() {
        let notes = split_notes("### English\n\n- Only English.");
        assert_eq!(notes.de, "- Only English.");
        let notes = split_notes("### Deutsch\n\n- Nur Deutsch.");
        assert_eq!(notes.en, "- Nur Deutsch.");
    }
}
