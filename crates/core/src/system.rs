//! The real implementations of the traits in `platform.rs`: the processes of the machine, the Trash, programs, `dpkg`, and on Windows
//! the registry. Thin on purpose: what they decide is in the pure functions next to them, which the tests cover.

use std::path::Path;
use std::process::{Command, Stdio};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::error::{Error, Result};
use crate::platform::{CommandSpec, Commands, Processes, SystemPackages, Trash, UninstallRegistry};

/// Whether a process with the executable `exe` belongs to an app: it lies inside `location`, or its file name is one of `names`
/// (ignoring case and a trailing `.exe`).
pub fn belongs_to(exe: &Path, location: &Path, names: &[String]) -> bool {
    if !location.as_os_str().is_empty() && exe.starts_with(location) {
        return true;
    }
    let Some(file) = exe.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let file = file.to_lowercase();
    let file = file.strip_suffix(".exe").unwrap_or(&file);
    names.iter().any(|name| {
        let name = name.to_lowercase();
        name.strip_suffix(".exe").unwrap_or(&name) == file
    })
}

pub struct SysProcesses;

impl Processes for SysProcesses {
    fn is_running(&self, location: &Path, names: &[String]) -> bool {
        // A system that cannot list its processes cannot say the app is running; the install then goes ahead.
        let Ok(mut system) = System::new() else {
            return false;
        };
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
        );
        system
            .processes()
            .values()
            .filter_map(|process| process.exe())
            .any(|exe| belongs_to(exe, location, names))
    }
}

pub struct SystemTrash;

impl Trash for SystemTrash {
    fn trash(&self, path: &Path) -> Result<()> {
        trash::delete(path)
            .map_err(|e| Error::Io(format!("cannot move {} to the Trash: {e}", path.display())))
    }
}

pub struct SystemCommands;

fn command(spec: &CommandSpec) -> Command {
    let mut command = Command::new(&spec.program);
    command.args(&spec.args);
    command
}

impl Commands for SystemCommands {
    fn run_wait(&self, spec: &CommandSpec) -> Result<i32> {
        let status = command(spec)
            .status()
            .map_err(|e| Error::Install(format!("cannot start {}: {e}", spec.program.display())))?;
        Ok(status.code().unwrap_or(-1))
    }

    fn spawn(&self, spec: &CommandSpec) -> Result<()> {
        command(spec)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(drop)
            .map_err(|e| Error::Install(format!("cannot start {}: {e}", spec.program.display())))
    }
}

/// `dpkg-query`; on a system without it (anything but Debian and its relatives) nothing is installed as a package.
pub struct Dpkg;

/// The version out of `dpkg-query -W -f='${db:Status-Abbrev} ${Version}'` for an installed package (status `ii`).
fn parse_dpkg(output: &str) -> Option<String> {
    let (status, version) = output.trim().split_once(' ')?;
    (status.trim() == "ii" && !version.trim().is_empty()).then(|| version.trim().to_owned())
}

impl SystemPackages for Dpkg {
    fn installed_version(&self, package: &str) -> Option<String> {
        let output = Command::new("dpkg-query")
            .args(["-W", "-f=${db:Status-Abbrev} ${Version}", package])
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        parse_dpkg(&String::from_utf8_lossy(&output.stdout))
    }
}

/// The registry of this system: the real one on Windows, an empty one elsewhere.
pub fn registry() -> Box<dyn UninstallRegistry> {
    #[cfg(windows)]
    {
        Box::new(crate::winregistry::WinRegistry)
    }
    #[cfg(not(windows))]
    {
        Box::new(NoRegistry)
    }
}

#[cfg(not(windows))]
struct NoRegistry;

#[cfg(not(windows))]
impl UninstallRegistry for NoRegistry {
    fn entries(&self) -> Vec<crate::platform::UninstallEntry> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{belongs_to, parse_dpkg};

    #[test]
    fn a_process_inside_the_bundle_belongs_to_the_app() {
        let bundle = Path::new("/Applications/Siderea Show.app");
        assert!(belongs_to(
            Path::new("/Applications/Siderea Show.app/Contents/MacOS/show-app"),
            bundle,
            &[]
        ));
        assert!(!belongs_to(
            Path::new("/Applications/Siderea Planets.app/Contents/MacOS/planets-app"),
            bundle,
            &[]
        ));
        // A folder that only starts with the same letters is another folder.
        assert!(!belongs_to(
            Path::new("/Applications/Siderea Show.app2/x"),
            bundle,
            &[]
        ));
    }

    #[test]
    fn a_process_with_the_name_of_the_app_belongs_to_it_wherever_it_lies() {
        let names = ["show-app".to_owned()];
        assert!(belongs_to(
            Path::new("/tmp/.mount_abc/usr/bin/show-app"),
            Path::new("/data/x.AppImage"),
            &names
        ));
        assert!(!belongs_to(
            Path::new("/usr/bin/other"),
            Path::new("/data/x.AppImage"),
            &names
        ));
    }

    #[test]
    fn names_are_compared_without_case_and_without_exe() {
        let names = ["show-app.exe".to_owned()];
        assert!(belongs_to(
            Path::new("C:/x/SHOW-APP.EXE"),
            Path::new("D:/other"),
            &names
        ));
        assert!(belongs_to(
            Path::new("/x/show-app"),
            Path::new("/y"),
            &names
        ));
    }

    #[test]
    fn an_empty_location_matches_nothing_by_path() {
        assert!(!belongs_to(Path::new("/anything"), Path::new(""), &[]));
    }

    #[test]
    fn only_an_installed_package_has_a_version() {
        assert_eq!(parse_dpkg("ii 1.1.0\n").as_deref(), Some("1.1.0"));
        // `rc`: removed, configuration left behind.
        assert_eq!(parse_dpkg("rc 1.1.0"), None);
        assert_eq!(parse_dpkg(""), None);
    }
}
