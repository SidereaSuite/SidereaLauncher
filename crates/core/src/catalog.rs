//! The catalogue of the Siderea suite: the fixed facts about each app. It is `catalog.json` at the root of the repository, compiled
//! into the app (it carries the public keys the downloads are checked against, so it is never fetched at run time). Everything that
//! changes with a release (version, notes, download addresses, signatures) comes from the feed of the app itself.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

const EMBEDDED: &str = include_str!("../../../catalog.json");

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Catalog {
    pub apps: Vec<AppEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Localized {
    pub en: String,
    pub de: String,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AppKind {
    Desktop,
    Ios,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Macos,
    Windows,
    Linux,
    Iphone,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MacosInfo {
    /// File name of the bundle, e.g. `Siderea Show.app`.
    pub app_bundle: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsInfo {
    /// Name of the key under `...\Uninstall` that the NSIS installer writes (the product name).
    pub product_name: String,
    pub exe_name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinuxInfo {
    /// Name of the program in `/usr/bin` for a `.deb` installation, and of the process of a running AppImage.
    pub binary_name: String,
    pub deb_package: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub description: Localized,
    pub kind: AppKind,
    pub platforms: Vec<Platform>,
    /// A hidden app is prepared here but never shown.
    #[serde(default)]
    pub hidden: bool,
    /// A coming soon app is shown, but cannot be installed yet: it has no release feed, so it is never checked and never offered.
    #[serde(default)]
    pub coming_soon: bool,
    /// Address of the `latest.json` of the app's Tauri updater.
    pub feed: Option<String>,
    /// The minisign public key of the app's updater (base64 of the key file), as in its `tauri.conf.json`.
    pub pubkey: Option<String>,
    pub bundle_id: String,
    pub macos: Option<MacosInfo>,
    pub windows: Option<WindowsInfo>,
    pub linux: Option<LinuxInfo>,
    pub homepage: String,
    pub releases_url: String,
    pub store_url: Option<String>,
}

impl Catalog {
    /// The catalogue of this build.
    pub fn embedded() -> Self {
        // The file is part of the source and `embedded_catalogue_is_valid` parses it, so this cannot fail in a shipped build.
        Self::parse(EMBEDDED).expect("catalog.json is valid")
    }

    pub fn parse(json: &str) -> Result<Self> {
        let catalog: Self = serde_json::from_str(json).map_err(|e| Error::Feed(e.to_string()))?;
        catalog.validate()?;
        Ok(catalog)
    }

    fn validate(&self) -> Result<()> {
        let mut seen = HashSet::new();
        for app in &self.apps {
            if !seen.insert(app.id.as_str()) {
                return Err(Error::Feed(format!("duplicate app id {}", app.id)));
            }
            // A shown desktop app needs everything to install it; a hidden or coming soon one may still be prepared half way.
            if !app.hidden
                && !app.coming_soon
                && app.kind == AppKind::Desktop
                && (app.feed.is_none() || app.pubkey.is_none())
            {
                return Err(Error::Feed(format!("{} needs a feed and a pubkey", app.id)));
            }
        }
        Ok(())
    }

    /// The apps the window shows, in catalogue order.
    pub fn visible(&self) -> impl Iterator<Item = &AppEntry> {
        self.apps.iter().filter(|app| !app.hidden)
    }

    pub fn find(&self, id: &str) -> Option<&AppEntry> {
        self.apps.iter().find(|app| app.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::{AppKind, Catalog, Platform};

    #[test]
    fn the_embedded_catalogue_is_valid_and_shows_show_planets_stack_and_search() {
        let catalog = Catalog::embedded();
        let visible: Vec<&str> = catalog.visible().map(|app| app.id.as_str()).collect();
        assert_eq!(visible, ["show", "planets", "stack", "search"]);
    }

    #[test]
    fn stack_is_installable_with_its_own_feed_and_key() {
        let catalog = Catalog::embedded();
        let stack = catalog.find("stack").expect("stack is in the catalogue");
        assert!(!stack.hidden && !stack.coming_soon);
        assert_eq!(
            stack.feed.as_deref(),
            Some(
                "https://github.com/SidereaSuite/SidereaStack/releases/latest/download/latest.json"
            )
        );
        // The key of tauri/src-tauri/tauri.release.conf.json in SidereaStack (key id 87871D835EAAD722).
        let key = stack.pubkey.as_deref().expect("stack has a key");
        let decoded =
            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, key).unwrap();
        assert!(
            String::from_utf8(decoded)
                .unwrap()
                .contains("87871D835EAAD722")
        );
    }

    #[test]
    fn search_is_shown_as_coming_soon() {
        let catalog = Catalog::embedded();
        let search = catalog.find("search").expect("search is in the catalogue");
        assert!(!search.hidden && search.coming_soon);
        assert!(search.feed.is_none() && search.pubkey.is_none());
        assert_eq!(search.kind, AppKind::Ios);
    }

    #[test]
    fn stack_names_match_its_release_bundles() {
        // Read from the Siderea Stack 1.0.0 bundles: the NSIS installer and the `.deb` carry `stack-app`,
        // only the portable ZIP renames the exe, and AppImage and `.deb` exist for Linux.
        let catalog = Catalog::embedded();
        let stack = catalog.find("stack").expect("stack is in the catalogue");
        assert_eq!(
            stack.platforms,
            [Platform::Macos, Platform::Windows, Platform::Linux]
        );
        assert_eq!(
            stack.macos.as_ref().map(|m| m.app_bundle.as_str()),
            Some("Siderea Stack.app")
        );
        let windows = stack.windows.as_ref().expect("stack has windows names");
        assert_eq!(
            (windows.product_name.as_str(), windows.exe_name.as_str()),
            ("Siderea Stack", "stack-app.exe")
        );
        let linux = stack.linux.as_ref().expect("stack has linux names");
        assert_eq!(
            (linux.binary_name.as_str(), linux.deb_package.as_str()),
            ("stack-app", "siderea-stack")
        );
        assert_eq!(
            stack.homepage,
            "https://github.com/SidereaSuite/SidereaStack"
        );
    }

    #[test]
    fn only_search_is_coming_soon() {
        let catalog = Catalog::embedded();
        let soon: Vec<&str> = catalog
            .apps
            .iter()
            .filter(|app| app.coming_soon)
            .map(|app| app.id.as_str())
            .collect();
        assert_eq!(soon, ["search"]);
    }

    #[test]
    fn a_coming_soon_desktop_app_needs_no_feed_and_no_key() {
        let json = r#"{"apps":[{"id":"x","name":"X","description":{"en":"","de":""},"kind":"desktop",
            "comingSoon":true,"platforms":["macos"],"bundleId":"a.b","homepage":"","releasesUrl":""}]}"#;
        let catalog = Catalog::parse(json).expect("a coming soon app without a feed is valid");
        assert!(catalog.visible().all(|app| app.coming_soon));
        assert_eq!(catalog.visible().count(), 1);
    }

    #[test]
    fn coming_soon_is_off_unless_the_catalogue_says_so() {
        let json = r#"{"apps":[{"id":"x","name":"X","description":{"en":"","de":""},"kind":"desktop",
            "platforms":["macos"],"bundleId":"a.b","feed":"https://f","pubkey":"k","homepage":"","releasesUrl":""}]}"#;
        let catalog = Catalog::parse(json).unwrap();
        assert!(!catalog.apps[0].coming_soon);
    }

    #[test]
    fn a_shown_desktop_app_without_a_feed_is_refused() {
        let json = r#"{"apps":[{"id":"x","name":"X","description":{"en":"","de":""},"kind":"desktop",
            "platforms":["macos"],"bundleId":"a.b","homepage":"","releasesUrl":""}]}"#;
        assert!(Catalog::parse(json).is_err());
    }

    #[test]
    fn two_apps_with_the_same_id_are_refused() {
        let app = r#"{"id":"x","name":"X","description":{"en":"","de":""},"kind":"ios","hidden":true,
            "platforms":["iphone"],"bundleId":"a.b","homepage":"","releasesUrl":""}"#;
        let json = format!(r#"{{"apps":[{app},{app}]}}"#);
        assert!(Catalog::parse(&json).is_err());
    }
}
