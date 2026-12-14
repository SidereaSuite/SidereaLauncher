//! The Windows registry as an [`UninstallRegistry`]. Only built on Windows; the logic that uses it is tested with fakes.

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};

use crate::platform::{UninstallEntry, UninstallRegistry};

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

pub struct WinRegistry;

fn read_entries(root: &RegKey, entries: &mut Vec<UninstallEntry>) {
    let Ok(uninstall) = root.open_subkey_with_flags(UNINSTALL, KEY_READ) else {
        return;
    };
    for name in uninstall.enum_keys().flatten() {
        let Ok(key) = uninstall.open_subkey_with_flags(&name, KEY_READ) else {
            continue;
        };
        entries.push(UninstallEntry {
            key_name: name,
            display_name: key.get_value("DisplayName").ok(),
            display_version: key.get_value("DisplayVersion").ok(),
            install_location: key.get_value("InstallLocation").ok(),
            uninstall_string: key.get_value("UninstallString").ok(),
        });
    }
}

impl UninstallRegistry for WinRegistry {
    fn entries(&self) -> Vec<UninstallEntry> {
        let mut entries = Vec::new();
        // The current user first: the NSIS installer of the apps installs per user by default.
        read_entries(&RegKey::predef(HKEY_CURRENT_USER), &mut entries);
        read_entries(&RegKey::predef(HKEY_LOCAL_MACHINE), &mut entries);
        entries
    }
}
