// The demo backend: what `api.ts` uses when the page runs outside Tauri (a plain browser on the Vite port). It serves fixture apps in
// every state the tiles have, and simulates installing, so the interface can be looked at and screenshotted without the shell.
// Pick a scenario with `?scenario=` in the address: `default` (Show with an update, Planets current), `fresh` (nothing installed, the
// launcher current), `all` (every tile state, among them a desktop app that is coming soon), `update` (the dialog of a new launcher opens by
// itself) or `update-deb` (the same for an installation that cannot update itself). Documented in docs/ipc.md.

import type { AppInfo, Backend, Progress, Settings } from "./types";

export type Scenario = "default" | "fresh" | "all" | "update" | "update-deb";

export function scenarioFromSearch(search: string): Scenario {
  const value = new URLSearchParams(search).get("scenario");
  return value === "fresh" || value === "all" || value === "update" || value === "update-deb" ? value : "default";
}

const NOTES = {
  en: "- The window has a new look.\n- **Fixed:** the file name no longer has a gap in the middle.\n- See the [release page](https://github.com/SidereaSuite/SidereaShow/releases).",
  de: "- Das Fenster hat ein neues Aussehen.\n- **Behoben:** der Dateiname hat keine Lücke mehr in der Mitte.\n- Siehe die [Release-Seite](https://github.com/SidereaSuite/SidereaShow/releases).",
};

const LAUNCHER_VERSION = "0.2.0";
const LAUNCHER_NOTES =
  "### English\n\n- The shelf remembers the filter you chose.\n- **Fixed:** the check for updates no longer stalls on a slow connection.\n- See the [release page](https://github.com/SidereaSuite/SidereaLauncher/releases).\n\n" +
  "### Deutsch\n\n- Das Regal merkt sich den gewählten Filter.\n- **Behoben:** die Suche nach Updates hängt bei langsamer Verbindung nicht mehr.\n- Siehe die [Release-Seite](https://github.com/SidereaSuite/SidereaLauncher/releases).";

/** Set in the session when the demo has "restarted", so the reloaded page is up to date. */
const UPDATED_KEY = "siderea-launcher-demo-updated";

function app(id: string, name: string, en: string, de: string, overrides: Partial<AppInfo> = {}): AppInfo {
  return {
    id,
    name,
    description: { en, de },
    kind: "desktop",
    platforms: ["macos", "windows", "linux"],
    supportedHere: true,
    homepage: `https://github.com/SidereaSuite/${name.replace(" ", "")}`,
    releasesUrl: `https://github.com/SidereaSuite/${name.replace(" ", "")}/releases`,
    storeUrl: null,
    installed: null,
    available: { version: "1.1.0", pubDate: "2026-12-04T12:15:17Z", notes: NOTES, installable: true },
    checkError: null,
    updateAvailable: false,
    comingSoon: false,
    ...overrides,
  };
}

const installed = (version: string): AppInfo["installed"] => ({
  version,
  location: `/Applications/Demo.app`,
  managedBySystem: false,
});

function fixtures(scenario: Scenario): AppInfo[] {
  const show = app("show", "Siderea Show", "View FITS and XISF images with histogram and header.", "FITS- und XISF-Bilder ansehen, mit Histogramm und Header.");
  const planets = app(
    "planets",
    "Siderea Planets",
    "Align, stack and sharpen planetary and lunar videos.",
    "Planeten- und Mondvideos ausrichten, stapeln und schärfen.",
    { available: { version: "1.6.0", pubDate: "2026-12-04T12:15:17Z", notes: NOTES, installable: true } },
  );
  const stack = app("stack", "Siderea Stack", "Stack, stretch and export deep-sky images.", "Deep-Sky-Aufnahmen stapeln, strecken und exportieren.", {
    available: { version: "1.0.1", pubDate: "2026-12-24T10:50:28Z", notes: NOTES, installable: true },
  });
  if (scenario === "fresh") return [show, planets, stack];
  if (scenario === "default" || scenario === "update" || scenario === "update-deb") {
    return [{ ...show, installed: installed("1.0.0"), updateAvailable: true }, { ...planets, installed: installed("1.6.0") }];
  }
  return [
    { ...show, installed: installed("1.0.0"), updateAvailable: true },
    { ...planets, installed: installed("1.6.0") },
    stack,
    // A desktop app that is shown but not released yet: no feed, so nothing is available.
    app("demo-soon", "Siderea Lab", "A tile that is coming soon.", "Eine Kachel, die demnächst kommt.", {
      available: null,
      comingSoon: true,
    }),
    app("demo-new", "Siderea Guide", "A tile that is not installed.", "Eine Kachel, die nicht installiert ist."),
    app("demo-working", "Siderea Atlas", "A tile while it installs.", "Eine Kachel während der Installation.", {
      installed: installed("0.9.0"),
      updateAvailable: true,
    }),
    app("demo-error", "Siderea Offline", "A tile whose check failed.", "Eine Kachel, deren Prüfung fehlschlug.", {
      available: null,
      checkError: { code: "network", detail: "demo" },
    }),
    // An iPhone app that is not out yet, as in the catalogue: listed on every system, with no feed.
    app("search", "Siderea Search", "Find objects in the night sky.", "Objekte am Nachthimmel finden.", {
      kind: "ios",
      platforms: ["iphone"],
      supportedHere: false,
      available: null,
      comingSoon: true,
    }),
  ];
}

