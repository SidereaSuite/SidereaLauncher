import { describe, expect, it } from "vitest";
import type { AppInfo } from "../types";
import { appsForThisSystem, countApps, filterApps } from "./filter";

function app(id: string, installed: boolean, updateAvailable: boolean): AppInfo {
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
  };
}

const apps = [app("a", true, true), app("b", true, false), app("c", false, false)];

describe("appsForThisSystem", () => {
  it("drops the apps that do not run on this system", () => {
    const elsewhere = { ...app("phone", false, false), supportedHere: false };
    expect(appsForThisSystem([...apps, elsewhere]).map((a) => a.id)).toEqual(["a", "b", "c"]);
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

describe("countApps", () => {
  it("counts apps, installed apps and updates", () => {
    expect(countApps(apps)).toEqual({ apps: 3, installed: 2, updates: 1 });
    expect(countApps([])).toEqual({ apps: 0, installed: 0, updates: 0 });
  });
});
