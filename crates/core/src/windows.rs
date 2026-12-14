//! Windows: the app is installed by its NSIS installer, which writes an entry below `...\CurrentVersion\Uninstall` (key = product name)
//! with the version, the install folder and the uninstaller. The launcher reads that entry, runs the installer silently (`/S`) to install
//! or update, and the uninstaller silently to remove.

use std::path::{Path, PathBuf};

use crate::catalog::WindowsInfo;
use crate::error::{Error, Result};
use crate::platform::{CommandSpec, Commands, Installed, UninstallEntry, UninstallRegistry};

fn find_entry(registry: &dyn UninstallRegistry, product_name: &str) -> Option<UninstallEntry> {
    registry.entries().into_iter().find(|entry| {
        entry.key_name == product_name || entry.display_name.as_deref() == Some(product_name)
    })
}

/// Registry values hold paths with and without quotes.
fn unquote(text: &str) -> &str {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix('"') {
        return rest.split('"').next().unwrap_or(rest);
    }
    text
}

pub fn detect(registry: &dyn UninstallRegistry, windows: &WindowsInfo) -> Option<Installed> {
    let entry = find_entry(registry, &windows.product_name)?;
    let location = entry
        .install_location
        .as_deref()
        .map(unquote)
        .filter(|path| !path.is_empty())
        .or_else(|| {
            // Without an install folder the uninstaller lies in it.
            entry
                .uninstall_string
                .as_deref()
                .map(unquote)
                .and_then(|path| Path::new(path).parent().and_then(Path::to_str))
        })
        .map(PathBuf::from)?;
    Some(Installed {
        version: entry.display_version?,
        location,
        managed_by_system: false,
    })
}

/// The NSIS installer, silent. It installs for the current user (the Tauri bundles use `installMode: both`, which decides by who runs it).
pub fn install_command(setup: &Path) -> CommandSpec {
    CommandSpec {
        program: setup.to_owned(),
        args: vec!["/S".into()],
    }
}

/// The uninstaller of the entry, silent. `_?=<folder>` makes NSIS run it in place and wait for it; without it the uninstaller copies
/// itself to a temporary folder and returns at once, before anything is removed.
pub fn uninstall_command(entry: &UninstallEntry) -> Option<CommandSpec> {
    let program = PathBuf::from(unquote(entry.uninstall_string.as_deref()?));
    let folder = program.parent()?.to_string_lossy().into_owned();
    Some(CommandSpec {
        program,
        args: vec!["/S".into(), format!("_?={folder}")],
    })
}

pub fn uninstall(
    registry: &dyn UninstallRegistry,
    commands: &dyn Commands,
    windows: &WindowsInfo,
) -> Result<()> {
    let entry = find_entry(registry, &windows.product_name).ok_or(Error::NotInstalled)?;
    let spec = uninstall_command(&entry)
        .ok_or_else(|| Error::Install("the entry has no uninstaller".into()))?;
    let code = commands.run_wait(&spec)?;
    if code != 0 {
        return Err(Error::Install(format!(
            "the uninstaller ended with code {code}"
        )));
    }
    Ok(())
}

pub fn install(setup: &Path, commands: &dyn Commands) -> Result<()> {
    let code = commands.run_wait(&install_command(setup))?;
    if code != 0 {
        return Err(Error::Install(format!(
            "the installer ended with code {code}"
        )));
    }
    Ok(())
}