/** Ids the demo installs by itself when the page opens, so a tile is caught while it works. */
export function demoStartupInstalls(scenario: Scenario): string[] {
  return scenario === "all" ? ["demo-working"] : [];
}

/** The scenarios in which the demo looks for a new launcher by itself when the page opens, so the dialog can be looked at. */
export function demoStartupSelfCheck(scenario: Scenario): boolean {
  return scenario === "update" || scenario === "update-deb";
}

const wait = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

export function createDemoBackend(scenario: Scenario, speed = 1): Backend {
  let apps = fixtures(scenario);
  let updated = (() => {
    try {
      return typeof sessionStorage !== "undefined" && sessionStorage.getItem(UPDATED_KEY) === "yes";
    } catch {
      return false;
    }
  })();
  let settings: Settings = { os: "macos", installFolder: "/Applications", autoCheck: true, lastChecked: null };
  const listeners = new Set<(progress: Progress) => void>();
  const cancelled = new Set<string>();
  const emit = (progress: Progress): void => listeners.forEach((listener) => listener(progress));
  const replace = (next: AppInfo): AppInfo => {
    apps = apps.map((candidate) => (candidate.id === next.id ? next : candidate));
    return next;
  };
  const find = (id: string): AppInfo => {
    const found = apps.find((candidate) => candidate.id === id);
    if (!found) throw { code: "unknownApp", detail: id };
    return found;
  };

  return {
    listApps: async () => apps,
    checkUpdates: async () => {
      await wait(700 * speed);
      settings = { ...settings, lastChecked: Math.floor(Date.now() / 1000) };
      // The tile of the `all` scenario that shows a failed check stays offline however often it is checked.
      apps = apps.map((candidate) =>
        candidate.checkError && candidate.id !== "demo-error" ? { ...candidate, checkError: null, available: candidate.available ?? { version: "1.0.0", pubDate: null, notes: NOTES, installable: true } } : candidate,
      );
      return apps;
    },
    installApp: async (id) => {
      const target = find(id);
      cancelled.delete(id);
      const total = 24_000_000;
      for (let step = 0; step <= 10; step++) {
        if (cancelled.has(id)) throw { code: "cancelled", detail: "" };
        emit({ id, phase: "downloading", received: (total / 10) * step, total });
        // A tile of the `all` scenario stops at 40 % until it is cancelled, so it can be looked at.
        if (id === "demo-working" && step === 4) {
          while (!cancelled.has(id)) await wait(100);
          throw { code: "cancelled", detail: "" };
        }
        await wait(250 * speed);
      }
      emit({ id, phase: "verifying", received: 0, total: null });
      await wait(400 * speed);
      emit({ id, phase: "installing", received: 0, total: null });
      await wait(600 * speed);
      return replace({
        ...target,
        installed: installed(target.available?.version ?? "1.0.0"),
        updateAvailable: false,
      });
    },
    cancelInstall: async (id) => {
      cancelled.add(id);
    },
    openApp: async () => {},
    uninstallApp: async (id) => {
      await wait(500 * speed);
      return replace({ ...find(id), installed: null, updateAvailable: false });
    },
    getSettings: async () => settings,
    setAutoCheck: async (autoCheck) => {
      settings = { ...settings, autoCheck };
      return settings;
    },
    onProgress: async (handler) => {
      listeners.add(handler);
      return () => listeners.delete(handler);
    },
    openUrl: async (url) => {
      window.open(url, "_blank", "noopener");
    },
    checkSelfUpdate: async () => {
      await wait(500 * speed);
      // The `fresh` scenario is the one where the launcher is current, so a manual check can be seen to answer "up to date".
      if (scenario === "fresh" || updated) return null;
      return {
        version: LAUNCHER_VERSION,
        notes: LAUNCHER_NOTES,
        download: async (onProgress) => {
          for (let step = 0; step <= 10; step++) {
            onProgress(step / 10);
            await wait(200 * speed);
          }
        },
        install: async () => {
          await wait(400 * speed);
        },
        close: () => {},
      };
    },
    selfUpdateSupported: async () => scenario !== "update-deb",
    relaunch: async () => {
      // A restart in the demo is a reload of the page; the page then remembers that it has the new version.
      updated = true;
      try {
        sessionStorage.setItem(UPDATED_KEY, "yes");
      } catch {
        // No storage (a test, a blocked page): the flag in memory is enough until the reload.
      }
      if (typeof window !== "undefined" && typeof window.location?.reload === "function") window.location.reload();
    },
  };
}
