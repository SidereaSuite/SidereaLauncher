import { describe, expect, it } from "vitest";
import { createLauncher } from "./launcher";
import type { AppInfo, Backend, Progress, Settings } from "./types";

function app(id: string, overrides: Partial<AppInfo> = {}): AppInfo {
  return {
    id,
    name: id,
    description: { en: "", de: "" },
    kind: "desktop",
    platforms: ["macos"],
    supportedHere: true,
    homepage: "",
    releasesUrl: "",
    storeUrl: null,
    installed: null,
    available: null,
    checkError: null,
    updateAvailable: false,
    comingSoon: false,
    ...overrides,
  };
}

const settings: Settings = { os: "macos", installFolder: "/Applications", autoCheck: true, lastChecked: null };

/** A backend that answers from memory; each method can be replaced per test. */
function backend(overrides: Partial<Backend> = {}): Backend & { emit: (p: Progress) => void } {
  let handler: (p: Progress) => void = () => {};
  return {
    listApps: async () => [app("show"), app("planets")],
    checkUpdates: async () => [app("show", { updateAvailable: true }), app("planets")],
    installApp: async (id) => app(id, { installed: { version: "1.1.0", location: "/x", managedBySystem: false } }),
    cancelInstall: async () => {},
    openApp: async () => {},
    uninstallApp: async (id) => app(id),
    getSettings: async () => settings,
    setAutoCheck: async (autoCheck) => ({ ...settings, autoCheck }),
    onProgress: async (next) => {
      handler = next;
      return () => {};
    },
    openUrl: async () => {},
    checkSelfUpdate: async () => null,
    selfUpdateSupported: async () => true,
    relaunch: async () => {},
    ...overrides,
    emit: (progress) => handler(progress),
  };
}

describe("start", () => {
  it("lists the apps and then checks for updates when the setting is on", async () => {
    const launcher = createLauncher(backend());
    await launcher.start();
    expect(launcher.apps.value.find((a) => a.id === "show")?.updateAvailable).toBe(true);
  });

  it("only lists the apps when the check at start is off", async () => {
    const launcher = createLauncher(backend({ getSettings: async () => ({ ...settings, autoCheck: false }) }));
    await launcher.start();
    expect(launcher.apps.value.map((a) => a.id)).toEqual(["show", "planets"]);
    expect(launcher.apps.value[0].updateAvailable).toBe(false);
  });

  it("remembers that the shell did not answer", async () => {
    const launcher = createLauncher(backend({ listApps: async () => Promise.reject({ code: "io", detail: "x" }) }));
    await launcher.start();
    expect(launcher.loadError.value?.code).toBe("io");
    expect(launcher.apps.value).toEqual([]);
  });
});

describe("check", () => {
  it("is on while it runs and ignores a second click meanwhile", async () => {
    let calls = 0;
    let release: () => void = () => {};
    const launcher = createLauncher(
      backend({
        checkUpdates: () => {
          calls++;
          return new Promise((resolve) => {
            release = () => resolve([app("show")]);
          });
        },
      }),
    );
    const first = launcher.check();
    expect(launcher.checking.value).toBe(true);
    await launcher.check();
    expect(calls).toBe(1);
    release();
    await first;
    expect(launcher.checking.value).toBe(false);
  });

  it("takes the new settings, with the time of the check", async () => {
    const launcher = createLauncher(backend({ getSettings: async () => ({ ...settings, lastChecked: 1_765_714_320 }) }));
    await launcher.check();
    expect(launcher.settings.value?.lastChecked).toBe(1_765_714_320);
  });
});

describe("install", () => {
  it("shows the progress of the shell on the app, and is done with the answer of the shell", async () => {
    let finish: () => void = () => {};
    const b = backend({
      installApp: (id) =>
        new Promise((resolve) => {
          finish = () => resolve(app(id, { installed: { version: "1.1.0", location: "/x", managedBySystem: false } }));
        }),
    });
    const launcher = createLauncher(b);
    await launcher.start();
    const running = launcher.install("show");
    expect(launcher.operations.show).toEqual({ type: "install" });
    b.emit({ id: "show", phase: "downloading", received: 5, total: 10 });
    expect(launcher.operations.show.progress?.received).toBe(5);
    finish();
    await running;
    expect(launcher.operations.show).toBeUndefined();
    expect(launcher.apps.value.find((a) => a.id === "show")?.installed?.version).toBe("1.1.0");
  });

  it("keeps the failure on the app so the tile can say what went wrong", async () => {
    const launcher = createLauncher(backend({ installApp: async () => Promise.reject({ code: "signature", detail: "bad" }) }));
    await launcher.start();
    await launcher.install("show");
    expect(launcher.operations.show).toEqual({ type: "install", failed: { code: "signature", detail: "bad" } });
  });

  it("treats a cancelled download as no failure", async () => {
    const launcher = createLauncher(backend({ installApp: async () => Promise.reject({ code: "cancelled", detail: "" }) }));
    await launcher.start();
    await launcher.install("show");
    expect(launcher.operations.show).toBeUndefined();
  });

  it("does not start a second installation of the same app", async () => {
    let calls = 0;
    const launcher = createLauncher(
      backend({
        installApp: (id) => {
          calls++;
          return new Promise(() => void id);
        },
      }),
    );
    void launcher.install("show");
    await launcher.install("show");
    expect(calls).toBe(1);
  });

  it("retries the failed action once and clears the failure first", async () => {
    let attempts = 0;
    const launcher = createLauncher(
      backend({
        installApp: async (id) => {
          attempts++;
          if (attempts === 1) throw { code: "network", detail: "" };
          return app(id, { installed: { version: "1.1.0", location: "/x", managedBySystem: false } });
        },
      }),
    );
    await launcher.start();
    await launcher.install("show");
    expect(launcher.operations.show.failed?.code).toBe("network");
    await launcher.retry("show", "install");
    expect(launcher.operations.show).toBeUndefined();
    expect(attempts).toBe(2);
  });

  it("clears the failure of an action when a check succeeds", async () => {
    const launcher = createLauncher(backend({ installApp: async () => Promise.reject({ code: "network", detail: "" }) }));
    await launcher.start();
    await launcher.install("show");
    await launcher.check();
    expect(launcher.operations.show).toBeUndefined();
  });
});

describe("open, uninstall and settings", () => {
  it("shows why an app could not be opened", async () => {
    const launcher = createLauncher(backend({ openApp: async () => Promise.reject({ code: "notInstalled", detail: "" }) }));
    await launcher.open("show");
    expect(launcher.operations.show).toEqual({ type: "open", failed: { code: "notInstalled", detail: "" } });
  });

  it("takes the app the shell returns after an uninstall", async () => {
    const launcher = createLauncher(backend());
    await launcher.start();
    await launcher.uninstall("show");
    expect(launcher.apps.value.find((a) => a.id === "show")?.installed).toBeNull();
    expect(launcher.operations.show).toBeUndefined();
  });

  it("passes the setting on and keeps the answer", async () => {
    const launcher = createLauncher(backend());
    await launcher.setAutoCheck(false);
    expect(launcher.settings.value?.autoCheck).toBe(false);
  });
});
