import { describe, expect, it } from "vitest";
import { api, inTauri } from "./api";
import { createDemoBackend, demoStartupInstalls, demoStartupSelfCheck, scenarioFromSearch } from "./demo";
import { deriveTile } from "./logic/tile";
import type { Progress } from "./types";

describe("scenarioFromSearch", () => {
  it("reads the scenario from the address and falls back to the default", () => {
    expect(scenarioFromSearch("?scenario=all")).toBe("all");
    expect(scenarioFromSearch("?scenario=fresh")).toBe("fresh");
    expect(scenarioFromSearch("?scenario=update")).toBe("update");
    expect(scenarioFromSearch("?scenario=update-deb")).toBe("update-deb");
    expect(scenarioFromSearch("?scenario=nonsense")).toBe("default");
    expect(scenarioFromSearch("")).toBe("default");
  });
});

describe("api outside Tauri", () => {
  it("answers from the demo backend, so the page works in a plain browser", async () => {
    expect(inTauri()).toBe(false);
    const apps = await api.listApps();
    expect(apps.map((app) => app.id)).toEqual(["show", "planets"]);
  });
});

describe("the demo scenarios", () => {
  it("the default shows two tiles: one with an update, one up to date", async () => {
    const apps = await createDemoBackend("default").listApps();
    expect(apps.map((app) => deriveTile(app, undefined).kind)).toEqual(["updateAvailable", "upToDate"]);
  });

  it("the update scenarios show the tiles of the default, so the dialog sits over a plain shelf", async () => {
    for (const scenario of ["update", "update-deb"] as const) {
      const apps = await createDemoBackend(scenario).listApps();
      expect(apps.map((app) => app.id), scenario).toEqual(["show", "planets"]);
    }
  });

  it("the fresh scenario has three tiles that are not installed", async () => {
    const apps = await createDemoBackend("fresh").listApps();
    expect(apps.map((app) => app.id)).toEqual(["show", "planets", "stack"]);
    expect(apps.map((app) => deriveTile(app, undefined).kind)).toEqual(["notInstalled", "notInstalled", "notInstalled"]);
  });

  it("the all scenario covers every state of a tile", async () => {
    const apps = await createDemoBackend("all").listApps();
    const kinds = new Set(apps.map((app) => deriveTile(app, app.id === "demo-working" ? { type: "install" } : undefined).kind));
    expect([...kinds].sort()).toEqual(["comingSoon", "error", "iphoneOnly", "notInstalled", "updateAvailable", "upToDate", "working"].sort());
  });

  it("the fresh and the all scenario offer Siderea Stack 1.0.1 to install", async () => {
    for (const scenario of ["fresh", "all"] as const) {
      const stack = (await createDemoBackend(scenario).listApps()).find((app) => app.id === "stack");
      expect(stack, scenario).toMatchObject({ name: "Siderea Stack", comingSoon: false, installed: null });
      expect(stack?.available?.version, scenario).toBe("1.0.1");
      expect(deriveTile(stack!, undefined).kind, scenario).toBe("notInstalled");
    }
  });

  it("no other scenario shows an app that is coming soon, and only a demo app and Search are in the all scenario", async () => {
    for (const scenario of ["default", "fresh", "update", "update-deb"] as const) {
      const apps = await createDemoBackend(scenario).listApps();
      expect(apps.filter((app) => app.comingSoon), scenario).toEqual([]);
    }
    const all = await createDemoBackend("all").listApps();
    expect(all.filter((app) => app.comingSoon).map((app) => app.id)).toEqual(["demo-soon", "search"]);
  });

  it("installs by itself only in the all scenario", () => {
    expect(demoStartupInstalls("all")).toEqual(["demo-working"]);
    expect(demoStartupInstalls("default")).toEqual([]);
  });
});

describe("the demo backend", () => {
  it("installs through the three phases and then reports the app as installed", async () => {
    const backend = createDemoBackend("fresh", 0);
    const phases: string[] = [];
    await backend.onProgress((progress: Progress) => {
      if (phases.at(-1) !== progress.phase) phases.push(progress.phase);
    });
    const app = await backend.installApp("show");
    expect(phases).toEqual(["downloading", "verifying", "installing"]);
    expect(app.installed?.version).toBe("1.1.0");
  });

  it("holds the demo-working tile until it is cancelled", async () => {
    const backend = createDemoBackend("all", 0);
    const seen: Progress[] = [];
    await backend.onProgress((progress) => seen.push(progress));
    const running = backend.installApp("demo-working");
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(seen.at(-1)?.received).toBeGreaterThan(0);
    await backend.cancelInstall("demo-working");
    await expect(running).rejects.toMatchObject({ code: "cancelled" });
  });

  it("keeps an app that is coming soon without a version after a check", async () => {
    const apps = await createDemoBackend("all", 0).checkUpdates();
    const soon = apps.find((app) => app.id === "demo-soon");
    expect(soon).toMatchObject({ comingSoon: true, available: null, checkError: null, updateAvailable: false });
  });

  it("records the time of a check, and the offline tile stays offline", async () => {
    const backend = createDemoBackend("all", 0);
    const apps = await backend.checkUpdates();
    expect(apps.filter((app) => app.checkError !== null).map((app) => app.id)).toEqual(["demo-error"]);
    expect((await backend.getSettings()).lastChecked).not.toBeNull();
  });
});

describe("the demo of the launcher's own update", () => {
  it("offers a new version with notes in both languages, which a manual check can show in any scenario but fresh", async () => {
    for (const scenario of ["default", "all", "update", "update-deb"] as const) {
      const offer = await createDemoBackend(scenario, 0).checkSelfUpdate();
      expect(offer?.version, scenario).toBe("0.2.0");
      expect(offer?.notes, scenario).toMatch(/### English[\s\S]*### Deutsch/);
    }
    expect(await createDemoBackend("fresh", 0).checkSelfUpdate()).toBeNull();
  });

  it("reports progress while it downloads, and installs", async () => {
    const offer = await createDemoBackend("update", 0).checkSelfUpdate();
    const seen: Array<number | null> = [];
    await offer?.download((fraction) => seen.push(fraction));
    expect(seen.length).toBeGreaterThan(2);
    expect(seen.at(-1)).toBe(1);
    await expect(offer?.install()).resolves.toBeUndefined();
  });

  it("cannot install itself only in the update-deb scenario", async () => {
    expect(await createDemoBackend("update", 0).selfUpdateSupported()).toBe(true);
    expect(await createDemoBackend("default", 0).selfUpdateSupported()).toBe(true);
    expect(await createDemoBackend("update-deb", 0).selfUpdateSupported()).toBe(false);
  });

  it("is up to date after the restart", async () => {
    const backend = createDemoBackend("update", 0);
    expect(await backend.checkSelfUpdate()).not.toBeNull();
    await backend.relaunch();
    expect(await backend.checkSelfUpdate()).toBeNull();
  });

  it("looks by itself at the start only in the two update scenarios", () => {
    expect(demoStartupSelfCheck("update")).toBe(true);
    expect(demoStartupSelfCheck("update-deb")).toBe(true);
    expect(demoStartupSelfCheck("default")).toBe(false);
    expect(demoStartupSelfCheck("all")).toBe(false);
  });
});
