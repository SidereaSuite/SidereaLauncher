import { describe, expect, it } from "vitest";
import { api, inTauri } from "./api";
import { createDemoBackend, demoStartupInstalls, scenarioFromSearch } from "./demo";
import { deriveTile } from "./logic/tile";
import type { Progress } from "./types";

describe("scenarioFromSearch", () => {
  it("reads the scenario from the address and falls back to the default", () => {
    expect(scenarioFromSearch("?scenario=all")).toBe("all");
    expect(scenarioFromSearch("?scenario=fresh")).toBe("fresh");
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

  it("the fresh scenario has two tiles that are not installed", async () => {
    const apps = await createDemoBackend("fresh").listApps();
    expect(apps.map((app) => deriveTile(app, undefined).kind)).toEqual(["notInstalled", "notInstalled"]);
  });

  it("the all scenario covers every state of a tile", async () => {
    const apps = await createDemoBackend("all").listApps();
    const kinds = new Set(apps.map((app) => deriveTile(app, app.id === "demo-working" ? { type: "install" } : undefined).kind));
    expect([...kinds].sort()).toEqual(["error", "iphoneOnly", "notInstalled", "updateAvailable", "upToDate", "working"].sort());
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

  it("records the time of a check, and the offline tile stays offline", async () => {
    const backend = createDemoBackend("all", 0);
    const apps = await backend.checkUpdates();
    expect(apps.filter((app) => app.checkError !== null).map((app) => app.id)).toEqual(["demo-error"]);
    expect((await backend.getSettings()).lastChecked).not.toBeNull();
  });
});
