//! The engine: what the window asks for. It lists the apps with what is installed and what is available, checks the feeds, and installs,
//! updates, opens and removes an app. Everything that touches the machine goes through the traits of `platform.rs`, and every place
//! it writes is a field of [`Config`], so the tests run it on a temp folder with fakes.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::catalog::{AppEntry, AppKind, Catalog, Localized, Platform};
use crate::error::{Error, ErrorDto, Result};
use crate::feed::{Feed, Notes};
use crate::http::Http;
use crate::platform::{
    Commands, Config, Installed, Os, Processes, SystemPackages, Trash, UninstallRegistry,
};
use crate::state::{LinuxInstall, State};
use crate::{linux, macos, verify, version, windows};

/// The parts of the machine the engine uses.
pub struct Services {
    pub http: Arc<dyn Http>,
    pub processes: Arc<dyn Processes>,
    pub trash: Arc<dyn Trash>,
    pub commands: Arc<dyn Commands>,
    pub registry: Arc<dyn UninstallRegistry>,
    pub packages: Arc<dyn SystemPackages>,
}

impl Services {
    /// The real machine.
    pub fn system() -> Self {
        Self {
            http: Arc::new(crate::http::UreqHttp::new()),
            processes: Arc::new(crate::system::SysProcesses),
            trash: Arc::new(crate::system::SystemTrash),
            commands: Arc::new(crate::system::SystemCommands),
            registry: Arc::from(crate::system::registry()),
            packages: Arc::new(crate::system::Dpkg),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Downloading,
    Verifying,
    Installing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub id: String,
    pub phase: Phase,
    pub received: u64,
    pub total: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledDto {
    pub version: String,
    pub location: String,
    /// Installed through the package manager: no update and no removal from here.
    pub managed_by_system: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailableDto {
    pub version: String,
    pub pub_date: Option<String>,
    pub notes: Notes,
    /// There is a file for this system.
    pub installable: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDto {
    pub id: String,
    pub name: String,
    pub description: Localized,
    pub kind: AppKind,
    pub platforms: Vec<Platform>,
    /// The app is built for the system the launcher runs on.
    pub supported_here: bool,
    /// The app is shown, but cannot be installed yet: it has no release feed. Never checked, never offered for installing.
    pub coming_soon: bool,
    pub homepage: String,
    pub releases_url: String,
    pub store_url: Option<String>,
    pub installed: Option<InstalledDto>,
    /// From the last check; `None` before the first one and when the check failed.
    pub available: Option<AvailableDto>,
    /// The last check for this app failed.
    pub check_error: Option<ErrorDto>,
    pub update_available: bool,
}

/// The system the launcher runs on, as the window names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OsName {
    Macos,
    Windows,
    Linux,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDto {
    pub os: OsName,
    /// Where a new app is installed (macOS), for the settings dialog; `None` where the installer decides.
    pub install_folder: Option<String>,
    pub auto_check: bool,
    /// Seconds since the Unix epoch of the last completed check.
    pub last_checked: Option<u64>,
}

struct Inner {
    state: State,
    feeds: HashMap<String, std::result::Result<Feed, ErrorDto>>,
    /// The apps with an action under way, each with its cancel flag.
    busy: HashMap<String, Arc<AtomicBool>>,
}

pub struct Engine {
    catalog: Catalog,
    config: Config,
    services: Services,
    inner: Mutex<Inner>,
}

/// Marks an app as busy until it is dropped.
struct BusyGuard<'a> {
    engine: &'a Engine,
    id: String,
}

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.engine.lock().busy.remove(&self.id);
    }
}

/// Removes the working folder of a download, however the installation ends.
struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Lets a progress line through at most every 100 ms (and the first and last one always), so a fast download does not flood the window.
struct Throttle {
    last: Option<Instant>,
}

impl Throttle {
    fn allows(&mut self, finished: bool) -> bool {
        let due = self
            .last
            .is_none_or(|last| last.elapsed() >= Duration::from_millis(100));
        if due || finished {
            self.last = Some(Instant::now());
        }
        due || finished
    }
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

impl Engine {
    pub fn new(catalog: Catalog, config: Config, services: Services) -> Self {
        let state = State::load(&config.data_dir);
        Self {
            catalog,
            config,
            services,
            inner: Mutex::new(Inner {
                state,
                feeds: HashMap::new(),
                busy: HashMap::new(),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn entry(&self, id: &str) -> Result<&AppEntry> {
        self.catalog
            .find(id)
            .ok_or_else(|| Error::UnknownApp(id.to_owned()))
    }

    fn supported_here(&self, app: &AppEntry) -> bool {
        let platform = match self.config.target.os {
            Os::Macos => Platform::Macos,
            Os::Windows => Platform::Windows,
            Os::Linux => Platform::Linux,
        };
        app.kind == AppKind::Desktop && app.platforms.contains(&platform)
    }

    /// What is installed, asked of the system (and, on Linux, of the launcher's own state).
    fn detect(&self, app: &AppEntry) -> Option<Installed> {
        if !self.supported_here(app) {
            return None;
        }
        match self.config.target.os {
            Os::Macos => {
                let info = app.macos.as_ref()?;
                macos::detect(&self.config.search_roots, &info.app_bundle, &app.bundle_id)
            }
            Os::Windows => windows::detect(&*self.services.registry, app.windows.as_ref()?),
            Os::Linux => {
                let state = self.lock().state.clone();
                linux::detect(&state, app, app.linux.as_ref()?, &*self.services.packages)
            }
        }
    }

    fn app_dto(&self, app: &AppEntry) -> AppDto {
        let supported_here = self.supported_here(app);
        let installed = self.detect(app);
        let feed = self.lock().feeds.get(&app.id).cloned();
        let (available, check_error) = match feed {
            Some(Ok(feed)) => (
                Some(AvailableDto {
                    version: feed.version.clone(),
                    pub_date: feed.pub_date.clone(),
                    notes: feed.notes(),
                    installable: supported_here && feed.asset_for(&self.config.target).is_some(),
                }),
                None,
            ),
            Some(Err(error)) => (None, Some(error)),
            None => (None, None),
        };
        let update_available = matches!((&installed, &available), (Some(installed), Some(available))
            if !installed.managed_by_system && available.installable && version::is_newer(&available.version, &installed.version));
        AppDto {
            id: app.id.clone(),
            name: app.name.clone(),
            description: app.description.clone(),
            kind: app.kind,
            platforms: app.platforms.clone(),
            supported_here,
            coming_soon: app.coming_soon,
            homepage: app.homepage.clone(),
            releases_url: app.releases_url.clone(),
            store_url: app.store_url.clone(),
            installed: installed.map(|installed| InstalledDto {
                version: installed.version,
                location: installed.location.to_string_lossy().into_owned(),
                managed_by_system: installed.managed_by_system,
            }),
            available,
            check_error,
            update_available,
        }
    }

    /// The apps the window shows, with what is installed now and what the last check found.
    pub fn apps(&self) -> Vec<AppDto> {
        self.catalog
            .visible()
            .map(|app| self.app_dto(app))
            .collect()
    }

    pub fn app(&self, id: &str) -> Result<AppDto> {
        Ok(self.app_dto(self.entry(id)?))
    }

    /// Reads the feed of every shown app (all at once). A feed that cannot be read marks that app only.
    pub fn check_updates(&self) -> Vec<AppDto> {
        let results: Vec<(String, std::result::Result<Feed, ErrorDto>)> =
            std::thread::scope(|scope| {
                let handles: Vec<_> = self
                    .catalog
                    .visible()
                    // An app coming soon has no release to look for, whatever its entry may already name.
                    .filter(|app| !app.coming_soon)
                    .filter_map(|app| {
                        let url = app.feed.as_deref()?;
                        Some((app.id.clone(), scope.spawn(move || self.fetch_feed(url))))
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|(id, handle)| {
                        let outcome = handle.join().unwrap_or_else(|_| {
                            Err(Error::Feed("the check stopped unexpectedly".into()))
                        });
                        (id, outcome.map_err(|error| error.dto()))
                    })
                    .collect()
            });
        {
            let mut inner = self.lock();
            inner.feeds.extend(results);
            inner.state.last_checked = Some(now_seconds());
            // The time of the check is a convenience; failing to write it is not worth an error.
            let _ = inner.state.save(&self.config.data_dir);
        }
        self.apps()
    }

    fn fetch_feed(&self, url: &str) -> Result<Feed> {
        Feed::parse(&self.services.http.get_text(url)?)
    }

    pub fn settings(&self) -> SettingsDto {
        let inner = self.lock();
        let os = match self.config.target.os {
            Os::Macos => OsName::Macos,
            Os::Windows => OsName::Windows,
            Os::Linux => OsName::Linux,
        };
        SettingsDto {
            os,
            install_folder: (os == OsName::Macos)
                .then(|| self.config.install_root.to_string_lossy().into_owned()),
            auto_check: inner.state.auto_check,
            last_checked: inner.state.last_checked,
        }
    }

    pub fn set_auto_check(&self, auto_check: bool) -> Result<SettingsDto> {
        {
            let mut inner = self.lock();
            inner.state.auto_check = auto_check;
            inner.state.save(&self.config.data_dir)?;
        }
        Ok(self.settings())
    }

    fn begin(&self, id: &str) -> Result<(BusyGuard<'_>, Arc<AtomicBool>)> {
        let mut inner = self.lock();
        if inner.busy.contains_key(id) {
            return Err(Error::Busy);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        inner.busy.insert(id.to_owned(), cancel.clone());
        Ok((
            BusyGuard {
                engine: self,
                id: id.to_owned(),
            },
            cancel,
        ))
    }

    /// Stops the download of an app. Once the file is being installed there is nothing left to cancel.
    pub fn cancel(&self, id: &str) {
        if let Some(flag) = self.lock().busy.get(id) {
            flag.store(true, Ordering::Relaxed);
        }
    }

    fn is_running(&self, app: &AppEntry, installed: &Installed) -> bool {
        let names: Vec<String> = match self.config.target.os {
            Os::Macos => Vec::new(),
            Os::Windows => app.windows.iter().map(|w| w.exe_name.clone()).collect(),
            Os::Linux => app.linux.iter().map(|l| l.binary_name.clone()).collect(),
        };
        self.services
            .processes
            .is_running(&installed.location, &names)
    }

    fn refuse_if_running(&self, app: &AppEntry, installed: &Installed) -> Result<()> {
        if self.is_running(app, installed) {
            return Err(Error::Running(app.name.clone()));
        }
        Ok(())
    }

    /// Installs the app, or updates it to the version of the feed. `on_progress` hears about the three phases.
    pub fn install(&self, id: &str, on_progress: &mut dyn FnMut(Progress)) -> Result<AppDto> {
        let app = self.entry(id)?;
        if !self.supported_here(app) || app.coming_soon {
            return Err(Error::Unsupported);
        }
        let (_busy, cancel) = self.begin(id)?;
        let (feed_url, pubkey) = app
            .feed
            .as_deref()
            .zip(app.pubkey.as_deref())
            .ok_or(Error::Unsupported)?;

        let installed = self.detect(app);
        if let Some(installed) = &installed {
            if installed.managed_by_system {
                return Err(Error::SystemPackage);
            }
            self.refuse_if_running(app, installed)?;
        }

        // The feed again, not the one of the last check: the release may have changed since, and what is installed is what is signed now.
        let feed = self.fetch_feed(feed_url)?;
        self.lock().feeds.insert(id.to_owned(), Ok(feed.clone()));
        let asset = feed
            .asset_for(&self.config.target)
            .ok_or(Error::NoBuild)?
            .clone();

        let work = self.config.data_dir.join("downloads").join(id);
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work)?;
        let _cleanup = RemoveOnDrop(work.clone());
        let file = work.join(download_name(self.config.target.os));

        let mut report = |phase: Phase, received: u64, total: Option<u64>| {
            on_progress(Progress {
                id: id.to_owned(),
                phase,
                received,
                total,
            });
        };
        let mut throttle = Throttle { last: None };
        self.services.http.download(
            &asset.url,
            &file,
            &mut |received, total| {
                if throttle.allows(total == Some(received)) {
                    report(Phase::Downloading, received, total);
                }
            },
            &cancel,
        )?;

        report(Phase::Verifying, 0, None);
        verify::verify_file(&file, pubkey, &asset.signature)?;

        // The app may have been started while it downloaded.
        let installed = self.detect(app);
        if let Some(installed) = &installed {
            self.refuse_if_running(app, installed)?;
        }
        report(Phase::Installing, 0, None);
        self.place(app, &feed, &file, installed.as_ref())?;
        drop(_cleanup);
        Ok(self.app_dto(app))
    }

    /// The last step of an installation: the verified file goes where this system keeps its apps.
    fn place(
        &self,
        app: &AppEntry,
        feed: &Feed,
        file: &Path,
        installed: Option<&Installed>,
    ) -> Result<()> {
        match self.config.target.os {
            Os::Macos => {
                let info = app.macos.as_ref().ok_or(Error::Unsupported)?;
                // An app found in ~/Applications is updated there, not copied to /Applications.
                let root = installed
                    .and_then(|installed| installed.location.parent())
                    .unwrap_or(&self.config.install_root);
                macos::install(file, root, &info.app_bundle, &app.bundle_id)?;
            }
            Os::Windows => {
                let info = app.windows.as_ref().ok_or(Error::Unsupported)?;
                windows::install(file, &*self.services.commands)?;
                if windows::detect(&*self.services.registry, info).is_none() {
                    return Err(Error::Install(
                        "the installer finished, but the app is not registered".into(),
                    ));
                }
            }
            Os::Linux => {
                let path = linux::install(
                    file,
                    &self.config.data_dir,
                    &self.config.applications_dir,
                    app,
                )?;
                let mut inner = self.lock();
                inner.state.installed.insert(
                    app.id.clone(),
                    LinuxInstall {
                        version: feed.version.clone(),
                        path,
                    },
                );
                inner.state.save(&self.config.data_dir)?;
            }
        }
        Ok(())
    }

    /// Starts the installed app.
    pub fn open(&self, id: &str) -> Result<()> {
        let app = self.entry(id)?;
        let installed = self.detect(app).ok_or(Error::NotInstalled)?;
        let spec = match self.config.target.os {
            Os::Macos => macos::open_command(&installed),
            Os::Windows => {
                windows::open_command(&installed, app.windows.as_ref().ok_or(Error::Unsupported)?)
            }
            Os::Linux => {
                linux::open_command(&installed, app.linux.as_ref().ok_or(Error::Unsupported)?)
            }
        };
        self.services.commands.spawn(&spec)
    }

    /// Removes the app: to the Trash on macOS and Linux, through its uninstaller on Windows.
    pub fn uninstall(&self, id: &str) -> Result<AppDto> {
        let app = self.entry(id)?;
        let (_busy, _cancel) = self.begin(id)?;
        let installed = self.detect(app).ok_or(Error::NotInstalled)?;
        if installed.managed_by_system {
            return Err(Error::SystemPackage);
        }
        self.refuse_if_running(app, &installed)?;
        match self.config.target.os {
            Os::Macos => macos::uninstall(&installed, &*self.services.trash)?,
            Os::Windows => windows::uninstall(
                &*self.services.registry,
                &*self.services.commands,
                app.windows.as_ref().ok_or(Error::Unsupported)?,
            )?,
            Os::Linux => {
                linux::uninstall(
                    &installed,
                    id,
                    &self.config.applications_dir,
                    &*self.services.trash,
                )?;
                let mut inner = self.lock();
                inner.state.installed.remove(id);
                inner.state.save(&self.config.data_dir)?;
            }
        }
        Ok(self.app_dto(app))
    }
}

/// The name the download gets in the working folder: it says what kind of file it is.
fn download_name(os: Os) -> &'static str {
    match os {
        Os::Macos => "app.app.tar.gz",
        Os::Windows => "setup.exe",
        Os::Linux => "app.AppImage",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use super::{Engine, Phase, Progress, Services};
    use crate::catalog::Catalog;
    use crate::error::{Error, ErrorCode, Result};
    use crate::http::{Http, OnProgress};
    use crate::platform::{
        CommandSpec, Commands, Config, Os, Processes, SystemPackages, Target, Trash,
        UninstallEntry, UninstallRegistry,
    };
    use crate::state::State;
    use crate::{macos, verify, windows};

    const SHOW_FEED: &str =
        "https://github.com/SidereaSuite/SidereaShow/releases/latest/download/latest.json";
    const PLANETS_FEED: &str =
        "https://github.com/SidereaSuite/SidereaPlanets/releases/latest/download/latest.json";
    const STACK_FEED: &str =
        "https://github.com/SidereaSuite/SidereaStack/releases/latest/download/latest.json";
    const ASSET: &str = "https://api.github.com/repos/o/r/releases/assets/4";

    /// Serves feeds and files from memory; a feed that is not there is a network error.
    #[derive(Default)]
    struct FakeHttp {
        texts: Mutex<HashMap<String, String>>,
        files: Mutex<HashMap<String, Vec<u8>>>,
        downloads: AtomicUsize,
    }

    impl Http for FakeHttp {
        fn get_text(&self, url: &str) -> Result<String> {
            self.texts
                .lock()
                .unwrap()
                .get(url)
                .cloned()
                .ok_or_else(|| Error::Network(format!("no route to {url}")))
        }

        fn download(
            &self,
            url: &str,
            dest: &Path,
            on_progress: OnProgress<'_>,
            cancel: &AtomicBool,
        ) -> Result<()> {
            self.downloads.fetch_add(1, Ordering::Relaxed);
            let data = self
                .files
                .lock()
                .unwrap()
                .get(url)
                .cloned()
                .ok_or_else(|| Error::Network("404".into()))?;
            let total = data.len() as u64;
            let mut received = 0;
            on_progress(0, Some(total));
            for chunk in data.chunks(4) {
                if cancel.load(Ordering::Relaxed) {
                    return Err(Error::Cancelled);
                }
                received += chunk.len() as u64;
                on_progress(received, Some(total));
            }
            fs::write(dest, data)?;
            Ok(())
        }
    }

    struct Running(AtomicBool);
    impl Processes for Running {
        fn is_running(&self, _: &Path, _: &[String]) -> bool {
            self.0.load(Ordering::Relaxed)
        }
    }

    struct MoveToFolder(PathBuf);
    impl Trash for MoveToFolder {
        fn trash(&self, path: &Path) -> Result<()> {
            fs::create_dir_all(&self.0)?;
            fs::rename(path, self.0.join(path.file_name().unwrap()))?;
            Ok(())
        }
    }

    /// The Windows registry and the programs it reacts to in one: running a setup adds the entry, running an uninstaller removes it.
    #[derive(Default)]
    struct WinWorld {
        entries: Mutex<Vec<UninstallEntry>>,
        runs: Mutex<Vec<CommandSpec>>,
        setup_version: Mutex<String>,
    }
    impl UninstallRegistry for WinWorld {
        fn entries(&self) -> Vec<UninstallEntry> {
            self.entries.lock().unwrap().clone()
        }
    }
    impl Commands for WinWorld {
        fn run_wait(&self, spec: &CommandSpec) -> Result<i32> {
            self.runs.lock().unwrap().push(spec.clone());
            let mut entries = self.entries.lock().unwrap();
            if spec.program.ends_with("setup.exe") {
                entries.retain(|e| e.key_name != "Siderea Show");
                entries.push(windows::tests::show_entry(
                    &self.setup_version.lock().unwrap(),
                ));
            } else {
                entries.retain(|e| e.key_name != "Siderea Show");
            }
            Ok(0)
        }
        fn spawn(&self, spec: &CommandSpec) -> Result<()> {
            self.runs.lock().unwrap().push(spec.clone());
            Ok(())
        }
    }

    struct Packages(Option<&'static str>);
    impl SystemPackages for Packages {
        fn installed_version(&self, package: &str) -> Option<String> {
            (package == "siderea-show")
                .then(|| self.0.map(str::to_owned))
                .flatten()
        }
    }

    struct World {
        engine: Engine,
        http: Arc<FakeHttp>,
        running: Arc<Running>,
        win: Arc<WinWorld>,
        commands: Arc<WinWorld>,
        root: tempfile::TempDir,
        pubkey: String,
        signature: String,
    }

    impl World {
        fn path(&self, sub: &str) -> PathBuf {
            self.root.path().join(sub)
        }
    }

    /// An engine on a temp folder for `os`, with `data` served as the download of Siderea Show and a feed that names `version`.
    fn world(os: Os, version: &str, data: &[u8], packages: Option<&'static str>) -> World {
        world_with(os, version, data, packages, |_| {})
    }

    /// Like [`world`], with `edit` applied to the catalogue before the engine is built.
    fn world_with(
        os: Os,
        version: &str,
        data: &[u8],
        packages: Option<&'static str>,
        edit: impl FnOnce(&mut Catalog),
    ) -> World {
        let root = tempfile::tempdir().unwrap();
        let (pubkey, signature) = verify::tests::sign(data);
        let mut catalog = Catalog::embedded();
        edit(&mut catalog);
        for app in &mut catalog.apps {
            app.pubkey = app.pubkey.as_ref().map(|_| pubkey.clone());
        }
        let config = Config {
            target: Target {
                os,
                arch: if os == Os::Macos { "aarch64" } else { "x86_64" }.into(),
            },
            install_root: root.path().join("Applications"),
            search_roots: vec![
                root.path().join("Applications"),
                root.path().join("UserApplications"),
            ],
            data_dir: root.path().join("data"),
            applications_dir: root.path().join("desktop-entries"),
        };
        fs::create_dir_all(&config.install_root).unwrap();
        let http = Arc::new(FakeHttp::default());
        http.texts
            .lock()
            .unwrap()
            .insert(SHOW_FEED.into(), feed_json(version, &signature));
        http.files
            .lock()
            .unwrap()
            .insert(ASSET.into(), data.to_vec());
        let running = Arc::new(Running(AtomicBool::new(false)));
        let win = Arc::new(WinWorld::default());
        *win.setup_version.lock().unwrap() = version.to_owned();
        let services = Services {
            http: http.clone(),
            processes: running.clone(),
            trash: Arc::new(MoveToFolder(root.path().join("Trash"))),
            commands: win.clone(),
            registry: win.clone(),
            packages: Arc::new(Packages(packages)),
        };
        World {
            engine: Engine::new(catalog, config, services),
            http,
            running,
            commands: win.clone(),
            win,
            root,
            pubkey,
            signature,
        }
    }

    fn feed_json(version: &str, signature: &str) -> String {
        let asset = format!(r#"{{"url":"{ASSET}","signature":"{signature}"}}"#);
        format!(
            r####"{{"version":"{version}","notes":"### English\n\n- New.\n\n### Deutsch\n\n- Neu.","pub_date":"2026-12-04T12:00:00Z",
            "platforms":{{"darwin-aarch64":{asset},"darwin-universal":{asset},"windows-x86_64":{asset},"linux-x86_64":{asset}}}}}"####
        )
    }

    fn install_collecting(w: &World, id: &str) -> (Result<super::AppDto>, Vec<Progress>) {
        let mut seen = Vec::new();
        let result = w.engine.install(id, &mut |p| seen.push(p));
        (result, seen)
    }

    /// A mac world whose download is a real `.app.tar.gz` of Siderea Show `version`.
    fn mac_world(version: &str) -> World {
        let work = tempfile::tempdir().unwrap();
        let archive =
            macos::tests::pack(work.path(), macos::tests::BUNDLE, macos::tests::ID, version);
        world(Os::Macos, version, &fs::read(archive).unwrap(), None)
    }

    #[test]
    fn a_fresh_install_on_a_mac_reports_the_three_phases_and_installs_the_app() {
        let w = mac_world("1.1.0");
        let (result, seen) = install_collecting(&w, "show");
        let dto = result.unwrap();
        assert_eq!(
            dto.installed.as_ref().map(|i| i.version.as_str()),
            Some("1.1.0")
        );
        assert!(!dto.update_available);
        assert!(
            w.path("Applications/Siderea Show.app/Contents/Info.plist")
                .exists()
        );

        let phases: Vec<Phase> = seen.iter().map(|p| p.phase).collect();
        let first = |phase| phases.iter().position(|p| *p == phase).unwrap();
        assert!(first(Phase::Downloading) < first(Phase::Verifying));
        assert!(first(Phase::Verifying) < first(Phase::Installing));
        let last_download = seen
            .iter()
            .rfind(|p| p.phase == Phase::Downloading)
            .unwrap();
        assert_eq!(Some(last_download.received), last_download.total);
        assert!(seen.iter().all(|p| p.id == "show"));
    }

    #[test]
    fn an_install_leaves_no_download_behind() {
        let w = mac_world("1.1.0");
        install_collecting(&w, "show").0.unwrap();
        assert_eq!(fs::read_dir(w.path("data/downloads")).unwrap().count(), 0);
    }

    #[test]
    fn an_update_replaces_the_installed_version_and_clears_the_update_flag() {
        let w = mac_world("1.1.0");
        macos::tests::write_bundle(
            &w.path("Applications"),
            macos::tests::BUNDLE,
            macos::tests::ID,
            "1.0.0",
        );
        w.engine.check_updates();
        let before = w.engine.app("show").unwrap();
        assert!(before.update_available);
        assert_eq!(before.installed.as_ref().unwrap().version, "1.0.0");
        assert_eq!(before.available.as_ref().unwrap().version, "1.1.0");

        let after = install_collecting(&w, "show").0.unwrap();
        assert_eq!(after.installed.as_ref().unwrap().version, "1.1.0");
        assert!(!after.update_available);
    }

    #[test]
    fn an_app_found_in_the_user_folder_is_updated_there() {
        let w = mac_world("1.1.0");
        macos::tests::write_bundle(
            &w.path("UserApplications"),
            macos::tests::BUNDLE,
            macos::tests::ID,
            "1.0.0",
        );
        install_collecting(&w, "show").0.unwrap();
        // Compared as paths: the engine joins with the separator of the system, a literal "/" in the expectation would not match on Windows.
        let location = w.engine.app("show").unwrap().installed.unwrap().location;
        assert_eq!(
            PathBuf::from(location),
            w.path("UserApplications").join("Siderea Show.app")
        );
        assert!(!w.path("Applications/Siderea Show.app").exists());
    }

    #[test]
    fn a_download_that_fails_the_signature_check_installs_nothing() {
        let w = mac_world("1.1.0");
        // The feed vouches for other bytes than the ones served.
        w.http
            .files
            .lock()
            .unwrap()
            .insert(ASSET.into(), b"tampered".to_vec());
        let (result, seen) = install_collecting(&w, "show");
        assert_eq!(result.unwrap_err().code(), ErrorCode::Signature);
        assert!(seen.iter().any(|p| p.phase == Phase::Verifying));
        assert!(!seen.iter().any(|p| p.phase == Phase::Installing));
        assert!(!w.path("Applications/Siderea Show.app").exists());
        assert_eq!(fs::read_dir(w.path("data/downloads")).unwrap().count(), 0);
    }

    #[test]
    fn a_signature_of_a_foreign_key_is_refused_even_when_it_is_valid_for_the_data() {
        let w = mac_world("1.1.0");
        let data = w.http.files.lock().unwrap()[ASSET].clone();
        let (_, foreign_signature) = verify::tests::sign(&data);
        w.http
            .texts
            .lock()
            .unwrap()
            .insert(SHOW_FEED.into(), feed_json("1.1.0", &foreign_signature));
        assert_eq!(
            install_collecting(&w, "show").0.unwrap_err().code(),
            ErrorCode::Signature
        );
        assert!(!w.path("Applications/Siderea Show.app").exists());
        // The key and the signature of the world do verify, so the refusal above is about the key.
        assert!(verify::verify(&data, &w.pubkey, &w.signature).is_ok());
    }

    #[test]
    fn a_running_app_is_neither_updated_nor_downloaded() {
        let w = mac_world("1.1.0");
        macos::tests::write_bundle(
            &w.path("Applications"),
            macos::tests::BUNDLE,
            macos::tests::ID,
            "1.0.0",
        );
        w.running.0.store(true, Ordering::Relaxed);
        let error = install_collecting(&w, "show").0.unwrap_err();
        assert_eq!(error.code(), ErrorCode::Running);
        assert_eq!(w.http.downloads.load(Ordering::Relaxed), 0);
        assert_eq!(
            w.engine.app("show").unwrap().installed.unwrap().version,
            "1.0.0"
        );
    }

    #[test]
    fn an_app_started_during_the_download_is_not_replaced() {
        let w = mac_world("1.1.0");
        macos::tests::write_bundle(
            &w.path("Applications"),
            macos::tests::BUNDLE,
            macos::tests::ID,
            "1.0.0",
        );
        let running = w.running.clone();
        let result = w.engine.install("show", &mut |p| {
            if p.phase == Phase::Verifying {
                running.0.store(true, Ordering::Relaxed);
            }
        });
        assert_eq!(result.unwrap_err().code(), ErrorCode::Running);
        assert_eq!(
            w.engine.app("show").unwrap().installed.unwrap().version,
            "1.0.0"
        );
    }

    #[test]
    fn a_download_can_be_cancelled_and_leaves_nothing_behind() {
        let w = mac_world("1.1.0");
        let mut cancelled = false;
        let result = w.engine.install("show", &mut |p| {
            if p.phase == Phase::Downloading && !cancelled {
                cancelled = true;
                w.engine.cancel("show");
            }
        });
        assert_eq!(result.unwrap_err().code(), ErrorCode::Cancelled);
        assert!(!w.path("Applications/Siderea Show.app").exists());
        assert_eq!(fs::read_dir(w.path("data/downloads")).unwrap().count(), 0);
        // The app is free again afterwards.
        assert!(install_collecting(&w, "show").0.is_ok());
    }

    #[test]
    fn a_second_action_on_a_busy_app_is_refused() {
        let w = mac_world("1.1.0");
        let mut inner_error = None;
        let result = w.engine.install("show", &mut |p| {
            if p.phase == Phase::Verifying {
                inner_error = Some(w.engine.install("show", &mut |_| {}).unwrap_err().code());
            }
        });
        assert!(result.is_ok());
        assert_eq!(inner_error, Some(ErrorCode::Busy));
    }

    #[test]
    fn a_feed_without_a_file_for_this_system_is_no_build() {
        let w = mac_world("1.1.0");
        w.http.texts.lock().unwrap().insert(
            SHOW_FEED.into(),
            r#"{"version":"1.1.0","platforms":{"linux-x86_64":{"url":"https://x/y","signature":"s"}}}"#.into(),
        );
        assert_eq!(
            install_collecting(&w, "show").0.unwrap_err().code(),
            ErrorCode::NoBuild
        );
    }

    #[test]
    fn a_failing_feed_marks_only_its_own_app() {
        let w = mac_world("1.1.0");
        let apps = w.engine.check_updates();
        let show = apps.iter().find(|a| a.id == "show").unwrap();
        let planets = apps.iter().find(|a| a.id == "planets").unwrap();
        assert_eq!(show.available.as_ref().unwrap().version, "1.1.0");
        assert!(show.check_error.is_none());
        assert!(planets.available.is_none());
        assert_eq!(
            planets.check_error.as_ref().unwrap().code,
            ErrorCode::Network
        );
        // A later successful check clears the error.
        w.http
            .texts
            .lock()
            .unwrap()
            .insert(PLANETS_FEED.into(), feed_json("1.6.0", &w.signature));
        let planets = w
            .engine
            .check_updates()
            .into_iter()
            .find(|a| a.id == "planets")
            .unwrap();
        assert!(planets.check_error.is_none() && planets.available.is_some());
    }

    #[test]
    fn the_notes_of_both_languages_reach_the_window() {
        let w = mac_world("1.1.0");
        let show = w
            .engine
            .check_updates()
            .into_iter()
            .find(|a| a.id == "show")
            .unwrap();
        let available = show.available.unwrap();
        assert_eq!(
            (available.notes.en.as_str(), available.notes.de.as_str()),
            ("- New.", "- Neu.")
        );
        assert!(available.installable);
        assert_eq!(available.pub_date.as_deref(), Some("2026-12-04T12:00:00Z"));
    }

    #[test]
    fn a_check_records_its_time_and_the_setting_survives_a_restart() {
        let w = mac_world("1.1.0");
        assert_eq!(w.engine.settings().last_checked, None);
        w.engine.check_updates();
        w.engine.set_auto_check(false).unwrap();
        assert!(w.engine.settings().last_checked.is_some());
        let state = State::load(&w.path("data"));
        assert!(!state.auto_check);
        assert!(state.last_checked.is_some());
    }

    #[test]
    fn before_a_check_nothing_is_known_about_the_available_version() {
        let w = mac_world("1.1.0");
        let show = w
            .engine
            .apps()
            .into_iter()
            .find(|a| a.id == "show")
            .unwrap();
        assert!(show.available.is_none() && show.check_error.is_none() && show.installed.is_none());
        assert!(show.supported_here && !show.update_available);
    }

    /// Marks Stack as coming soon again while it keeps its feed and key, to test the coming soon rule on a desktop app.
    fn stack_marked_coming_soon(catalog: &mut Catalog) {
        let stack = catalog.apps.iter_mut().find(|a| a.id == "stack").unwrap();
        stack.coming_soon = true;
        assert!(stack.feed.is_some() && stack.pubkey.is_some());
    }

    #[test]
    fn only_search_is_listed_as_coming_soon() {
        let w = mac_world("1.1.0");
        let apps = w.engine.apps();
        let ids: Vec<&str> = apps.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["show", "planets", "stack", "search"]);
        let soon: Vec<&str> = apps
            .iter()
            .filter(|a| a.coming_soon)
            .map(|a| a.id.as_str())
            .collect();
        assert_eq!(soon, ["search"]);
        let stack = apps.iter().find(|a| a.id == "stack").unwrap();
        assert!(stack.supported_here && stack.available.is_none() && stack.check_error.is_none());
        // An iPhone app is listed on every system, but this one cannot install or check it.
        let search = apps.iter().find(|a| a.id == "search").unwrap();
        assert!(
            !search.supported_here && search.available.is_none() && search.check_error.is_none()
        );
    }

    #[test]
    fn stack_is_checked_against_its_own_feed_and_installed_on_a_mac() {
        let work = tempfile::tempdir().unwrap();
        let archive = macos::tests::pack(
            work.path(),
            "Siderea Stack.app",
            "de.kuhlmay.siderea.stack",
            "1.0.1",
        );
        let w = world(Os::Macos, "1.0.1", &fs::read(archive).unwrap(), None);
        w.http
            .texts
            .lock()
            .unwrap()
            .insert(STACK_FEED.into(), feed_json("1.0.1", &w.signature));
        let apps = w.engine.check_updates();
        let stack = apps.iter().find(|a| a.id == "stack").unwrap();
        assert!(stack.check_error.is_none(), "{:?}", stack.check_error);
        assert_eq!(
            stack.available.as_ref().map(|a| a.version.as_str()),
            Some("1.0.1")
        );
        let dto = install_collecting(&w, "stack").0.unwrap();
        assert_eq!(
            dto.installed.as_ref().map(|i| i.version.as_str()),
            Some("1.0.1")
        );
        assert!(
            w.path("Applications/Siderea Stack.app/Contents/Info.plist")
                .exists()
        );
    }

    #[test]
    fn an_app_coming_soon_is_never_checked_even_when_it_has_a_feed() {
        let w = world_with(Os::Macos, "1.1.0", b"x", None, stack_marked_coming_soon);
        let apps = w.engine.check_updates();
        let stack = apps.iter().find(|a| a.id == "stack").unwrap();
        // No request went out (the fake serves nothing for the feed of Stack, so a request would have left a network error).
        assert!(stack.check_error.is_none(), "{:?}", stack.check_error);
        assert!(stack.available.is_none() && !stack.update_available);
        // The other apps are checked as before.
        let show = apps.iter().find(|a| a.id == "show").unwrap();
        assert!(show.available.is_some());
    }

    #[test]
    fn an_app_coming_soon_is_never_installed_even_when_it_has_a_feed() {
        let w = world_with(Os::Macos, "1.1.0", b"x", None, stack_marked_coming_soon);
        assert_eq!(
            install_collecting(&w, "stack").0.unwrap_err().code(),
            ErrorCode::Unsupported
        );
        assert_eq!(w.http.downloads.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn an_app_coming_soon_that_happens_to_be_installed_is_still_detected() {
        let w = world_with(Os::Macos, "1.1.0", b"x", None, stack_marked_coming_soon);
        macos::tests::write_bundle(
            &w.path("Applications"),
            "Siderea Stack.app",
            "de.kuhlmay.siderea.stack",
            "0.9.0",
        );
        let stack = w.engine.app("stack").unwrap();
        assert!(stack.coming_soon);
        assert_eq!(
            stack.installed.as_ref().map(|i| i.version.as_str()),
            Some("0.9.0")
        );
        assert!(!stack.update_available);
    }

    #[test]
    fn an_unknown_app_and_an_app_for_another_system_are_refused() {
        let w = mac_world("1.1.0");
        assert_eq!(
            install_collecting(&w, "nope").0.unwrap_err().code(),
            ErrorCode::UnknownApp
        );
        // Search is an iPhone app.
        assert_eq!(
            install_collecting(&w, "search").0.unwrap_err().code(),
            ErrorCode::Unsupported
        );
    }

    #[test]
    fn uninstalling_on_a_mac_moves_the_app_to_the_trash() {
        let w = mac_world("1.1.0");
        macos::tests::write_bundle(
            &w.path("Applications"),
            macos::tests::BUNDLE,
            macos::tests::ID,
            "1.0.0",
        );
        let dto = w.engine.uninstall("show").unwrap();
        assert!(dto.installed.is_none());
        assert!(!w.path("Applications/Siderea Show.app").exists());
        assert!(w.path("Trash/Siderea Show.app").exists());
    }

    #[test]
    fn a_running_app_is_not_uninstalled_and_a_missing_one_is_an_error() {
        let w = mac_world("1.1.0");
        assert_eq!(
            w.engine.uninstall("show").unwrap_err().code(),
            ErrorCode::NotInstalled
        );
        macos::tests::write_bundle(
            &w.path("Applications"),
            macos::tests::BUNDLE,
            macos::tests::ID,
            "1.0.0",
        );
        w.running.0.store(true, Ordering::Relaxed);
        assert_eq!(
            w.engine.uninstall("show").unwrap_err().code(),
            ErrorCode::Running
        );
        assert!(w.path("Applications/Siderea Show.app").exists());
    }

    #[test]
    fn opening_an_installed_mac_app_asks_the_system_to_open_it() {
        let w = mac_world("1.1.0");
        assert_eq!(
            w.engine.open("show").unwrap_err().code(),
            ErrorCode::NotInstalled
        );
        macos::tests::write_bundle(
            &w.path("Applications"),
            macos::tests::BUNDLE,
            macos::tests::ID,
            "1.0.0",
        );
        w.engine.open("show").unwrap();
        let runs = w.commands.runs.lock().unwrap();
        assert_eq!(runs[0].program, Path::new("/usr/bin/open"));
        assert!(runs[0].args[0].ends_with("Siderea Show.app"));
    }

    #[test]
    fn on_linux_an_install_is_recorded_found_again_and_removed() {
        let w = world(Os::Linux, "1.1.0", b"appimage bytes", None);
        let dto = install_collecting(&w, "show").0.unwrap();
        assert_eq!(dto.installed.as_ref().unwrap().version, "1.1.0");
        assert!(w.path("desktop-entries/siderea-show.desktop").exists());
        // A new engine on the same folders (a restart of the launcher) finds it through the state file.
        assert!(State::load(&w.path("data")).installed.contains_key("show"));

        let dto = w.engine.uninstall("show").unwrap();
        assert!(dto.installed.is_none());
        assert!(!w.path("desktop-entries/siderea-show.desktop").exists());
        assert!(State::load(&w.path("data")).installed.is_empty());
    }

    #[test]
    fn on_linux_a_deb_package_is_shown_but_not_touched() {
        let w = world(Os::Linux, "1.1.0", b"appimage bytes", Some("1.0.0-1"));
        w.engine.check_updates();
        let show = w.engine.app("show").unwrap();
        let installed = show.installed.as_ref().unwrap();
        assert_eq!(installed.version, "1.0.0");
        assert!(installed.managed_by_system);
        // The package manager brings the update, so the window does not offer one.
        assert!(!show.update_available);
        assert_eq!(
            install_collecting(&w, "show").0.unwrap_err().code(),
            ErrorCode::SystemPackage
        );
        assert_eq!(
            w.engine.uninstall("show").unwrap_err().code(),
            ErrorCode::SystemPackage
        );
    }

    #[test]
    fn on_windows_the_setup_runs_silently_and_the_registry_entry_gives_the_version() {
        let w = world(Os::Windows, "1.1.0", b"setup bytes", None);
        let dto = install_collecting(&w, "show").0.unwrap();
        assert_eq!(dto.installed.as_ref().unwrap().version, "1.1.0");
        let runs = w.win.runs.lock().unwrap();
        assert_eq!(runs.len(), 1);
        assert!(runs[0].program.ends_with("setup.exe"));
        assert_eq!(runs[0].args, ["/S"]);
    }

    #[test]
    fn on_windows_an_uninstall_runs_the_uninstaller_of_the_entry() {
        let w = world(Os::Windows, "1.1.0", b"setup bytes", None);
        w.win
            .entries
            .lock()
            .unwrap()
            .push(windows::tests::show_entry("1.0.0"));
        let dto = w.engine.uninstall("show").unwrap();
        assert!(dto.installed.is_none());
        assert!(
            w.win.runs.lock().unwrap()[0]
                .program
                .ends_with("uninstall.exe")
        );
    }

    #[test]
    fn the_settings_name_the_system_and_the_install_folder_of_a_mac_only() {
        let mac = mac_world("1.1.0").engine.settings();
        assert_eq!(mac.os, super::OsName::Macos);
        assert!(
            mac.install_folder
                .is_some_and(|folder| folder.ends_with("Applications"))
        );
        let linux = world(Os::Linux, "1.1.0", b"x", None).engine.settings();
        assert_eq!(linux.os, super::OsName::Linux);
        assert_eq!(linux.install_folder, None);
    }

    #[test]
    fn a_throttle_lets_the_first_and_the_last_line_through() {
        let mut throttle = super::Throttle { last: None };
        assert!(throttle.allows(false));
        assert!(!throttle.allows(false));
        assert!(throttle.allows(true));
    }
}
