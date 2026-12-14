// The flow of the launcher's self-update: the check at the start and from the settings dialog, the dialog with its three answers,
// Install and Restart. Everything the Tauri plugins, the clock and the storage do comes in through `SelfUpdateDeps`, so the flow is a
// unit test (selfUpdate.test.ts) and App.vue only supplies the real calls. The rules themselves are in logic/updates.ts.

import { reactive } from "vue";
import { checkOutcome, installBlock, shouldCheckAtStart, type CheckMode } from "./logic/updates";
import type { UpdateOffer } from "./types";

const KEY_LAST_CHECK = "launcher-update-last-check";
const KEY_SKIPPED = "launcher-update-skipped";

/** Waits this long after the start before the automatic check, so it does not compete with the window coming up. */
export const START_DELAY_MS = 5000;
const DEMO_START_DELAY_MS = 600;

/**
 * When the check at the start runs, in milliseconds after the window opened; null = not at all. Only an installed release looks for an
 * update: a development build (`pnpm tauri dev`) is no installed release and would offer to replace a binary that is not inside an
 * app bundle, and a plain browser has no updater. The demo looks by itself only in the scenarios made for it (`demoStartupSelfCheck`).
 */
export function startupCheckDelay(inTauri: boolean, development: boolean, demoStartup: boolean): number | null {
  if (inTauri) return development ? null : START_DELAY_MS;
  return demoStartup ? DEMO_START_DELAY_MS : null;
}

/** localStorage of the webview; where it is blocked every read says "nothing stored" and a write is dropped. */
export const browserStorage: KeyValueStore = {
  get: (key) => {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  },
  set: (key, value) => {
    try {
      localStorage.setItem(key, value);
    } catch {
      // Storage can be blocked; the choice is then forgotten at the next start.
    }
  },
};

/** A store that forgets everything at the next load: the demo uses it, so every page load can look for the new launcher again. */
export function memoryStorage(): KeyValueStore {
  const data = new Map<string, string>();
  return { get: (key) => data.get(key) ?? null, set: (key, value) => void data.set(key, value) };
}

export interface KeyValueStore {
  get(key: string): string | null;
  set(key: string, value: string): void;
}

export interface SelfUpdateDeps {
  /** Asks the release feed; null when this version is the newest. Rejects when the feed cannot be reached. */
  check(): Promise<UpdateOffer | null>;
  relaunch(): Promise<void>;
  /** Whether this installation can replace itself (false for a Linux .deb and for a development build). */
  installSupported(): Promise<boolean>;
  now(): number;
  storage: KeyValueStore;
}

/** What a manual check tells besides the dialog: the launcher is up to date, or no information could be fetched. */
export type UpdateNote = "upToDate" | "failed";

const errorMessage = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/** Lets go of an update; a failure to do so is of no interest to anyone. */
function release(update: UpdateOffer | null): void {
  if (update) void Promise.resolve(update.close()).catch(() => undefined);
}

export function createSelfUpdate(deps: SelfUpdateDeps) {
  const state = reactive({
    checking: false,
    installing: false,
    progress: null as number | null,
    /** The update the dialog shows; null = no dialog. */
    update: null as { version: string; notes: string; canInstall: boolean } | null,
    /** The technical text of the last failed install (the dialog puts its own words around it). */
    error: null as string | null,
    /** The answer of the last manual check, unless it opened the dialog. An automatic check never sets it. */
    note: null as UpdateNote | null,
  });
  let pending: UpdateOffer | null = null;

  const lastCheck = (): number | null => {
    const stored = deps.storage.get(KEY_LAST_CHECK);
    return stored !== null && Number.isFinite(Number(stored)) ? Number(stored) : null;
  };

  async function check(mode: CheckMode): Promise<void> {
    if (state.checking || state.installing) return;
    state.checking = true;
    if (mode === "manual") state.note = null;
    // The attempt counts as the day's check, so a computer without a connection does not ask at every start.
    deps.storage.set(KEY_LAST_CHECK, String(deps.now()));
    try {
      const found = await deps.check();
      const outcome = checkOutcome(mode, found?.version ?? null, deps.storage.get(KEY_SKIPPED));
      if (outcome === "upToDate") state.note = "upToDate";
      if (outcome === "show" && found) {
        release(pending);
        pending = found;
        state.error = null;
        state.progress = null;
        // A refused or missing command must not hide the version: it is then offered as one the launcher cannot install itself.
        const canInstall = await deps.installSupported().catch(() => false);
        state.update = { version: found.version, notes: found.notes, canInstall };
      } else {
        release(found);
      }
    } catch {
      // An automatic check that fails is not worth a word; a manual one says so.
      if (mode === "manual") state.note = "failed";
    } finally {
      state.checking = false;
    }
  }

  return {
    state,
    /** The check at the start of the launcher: only when the switch for it is on and a day has passed. */
    startCheck: async (enabled: boolean): Promise<void> => {
      if (shouldCheckAtStart(enabled, lastCheck(), deps.now())) await check("automatic");
    },
    /** Check for launcher updates: always asks at once. */
    checkNow: (): Promise<void> => check("manual"),
    /** Install and Restart. `busy`: an app is being installed or removed, which the restart would cut off. */
    install: async (busy = false): Promise<void> => {
      if (!pending || !state.update || state.installing) return;
      if (installBlock(state.update.canInstall, busy) !== null) return;
      state.installing = true;
      state.error = null;
      try {
        await pending.download((fraction) => (state.progress = fraction));
        await pending.install();
        await deps.relaunch();
      } catch (error) {
        state.error = errorMessage(error);
        state.installing = false;
      }
    },
    /** Later: closes the dialog; the next check at the start offers the version again. */
    later: (): void => {
      if (state.installing) return;
      release(pending);
      pending = null;
      state.update = null;
    },
    /** Skip This Version: checks at the start keep quiet about it and older ones; a newer version is reported. */
    skip: (): void => {
      if (state.installing || !state.update) return;
      deps.storage.set(KEY_SKIPPED, state.update.version);
      release(pending);
      pending = null;
      state.update = null;
    },
    clearNote: (): void => {
      state.note = null;
    },
  };
}
