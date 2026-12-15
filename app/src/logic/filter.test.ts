import { describe, expect, it } from "vitest";
import type { AppInfo } from "../types";
import { appsForThisSystem, countApps, filterApps } from "./filter";

function app(id: string, installed: boolean, updateAvailable: boolean, comingSoon = false): AppInfo {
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
    installed: installed ? { version: "1.0.0", location: "/x", managedBySystem: false } : null,
    available: null,
    checkError: null,
    updateAvailable,
    comingSoon,
  };
}

const apps = [app("a", true, true), app("b", true, false), app("c", false, false)];

describe("appsForThisSystem", () => {
  it("drops the apps that do not run on this system", () => {
    const elsewhere = { ...app("phone", false, false), supportedHere: false };
    expect(appsForThisSystem([...apps, elsewhere]).map((a) => a.id)).toEqual(["a", "b", "c"]);
  });

  it("keeps an iPhone app on every system: its tile says that it is for the iPhone only", () => {
    const phone = { ...app("search", false, false, true), kind: "ios" as const, platforms: ["iphone" as const], supportedHere: false };
    expect(appsForThisSystem([...apps, phone]).map((a) => a.id)).toEqual(["a", "b", "c", "search"]);
  });
});

describe("filterApps", () => {
  it("keeps all apps for All", () => {
    expect(filterApps(apps, "all").map((a) => a.id)).toEqual(["a", "b", "c"]);
  });

  it("keeps the installed ones for Installed", () => {
    expect(filterApps(apps, "installed").map((a) => a.id)).toEqual(["a", "b"]);
  });

  it("keeps the ones with an update for Updates", () => {
    expect(filterApps(apps, "updates").map((a) => a.id)).toEqual(["a"]);
  });

  it("does not change the list it is given", () => {
    const copy = [...apps];
    filterApps(apps, "all").reverse();
    expect(apps).toEqual(copy);
  });
});

describe("an app that is coming soon", () => {
  const soon = app("stack", false, false, true);
  const withSoon = [...apps, soon];

  it("is part of All", () => {
    expect(filterApps(withSoon, "all").map((a) => a.id)).toEqual(["a", "b", "c", "stack"]);
  });

  it("is part of Installed only when it is installed", () => {
    expect(filterApps(withSoon, "installed").map((a) => a.id)).toEqual(["a", "b"]);
    const installedSoon = app("stack", true, false, true);
    expect(filterApps([...apps, installedSoon], "installed").map((a) => a.id)).toEqual(["a", "b", "stack"]);
  });

  it("is never part of Updates", () => {
    expect(filterApps(withSoon, "updates").map((a) => a.id)).toEqual(["a"]);
    expect(filterApps([app("stack", true, true, true)], "updates")).toEqual([]);
  });

  it("is counted as a tool shown, never as an update", () => {
    expect(countApps(withSoon)).toEqual({ apps: 4, installed: 2, updates: 1 });
    expect(countApps([app("stack", true, true, true)])).toEqual({ apps: 1, installed: 1, updates: 0 });
  });

  it("is still dropped on a system it is not built for", () => {
    const elsewhere = { ...soon, supportedHere: false };
    expect(appsForThisSystem([...apps, elsewhere]).map((a) => a.id)).toEqual(["a", "b", "c"]);
  });
});

describe("countApps", () => {
  it("counts apps, installed apps and updates", () => {
    expect(countApps(apps)).toEqual({ apps: 3, installed: 2, updates: 1 });
    expect(countApps([])).toEqual({ apps: 0, installed: 0, updates: 0 });
  });
});
