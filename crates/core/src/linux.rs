//! Linux: the launcher keeps an AppImage per app in its own data folder and a `.desktop` entry that starts it. What it installed is
//! recorded in its state file. An app installed as a `.deb` is shown with its version, and updates go through the package manager.

use std::fs;
use std::path::{Path, PathBuf};

use crate::catalog::{AppEntry, LinuxInfo};
use crate::error::Result;
use crate::platform::{CommandSpec, Installed, SystemPackages, Trash};
use crate::state::State;

/// The folder of one app inside the data folder.
fn app_dir(data_dir: &Path, id: &str) -> PathBuf {
    data_dir.join("apps").join(id)
}

fn image_name(app: &AppEntry) -> String {
    format!("{}.AppImage", app.name.replace(' ', "-"))
}

pub fn desktop_entry_path(applications_dir: &Path, id: &str) -> PathBuf {
    applications_dir.join(format!("siderea-{id}.desktop"))
}

pub fn detect(
    state: &State,
    app: &AppEntry,
    linux: &LinuxInfo,
    packages: &dyn SystemPackages,
) -> Option<Installed> {
    if let Some(record) = state
        .installed
        .get(&app.id)
        .filter(|record| record.path.is_file())
    {
        return Some(Installed {
            version: record.version.clone(),
            location: record.path.clone(),
            managed_by_system: false,
        });
    }
    packages
        .installed_version(&linux.deb_package)
        .map(|version| Installed {
            // dpkg appends the revision of the package (`1.1.0-1`); the version of the app is what comes before it.
            version: version.split('-').next().unwrap_or(&version).to_owned(),
            location: PathBuf::from("/usr/bin").join(&linux.binary_name),
            managed_by_system: true,
        })
}

/// Puts the downloaded AppImage in place (replacing an older one in one step) and writes the `.desktop` entry. Returns the path of the image.
pub fn install(
    download: &Path,
    data_dir: &Path,
    applications_dir: &Path,
    app: &AppEntry,
) -> Result<PathBuf> {
    let dir = app_dir(data_dir, &app.id);
    fs::create_dir_all(&dir)?;
    let target = dir.join(image_name(app));
    // Next to the target, so the rename is within one folder and a running older image is replaced without being cut in half.
    let staged = dir.join(format!(".{}.new", image_name(app)));
    fs::copy(download, &staged)?;
    make_executable(&staged)?;
    fs::rename(&staged, &target)?;

    fs::create_dir_all(applications_dir)?;
    fs::write(
        desktop_entry_path(applications_dir, &app.id),
        desktop_entry(&app.name, &target),
    )?;
    Ok(target)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<()> {
    Ok(())
}

/// The text of the `.desktop` entry. The path is quoted as the Desktop Entry specification wants it.
pub fn desktop_entry(name: &str, image: &Path) -> String {
    let exec: String = image
        .to_string_lossy()
        .chars()
        .flat_map(|c| match c {
            '"' | '`' | '$' | '\\' => vec!['\\', c],
            _ => vec![c],
        })
        .collect();
    format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec=\"{exec}\"\nCategories=Graphics;Science;\nTerminal=false\n"
    )
}

/// Moves the AppImage's folder to the Trash and removes the `.desktop` entry the launcher wrote.
pub fn uninstall(
    installed: &Installed,
    id: &str,
    applications_dir: &Path,
    trash: &dyn Trash,
) -> Result<()> {
    if let Some(dir) = installed.location.parent() {
        trash.trash(dir)?;
    }
    let entry = desktop_entry_path(applications_dir, id);
    if entry.exists() {
        fs::remove_file(entry)?;
    }
    Ok(())
}

