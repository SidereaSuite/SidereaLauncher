//! The system the launcher runs on, the places it installs to, and the small traits that stand between the install logic and the
//! machine (processes, trash, commands, the Windows registry, `dpkg`). The real implementations are in `system.rs`; tests use fakes
//! and temp folders, so the logic of all three systems is testable on any of them.

use std::path::{Path, PathBuf};

use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Macos,
    Windows,
    Linux,
}

impl Os {
    /// The system this build runs on.
    pub fn current() -> Option<Self> {
        if cfg!(target_os = "macos") {
            Some(Self::Macos)
        } else if cfg!(target_os = "windows") {
            Some(Self::Windows)
        } else if cfg!(target_os = "linux") {
            Some(Self::Linux)
        } else {
            None
        }
    }
}

/// Operating system and CPU architecture, the way the `platforms` keys of a feed name them (`aarch64`, `x86_64`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub os: Os,
    pub arch: String,
}

/// Where things go. The real values come from [`Config::system`]; tests point all of them into a temp folder.
#[derive(Debug, Clone)]
pub struct Config {
    pub target: Target,
    /// macOS: where a new app is installed.
    pub install_root: PathBuf,
    /// macOS: where an installed app is looked for (an app found in one of them is updated in place).
    pub search_roots: Vec<PathBuf>,
    /// The launcher's own folder: downloads, the state file and, on Linux, the installed AppImages.
    pub data_dir: PathBuf,
    /// Linux: where the `.desktop` entries go.
    pub applications_dir: PathBuf,
}

impl Config {
    /// The real places of the current user. `None` on a system the launcher is not built for.
    pub fn system() -> Option<Self> {
        let os = Os::current()?;
        let home = dirs::home_dir()?;
        let data = dirs::data_dir()?;
        Some(Self {
            target: Target {
                os,
                arch: std::env::consts::ARCH.to_owned(),
            },
            install_root: PathBuf::from("/Applications"),
            search_roots: vec![PathBuf::from("/Applications"), home.join("Applications")],
            data_dir: data.join("siderea-launcher"),
            applications_dir: data.join("applications"),
        })
    }
}

impl Config {
    /// All places inside `folder`, for trying the launcher without touching the real application folders. Only the folders move: the
    /// system, its processes and its Trash are still the real ones, so only paths below `folder` are ever written or trashed.
    pub fn sandboxed(folder: &Path) -> Self {
        let mut config = Self::system().unwrap_or_else(|| Self {
            target: Target {
                os: Os::current().unwrap_or(Os::Linux),
                arch: std::env::consts::ARCH.to_owned(),
            },
            install_root: PathBuf::new(),
            search_roots: Vec::new(),
            data_dir: PathBuf::new(),
            applications_dir: PathBuf::new(),
        });
        config.install_root = folder.join("Applications");
        config.search_roots = vec![folder.join("Applications"), folder.join("UserApplications")];
        config.data_dir = folder.join("data");
        config.applications_dir = folder.join("desktop-entries");
        config
    }
}

/// What the launcher found installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub version: String,
    /// macOS: the bundle. Windows: the install folder. Linux: the AppImage, or the program in `/usr/bin`.
    pub location: PathBuf,
    /// Installed through the package manager: the launcher shows it but neither updates nor removes it.
    pub managed_by_system: bool,
}

/// A program to start: what to run and with which arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
}

/// Whether an app of the suite is running (a running app is neither replaced nor removed).
pub trait Processes: Send + Sync {
    /// `location`: macOS bundle or install folder; a process whose executable lies inside it counts. `names`: executable names that
    /// count wherever they lie.
    fn is_running(&self, location: &Path, names: &[String]) -> bool;
}

/// Moves a file or folder to the Trash. Nothing of the user's is ever deleted outright.
pub trait Trash: Send + Sync {
    fn trash(&self, path: &Path) -> Result<()>;
}

/// Runs programs: the Windows installer and uninstaller (wait for the exit code) and the apps themselves (start and let go).
pub trait Commands: Send + Sync {
    fn run_wait(&self, spec: &CommandSpec) -> Result<i32>;
    fn spawn(&self, spec: &CommandSpec) -> Result<()>;
}

/// One entry below `...\CurrentVersion\Uninstall` of the Windows registry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UninstallEntry {
    pub key_name: String,
    pub display_name: Option<String>,
    pub display_version: Option<String>,
    pub install_location: Option<String>,
    pub uninstall_string: Option<String>,
}

pub trait UninstallRegistry: Send + Sync {
    /// The entries of the current user and of the machine.
    fn entries(&self) -> Vec<UninstallEntry>;
}

/// The system package manager of Linux (`dpkg`).
pub trait SystemPackages: Send + Sync {
    /// The version of an installed package, `None` when it is not installed.
    fn installed_version(&self, package: &str) -> Option<String>;
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Config;

    #[test]
    fn a_sandbox_keeps_every_place_inside_its_folder() {
        let folder = Path::new("/tmp/sandbox");
        let config = Config::sandboxed(folder);
        let places = [
            &config.install_root,
            &config.data_dir,
            &config.applications_dir,
        ];
        assert!(places.iter().all(|place| place.starts_with(folder)));
        assert!(
            config
                .search_roots
                .iter()
                .all(|root| root.starts_with(folder))
        );
    }
}
