//! The Tauri shell of Siderea Launcher: thin commands over [`launcher_core::Engine`], which holds all logic. A command packs its
//! arguments, runs the engine on a worker thread (installing blocks for minutes) and hands the result back. Names and shapes are the
//! contract with the Vue frontend (`app/src/api.ts`), documented in `docs/ipc.md`.

mod update_commands;

use std::path::PathBuf;
use std::sync::Arc;

use launcher_core::{AppDto, Catalog, Config, Engine, ErrorDto, Services, SettingsDto};
use tauri::{AppHandle, Emitter, State};

/// The event the window listens to while an app is installed.
const PROGRESS_EVENT: &str = "install-progress";

/// Set this to a folder to run the launcher against it instead of the real application folders (`docs/ipc.md`, Sandbox).
const SANDBOX_VARIABLE: &str = "SIDEREA_LAUNCHER_SANDBOX";

struct AppState {
    engine: Arc<Engine>,
}

type CommandResult<T> = Result<T, ErrorDto>;

/// Runs a blocking engine call on the thread pool for blocking work.
async fn blocking<T, F>(state: &State<'_, AppState>, work: F) -> CommandResult<T>
where
    T: Send + 'static,
    F: FnOnce(&Engine) -> launcher_core::Result<T> + Send + 'static,
{
    let engine = state.engine.clone();
    tauri::async_runtime::spawn_blocking(move || work(&engine).map_err(|error| error.dto()))
        .await
        .map_err(|error| launcher_core::Error::Io(error.to_string()).dto())?
}

#[tauri::command]
async fn list_apps(state: State<'_, AppState>) -> CommandResult<Vec<AppDto>> {
    blocking(&state, |engine| Ok(engine.apps())).await
}

#[tauri::command]
async fn check_updates(state: State<'_, AppState>) -> CommandResult<Vec<AppDto>> {
    blocking(&state, |engine| Ok(engine.check_updates())).await
}

#[tauri::command]
async fn install_app(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CommandResult<AppDto> {
    blocking(&state, move |engine| {
        engine.install(&id, &mut |progress| {
            // A window that is gone cannot be told; the installation goes on.
            let _ = app.emit(PROGRESS_EVENT, progress);
        })
    })
    .await
}

#[tauri::command]
async fn cancel_install(state: State<'_, AppState>, id: String) -> CommandResult<()> {
    state.engine.cancel(&id);
    Ok(())
}

#[tauri::command]
async fn open_app(state: State<'_, AppState>, id: String) -> CommandResult<()> {
    blocking(&state, move |engine| engine.open(&id)).await
}

#[tauri::command]
async fn uninstall_app(state: State<'_, AppState>, id: String) -> CommandResult<AppDto> {
    blocking(&state, move |engine| engine.uninstall(&id)).await
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> CommandResult<SettingsDto> {
    Ok(state.engine.settings())
}

#[tauri::command]
async fn set_auto_check(
    state: State<'_, AppState>,
    auto_check: bool,
) -> CommandResult<SettingsDto> {
    blocking(&state, move |engine| engine.set_auto_check(auto_check)).await
}

fn config() -> Config {
    match std::env::var_os(SANDBOX_VARIABLE) {
        Some(folder) => Config::sandboxed(&PathBuf::from(folder)),
        None => Config::system().expect("Siderea Launcher runs on macOS, Windows and Linux"),
    }
}

pub fn run() {
    let engine = Arc::new(Engine::new(
        Catalog::embedded(),
        config(),
        Services::system(),
    ));
    let builder = tauri::Builder::default();
    // The updater checks GitHub Releases and installs a new launcher; the process plugin restarts it afterwards.
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());
    builder
        .plugin(tauri_plugin_opener::init())
        .manage(AppState { engine })
        .invoke_handler(tauri::generate_handler![
            list_apps,
            check_updates,
            install_app,
            cancel_install,
            open_app,
            uninstall_app,
            get_settings,
            set_auto_check,
            update_commands::update_install_supported,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Siderea Launcher");
}