pub fn open_command(installed: &Installed, windows: &WindowsInfo) -> CommandSpec {
    CommandSpec {
        program: installed.location.join(&windows.exe_name),
        args: Vec::new(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;
    use std::sync::Mutex;

    use super::{detect, install, install_command, open_command, uninstall, uninstall_command};
    use crate::catalog::{Catalog, WindowsInfo};
    use crate::error::Result;
    use crate::platform::{CommandSpec, Commands, UninstallEntry, UninstallRegistry};

    pub(crate) struct Registry(pub Vec<UninstallEntry>);
    impl UninstallRegistry for Registry {
        fn entries(&self) -> Vec<UninstallEntry> {
            self.0.clone()
        }
    }

    #[derive(Default)]
    pub(crate) struct Recorder {
        pub run: Mutex<Vec<CommandSpec>>,
        pub code: i32,
    }
    impl Commands for Recorder {
        fn run_wait(&self, spec: &CommandSpec) -> Result<i32> {
            self.run.lock().unwrap().push(spec.clone());
            Ok(self.code)
        }
        fn spawn(&self, spec: &CommandSpec) -> Result<()> {
            self.run.lock().unwrap().push(spec.clone());
            Ok(())
        }
    }

    pub(crate) fn show_entry(version: &str) -> UninstallEntry {
        UninstallEntry {
            key_name: "Siderea Show".into(),
            display_name: Some("Siderea Show".into()),
            display_version: Some(version.into()),
            install_location: Some("\"C:/Users/a/AppData/Local/Siderea Show\"".into()),
            uninstall_string: Some(
                "\"C:/Users/a/AppData/Local/Siderea Show/uninstall.exe\"".into(),
            ),
        }
    }

    fn show() -> WindowsInfo {
        Catalog::embedded()
            .find("show")
            .unwrap()
            .windows
            .clone()
            .unwrap()
    }

    #[test]
    fn the_entry_of_the_product_gives_version_and_folder() {
        let registry = Registry(vec![
            UninstallEntry {
                key_name: "Other".into(),
                display_version: Some("5".into()),
                ..UninstallEntry::default()
            },
            show_entry("1.1.0"),
        ]);
        let found = detect(&registry, &show()).unwrap();
        assert_eq!(found.version, "1.1.0");
        assert_eq!(
            found.location,
            Path::new("C:/Users/a/AppData/Local/Siderea Show")
        );
    }

    #[test]
    fn the_folder_comes_from_the_uninstaller_when_the_entry_has_no_location() {
        let mut entry = show_entry("1.1.0");
        entry.install_location = None;
        let found = detect(&Registry(vec![entry]), &show()).unwrap();
        assert_eq!(
            found.location,
            Path::new("C:/Users/a/AppData/Local/Siderea Show")
        );
    }

    #[test]
    fn no_entry_means_not_installed() {
        assert!(detect(&Registry(vec![]), &show()).is_none());
    }

    #[test]
    fn installing_runs_the_setup_silently_and_a_failing_setup_is_an_error() {
        let ok = Recorder::default();
        install(Path::new("C:/t/setup.exe"), &ok).unwrap();
        assert_eq!(
            ok.run.lock().unwrap()[0],
            install_command(Path::new("C:/t/setup.exe"))
        );
        assert_eq!(install_command(Path::new("s.exe")).args, ["/S"]);
        let failing = Recorder {
            code: 2,
            ..Recorder::default()
        };
        assert!(install(Path::new("s.exe"), &failing).is_err());
    }

    #[test]
    fn the_uninstaller_runs_silently_in_place() {
        let spec = uninstall_command(&show_entry("1.0.0")).unwrap();
        assert_eq!(
            spec.program,
            Path::new("C:/Users/a/AppData/Local/Siderea Show/uninstall.exe")
        );
        assert_eq!(spec.args[0], "/S");
        assert!(spec.args[1].starts_with("_?="));
        let recorder = Recorder::default();
        uninstall(&Registry(vec![show_entry("1.0.0")]), &recorder, &show()).unwrap();
        assert_eq!(recorder.run.lock().unwrap().len(), 1);
    }

    #[test]
    fn uninstalling_what_is_not_installed_is_an_error() {
        let recorder = Recorder::default();
        assert!(uninstall(&Registry(vec![]), &recorder, &show()).is_err());
        assert!(recorder.run.lock().unwrap().is_empty());
    }

    #[test]
    fn opening_starts_the_exe_in_the_install_folder() {
        let installed = detect(&Registry(vec![show_entry("1.0.0")]), &show()).unwrap();
        let spec = open_command(&installed, &show());
        assert!(spec.program.to_string_lossy().ends_with("show-app.exe"));
    }
}