/// An AppImage is started by its path; a program of a package by its name.
pub fn open_command(installed: &Installed, linux: &LinuxInfo) -> CommandSpec {
    let program = if installed.managed_by_system {
        PathBuf::from(&linux.binary_name)
    } else {
        installed.location.clone()
    };
    CommandSpec {
        program,
        args: Vec::new(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::path::Path;

    use super::{desktop_entry, detect, install, open_command, uninstall};
    use crate::catalog::Catalog;
    use crate::platform::{Installed, SystemPackages, Trash};
    use crate::state::{LinuxInstall, State};

    pub(crate) struct Packages(pub Option<&'static str>);
    impl SystemPackages for Packages {
        fn installed_version(&self, package: &str) -> Option<String> {
            assert_eq!(package, "siderea-show");
            self.0.map(str::to_owned)
        }
    }

    struct MoveToFolder(std::path::PathBuf);
    impl Trash for MoveToFolder {
        fn trash(&self, path: &Path) -> crate::error::Result<()> {
            fs::create_dir_all(&self.0)?;
            fs::rename(path, self.0.join(path.file_name().unwrap()))?;
            Ok(())
        }
    }

    #[test]
    fn installing_places_an_executable_appimage_and_a_desktop_entry() {
        let (data, apps, work) = (
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
        );
        let catalog = Catalog::embedded();
        let app = catalog.find("show").unwrap();
        let download = work.path().join("app.AppImage");
        fs::write(&download, "ELF image").unwrap();

        let path = install(&download, data.path(), apps.path(), app).unwrap();
        assert_eq!(path, data.path().join("apps/show/Siderea-Show.AppImage"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "ELF image");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).unwrap().permissions().mode() & 0o111,
                0o111
            );
        }
        let entry = fs::read_to_string(apps.path().join("siderea-show.desktop")).unwrap();
        assert!(entry.contains("Name=Siderea Show"));
        // The Desktop Entry specification wants a backslash in the path escaped, so the expectation escapes it too. On Linux and macOS
        // a temporary path has none; on Windows (where this module is never used, only compiled) every separator is one.
        let exec = path.display().to_string().replace('\\', "\\\\");
        assert!(entry.contains(&format!("Exec=\"{exec}\"")), "{entry}");
    }

    #[test]
    fn installing_again_replaces_the_image() {
        let (data, apps, work) = (
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
        );
        let catalog = Catalog::embedded();
        let app = catalog.find("show").unwrap();
        let download = work.path().join("app.AppImage");
        fs::write(&download, "one").unwrap();
        install(&download, data.path(), apps.path(), app).unwrap();
        fs::write(&download, "two").unwrap();
        let path = install(&download, data.path(), apps.path(), app).unwrap();
        assert_eq!(fs::read_to_string(path).unwrap(), "two");
        assert_eq!(
            fs::read_dir(data.path().join("apps/show")).unwrap().count(),
            1
        );
    }

    #[test]
    fn the_exec_path_of_a_desktop_entry_is_quoted() {
        let entry = desktop_entry("Siderea Show", Path::new("/home/a b/$x/\"q\".AppImage"));
        assert!(
            entry.contains("Exec=\"/home/a b/\\$x/\\\"q\\\".AppImage\""),
            "{entry}"
        );
    }

    #[test]
    fn what_the_launcher_installed_is_found_in_its_state() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("Siderea-Show.AppImage");
        fs::write(&image, "x").unwrap();
        let mut state = State::default();
        state.installed.insert(
            "show".into(),
            LinuxInstall {
                version: "1.1.0".into(),
                path: image.clone(),
            },
        );
        let catalog = Catalog::embedded();
        let app = catalog.find("show").unwrap();
        let found = detect(&state, app, app.linux.as_ref().unwrap(), &Packages(None)).unwrap();
        assert_eq!(
            (
                found.version.as_str(),
                found.location,
                found.managed_by_system
            ),
            ("1.1.0", image, false)
        );
    }

    #[test]
    fn a_recorded_image_that_is_gone_is_not_installed() {
        let mut state = State::default();
        state.installed.insert(
            "show".into(),
            LinuxInstall {
                version: "1.1.0".into(),
                path: "/nonexistent/x.AppImage".into(),
            },
        );
        let catalog = Catalog::embedded();
        let app = catalog.find("show").unwrap();
        assert!(detect(&state, app, app.linux.as_ref().unwrap(), &Packages(None)).is_none());
    }

    #[test]
    fn a_deb_package_is_found_and_belongs_to_the_package_manager() {
        let catalog = Catalog::embedded();
        let app = catalog.find("show").unwrap();
        let found = detect(
            &State::default(),
            app,
            app.linux.as_ref().unwrap(),
            &Packages(Some("1.0.0-1")),
        )
        .unwrap();
        assert_eq!(found.version, "1.0.0");
        assert!(found.managed_by_system);
        assert_eq!(found.location, Path::new("/usr/bin/show-app"));
    }

    #[test]
    fn uninstalling_trashes_the_folder_and_removes_the_entry() {
        let (data, apps, trash) = (
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
        );
        let catalog = Catalog::embedded();
        let app = catalog.find("show").unwrap();
        let download = data.path().join("d");
        fs::write(&download, "x").unwrap();
        let image = install(&download, data.path(), apps.path(), app).unwrap();
        let installed = Installed {
            version: "1.0.0".into(),
            location: image,
            managed_by_system: false,
        };
        uninstall(
            &installed,
            "show",
            apps.path(),
            &MoveToFolder(trash.path().to_owned()),
        )
        .unwrap();
        assert!(!data.path().join("apps/show").exists());
        assert!(trash.path().join("show/Siderea-Show.AppImage").exists());
        assert!(!apps.path().join("siderea-show.desktop").exists());
    }

    #[test]
    fn an_appimage_is_started_by_path_and_a_package_by_name() {
        let catalog = Catalog::embedded();
        let linux = catalog.find("show").unwrap().linux.clone().unwrap();
        let image = Installed {
            version: "1.0.0".into(),
            location: "/data/Siderea-Show.AppImage".into(),
            managed_by_system: false,
        };
        assert_eq!(
            open_command(&image, &linux).program,
            Path::new("/data/Siderea-Show.AppImage")
        );
        let package = Installed {
            managed_by_system: true,
            ..image
        };
        assert_eq!(
            open_command(&package, &linux).program,
            Path::new("show-app")
        );
    }
}
