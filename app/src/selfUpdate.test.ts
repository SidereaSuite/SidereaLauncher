import { describe, expect, it } from "vitest";
import { CHECK_INTERVAL_MS } from "./logic/updates";
import { createSelfUpdate, memoryStorage, startupCheckDelay, START_DELAY_MS, type KeyValueStore } from "./selfUpdate";
import type { UpdateOffer } from "./types";

const NOW = 1_700_000_000_000;

function memoryStore(initial: Record<string, string> = {}): KeyValueStore & { data: Record<string, string> } {
  const data = { ...initial };
  return {
    data,
    get: (key) => data[key] ?? null,
    set: (key, value) => void (data[key] = value),
  };
}

interface Calls {
  checks: number;
  downloads: number;
  installs: number;
  relaunches: number;
  closes: number;
}

function fakeOffer(version: string, calls: Calls, failInstall = false): UpdateOffer {
  return {
    version,
    notes: `Notes of ${version}`,
    download: async (onProgress) => {
      calls.downloads++;
      onProgress(0.5);
    },
    install: async () => {
      calls.installs++;
      if (failInstall) throw new Error("disk full");
    },
    close: () => void calls.closes++,
  };
}

/** A self-update with fake plugin calls; `offered` is what the release feed has. */
function setup(
  options: { offered?: string | null; supported?: boolean; store?: Record<string, string>; now?: number; failCheck?: boolean; failInstall?: boolean; failSupported?: boolean } = {},
) {
  const calls: Calls = { checks: 0, downloads: 0, installs: 0, relaunches: 0, closes: 0 };
  const storage = memoryStore(options.store);
  const updater = createSelfUpdate({
    check: async () => {
      calls.checks++;
      // What the plugin does when the release feed is not there: a 404, or no connection.
      if (options.failCheck) throw new Error("Request failed with status code 404");
      return options.offered ? fakeOffer(options.offered, calls, options.failInstall) : null;
    },
    relaunch: async () => void calls.relaunches++,
    installSupported: async () => {
      // What the command does when it is missing or refused (a capability that was dropped by mistake).
      if (options.failSupported) throw new Error("command update_install_supported not allowed");
      return options.supported ?? true;
    },
    now: () => options.now ?? NOW,
    storage,
  });
  return { updater, calls, storage };
}

describe("the check at the start", () => {
  it("looks for an update, remembers the time and shows what it finds", async () => {
    const { updater, calls, storage } = setup({ offered: "0.2.0" });
    await updater.startCheck(true);
    expect(calls.checks).toBe(1);
    expect(storage.data["launcher-update-last-check"]).toBe(String(NOW));
    expect(updater.state.update).toEqual({ version: "0.2.0", notes: "Notes of 0.2.0", canInstall: true });
  });

  it("does not look again within a day", async () => {
    const { updater, calls } = setup({ offered: "0.2.0", store: { "launcher-update-last-check": String(NOW - CHECK_INTERVAL_MS / 2) } });
    await updater.startCheck(true);
    expect(calls.checks).toBe(0);
    expect(updater.state.update).toBeNull();
  });

  it("does not look at all when the check at start is switched off", async () => {
    const { updater, calls } = setup({ offered: "0.2.0" });
    await updater.startCheck(false);
    expect(calls.checks).toBe(0);
    expect(updater.state.update).toBeNull();
  });

  it("stays silent when nothing is new", async () => {
    const { updater } = setup({ offered: null });
    await updater.startCheck(true);
    expect(updater.state.note).toBeNull();
    expect(updater.state.update).toBeNull();
  });

  it("stays silent when the release feed cannot be fetched", async () => {
    const { updater, calls } = setup({ failCheck: true });
    await updater.startCheck(true);
    expect(calls.checks).toBe(1);
    expect(updater.state.note).toBeNull();
    expect(updater.state.update).toBeNull();
    expect(updater.state.error).toBeNull();
    expect(updater.state.checking).toBe(false);
  });

  it("counts a failed attempt as the day's check, so a computer without a connection does not ask at every start", async () => {
    const { updater, storage } = setup({ failCheck: true });
    await updater.startCheck(true);
    expect(storage.data["launcher-update-last-check"]).toBe(String(NOW));
  });

  it("stays silent about a skipped version", async () => {
    const { updater } = setup({ offered: "0.2.0", store: { "launcher-update-skipped": "0.2.0" } });
    await updater.startCheck(true);
    expect(updater.state.update).toBeNull();
  });

  it("shows a version newer than the skipped one", async () => {
    const { updater } = setup({ offered: "0.2.1", store: { "launcher-update-skipped": "0.2.0" } });
    await updater.startCheck(true);
    expect(updater.state.update?.version).toBe("0.2.1");
  });
});

describe("Check for launcher updates", () => {
  it("checks at once, even right after another check, and says when the launcher is up to date", async () => {
    const { updater, calls } = setup({ offered: null, store: { "launcher-update-last-check": String(NOW - 1000) } });
    await updater.checkNow();
    expect(calls.checks).toBe(1);
    expect(updater.state.note).toBe("upToDate");
  });

  it("shows the skipped version again", async () => {
    const { updater } = setup({ offered: "0.2.0", store: { "launcher-update-skipped": "0.2.0" } });
    await updater.checkNow();
    expect(updater.state.update?.version).toBe("0.2.0");
    expect(updater.state.note).toBeNull();
  });

  it("says that no update information could be fetched when the release feed is not there", async () => {
    const { updater } = setup({ failCheck: true });
    await updater.checkNow();
    expect(updater.state.note).toBe("failed");
    expect(updater.state.update).toBeNull();
    expect(updater.state.checking).toBe(false);
  });

  it("forgets the answer of the last check when it starts the next one", async () => {
    const { updater } = setup({ failCheck: true });
    await updater.checkNow();
    const pending = updater.checkNow();
    expect(updater.state.note).toBeNull();
    await pending;
    expect(updater.state.note).toBe("failed");
  });

  it("starts no second check while one runs", async () => {
    const { updater, calls } = setup({ offered: null });
    await Promise.all([updater.checkNow(), updater.checkNow()]);
    expect(calls.checks).toBe(1);
  });

  it("can drop its note, so the settings do not show an old answer", async () => {
    const { updater } = setup({ offered: null });
    await updater.checkNow();
    updater.clearNote();
    expect(updater.state.note).toBeNull();
  });
});

