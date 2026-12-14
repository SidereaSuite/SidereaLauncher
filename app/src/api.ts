// The window's one door to the shell: typed wrappers of the commands in `app/src-tauri/src/lib.rs` (docs/ipc.md). Outside Tauri, in a
// plain browser, the demo backend answers instead, so the interface can be looked at and screenshotted.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check } from "@tauri-apps/plugin-updater";
import { createDemoBackend, scenarioFromSearch } from "./demo";
import type { AppInfo, Backend, Progress, Settings, UpdateOffer } from "./types";

/** The event the shell emits while an app installs. */
export const PROGRESS_EVENT = "install-progress";

export function inTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** How long the plugin waits for the release feed; a connection that stalls (captive portal, half-open proxy) would otherwise never answer. */
const CHECK_TIMEOUT_MS = 30_000;

/**
 * The launcher's own update: the updater plugin reads the release feed named in `plugins.updater` of `src-tauri/tauri.conf.json`,
 * checks the signature of the download against the public key there and installs it. The flow around it is `selfUpdate.ts`.
 */
async function checkSelfUpdate(): Promise<UpdateOffer | null> {
  let update;
  try {
    update = await check({ timeout: CHECK_TIMEOUT_MS });
  } catch (error) {
    // The window only says that nothing could be fetched; the reason (no connection, no release yet) is for the console.
    console.warn("The check for launcher updates failed:", error);
    throw error;
  }
  if (!update) return null;
  return {
    version: update.version,
    notes: update.body ?? "",
    download: async (onProgress) => {
      let total: number | null = null;
      let received = 0;
      await update.download((event) => {
        if (event.event === "Started") total = event.data.contentLength ?? null;
        if (event.event === "Progress") received += event.data.chunkLength;
        onProgress(total ? Math.min(1, received / total) : null);
      });
    },
    install: () => update.install(),
    close: () => update.close(),
  };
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
  checkSelfUpdate,
  selfUpdateSupported: () => invoke<boolean>("update_install_supported"),
  relaunch: () => relaunch(),
};

export const scenario = inTauri() || typeof window === "undefined" ? "default" : scenarioFromSearch(window.location.search);

export const api: Backend = inTauri() ? tauriBackend : createDemoBackend(scenario);
