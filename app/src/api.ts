// The window's one door to the shell: typed wrappers of the commands in `app/src-tauri/src/lib.rs` (docs/ipc.md). Outside Tauri, in a
// plain browser, the demo backend answers instead, so the interface can be looked at and screenshotted.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { createDemoBackend, scenarioFromSearch } from "./demo";
import type { AppInfo, Backend, Progress, Settings } from "./types";

/** The event the shell emits while an app installs. */
export const PROGRESS_EVENT = "install-progress";

export function inTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const tauriBackend: Backend = {
  listApps: () => invoke<AppInfo[]>("list_apps"),
  checkUpdates: () => invoke<AppInfo[]>("check_updates"),
  installApp: (id) => invoke<AppInfo>("install_app", { id }),
  cancelInstall: (id) => invoke<void>("cancel_install", { id }),
  openApp: (id) => invoke<void>("open_app", { id }),
  uninstallApp: (id) => invoke<AppInfo>("uninstall_app", { id }),
  getSettings: () => invoke<Settings>("get_settings"),
  setAutoCheck: (autoCheck) => invoke<Settings>("set_auto_check", { autoCheck }),
  onProgress: (handler) => listen<Progress>(PROGRESS_EVENT, (event) => handler(event.payload)),
  openUrl: (url) => openUrl(url),
};

export const scenario = inTauri() || typeof window === "undefined" ? "default" : scenarioFromSearch(window.location.search);

export const api: Backend = inTauri() ? tauriBackend : createDemoBackend(scenario);