describe("a version found although the installation cannot be asked", () => {
  it("is still offered, as one that cannot install itself, and is no failed fetch", async () => {
    const { updater } = setup({ offered: "0.2.0", failSupported: true });
    await updater.checkNow();
    expect(updater.state.update).toEqual({ version: "0.2.0", notes: "Notes of 0.2.0", canInstall: false });
    expect(updater.state.note).toBeNull();
  });
});

describe("the dialog", () => {
  it("closes on Later and asks again the next day, not for this version only", async () => {
    const { updater, storage } = setup({ offered: "0.2.0" });
    await updater.startCheck(true);
    updater.later();
    expect(updater.state.update).toBeNull();
    expect(storage.data["launcher-update-skipped"]).toBeUndefined();
  });

  it("lets go of the update when the dialog closes, on Later and on Skip This Version", async () => {
    const later = setup({ offered: "0.2.0" });
    await later.updater.startCheck(true);
    later.updater.later();
    expect(later.calls.closes).toBe(1);
    const skip = setup({ offered: "0.2.0" });
    await skip.updater.startCheck(true);
    skip.updater.skip();
    expect(skip.calls.closes).toBe(1);
  });

  it("lets go of the update it replaces when a newer check finds one again", async () => {
    const { updater, calls } = setup({ offered: "0.2.0" });
    await updater.checkNow();
    await updater.checkNow();
    expect(calls.closes).toBe(1);
  });

  it("stores the version on Skip This Version and closes", async () => {
    const { updater, storage } = setup({ offered: "0.2.0" });
    await updater.startCheck(true);
    updater.skip();
    expect(updater.state.update).toBeNull();
    expect(storage.data["launcher-update-skipped"]).toBe("0.2.0");
  });

  it("marks an installation that cannot update itself", async () => {
    const { updater } = setup({ offered: "0.2.0", supported: false });
    await updater.checkNow();
    expect(updater.state.update?.canInstall).toBe(false);
  });
});

describe("Install and Restart", () => {
  it("downloads, installs and restarts", async () => {
    const { updater, calls } = setup({ offered: "0.2.0" });
    await updater.checkNow();
    await updater.install();
    expect([calls.downloads, calls.installs, calls.relaunches]).toEqual([1, 1, 1]);
    expect(updater.state.progress).toBe(0.5);
  });

  it("does nothing for an installation that cannot update itself", async () => {
    const { updater, calls } = setup({ offered: "0.2.0", supported: false });
    await updater.checkNow();
    await updater.install();
    expect([calls.downloads, calls.installs, calls.relaunches]).toEqual([0, 0, 0]);
    expect(updater.state.installing).toBe(false);
  });

  it("does nothing without a new version", async () => {
    const { updater, calls } = setup({ offered: null });
    await updater.install();
    expect([calls.downloads, calls.relaunches]).toEqual([0, 0]);
    expect(updater.state.error).toBeNull();
  });

  it("does nothing while an app is being installed or removed", async () => {
    const { updater, calls } = setup({ offered: "0.2.0" });
    await updater.checkNow();
    await updater.install(true);
    expect([calls.downloads, calls.installs, calls.relaunches]).toEqual([0, 0, 0]);
    expect(updater.state.installing).toBe(false);
  });

  it("shows a failure in the dialog and lets the user try again", async () => {
    const { updater, calls } = setup({ offered: "0.2.0", failInstall: true });
    await updater.checkNow();
    await updater.install();
    expect(updater.state.error).toBe("disk full");
    expect(updater.state.installing).toBe(false);
    expect(calls.relaunches).toBe(0);
  });

  it("forgets the failure when it tries again", async () => {
    const { updater } = setup({ offered: "0.2.0", failInstall: true });
    await updater.checkNow();
    await updater.install();
    const again = updater.install();
    expect(updater.state.error).toBeNull();
    await again;
  });

  it("does not close the dialog while it installs", async () => {
    const { updater } = setup({ offered: "0.2.0" });
    await updater.checkNow();
    const installing = updater.install();
    updater.later();
    updater.skip();
    expect(updater.state.update?.version).toBe("0.2.0");
    await installing;
  });
});

describe("startupCheckDelay", () => {
  it("looks a little after the start in an installed release", () => {
    expect(startupCheckDelay(true, false, false)).toBe(START_DELAY_MS);
  });

  it("does not look in a development build, which is no installation", () => {
    expect(startupCheckDelay(true, true, false)).toBeNull();
    expect(startupCheckDelay(true, true, true)).toBeNull();
  });

  it("does not look in a plain browser, except in the demo scenarios made for it", () => {
    expect(startupCheckDelay(false, false, false)).toBeNull();
    expect(startupCheckDelay(false, true, false)).toBeNull();
    expect(startupCheckDelay(false, true, true)).toBeGreaterThan(0);
  });
});

describe("memoryStorage", () => {
  it("keeps what is written for the length of the page and has nothing at first", () => {
    const store = memoryStorage();
    expect(store.get("a")).toBeNull();
    store.set("a", "1");
    expect(store.get("a")).toBe("1");
    expect(memoryStorage().get("a")).toBeNull();
  });
});
