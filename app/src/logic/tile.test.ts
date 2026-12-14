import { describe, expect, it } from "vitest";
import type { AppInfo, ErrorInfo, Progress } from "../types";
import { deriveTile, type Operation } from "./tile";

function app(overrides: Partial<AppInfo> = {}): AppInfo {
  return {
    id: "show",
    name: "Siderea Show",
    description: { en: "Viewer", de: "Betrachter" },
    kind: "desktop",
    platforms: ["macos", "windows", "linux"],
    supportedHere: true,
    homepage: "https://example.org",
    releasesUrl: "https://example.org/releases",
    storeUrl: null,
    installed: null,
    available: { version: "1.1.0", pubDate: "2026-12-04T12:00:00Z", notes: { en: "- New.", de: "- Neu." }, installable: true },
    checkError: null,
    updateAvailable: false,
    comingSoon: false,
    ...overrides,
  };
}

const installed = (version: string, managedBySystem = false): AppInfo["installed"] => ({
  version,
  location: "/Applications/Siderea Show.app",
  managedBySystem,
});

const failure: ErrorInfo = { code: "network", detail: "timed out" };
const ids = (actions: { id: string }[]): string[] => actions.map((a) => a.id);

describe("deriveTile: what the app is", () => {
  it("is not installed when nothing is installed", () => {
    const tile = deriveTile(app(), undefined);
    expect(tile.kind).toBe("notInstalled");
    expect(ids(tile.actions)).toEqual(["install"]);
    expect(ids(tile.extras)).toEqual(["whatsNew"]);
  });

  it("is up to date when installed and no update is available", () => {
    const tile = deriveTile(app({ installed: installed("1.1.0") }), undefined);
    expect(tile.kind).toBe("upToDate");
    expect(ids(tile.actions)).toEqual(["open"]);
    expect(ids(tile.extras)).toEqual(["whatsNew", "uninstall"]);
  });

  it("offers the update as the primary action, next to Open", () => {
    const tile = deriveTile(app({ installed: installed("1.0.0"), updateAvailable: true }), undefined);
    expect(tile.kind).toBe("updateAvailable");
    expect(tile.actions).toEqual([{ id: "update", primary: true }, { id: "open", primary: false }]);
  });

  it("is plainly installed before the first check", () => {
    const tile = deriveTile(app({ installed: installed("1.0.0"), available: null }), undefined);
    expect(tile.kind).toBe("installed");
    expect(ids(tile.extras)).toEqual(["uninstall"]);
  });

  it("is not available when the release has no file for this system", () => {
    const available = { ...app().available!, installable: false };
    const tile = deriveTile(app({ available }), undefined);
    expect(tile.kind).toBe("noBuild");
    expect(tile.actions).toEqual([]);
  });
});

describe("deriveTile: apps the launcher does not install", () => {
  it("shows an iPhone app as such, with no actions of the launcher", () => {
    const tile = deriveTile(app({ kind: "ios", platforms: ["iphone"], supportedHere: false, available: null }), undefined);
    expect(tile.kind).toBe("iphoneOnly");
    expect(tile.actions).toEqual([]);
  });

  it("shows a desktop app that is not built for this system", () => {
    const tile = deriveTile(app({ supportedHere: false, platforms: ["macos"] }), undefined);
    expect(tile.kind).toBe("notForSystem");
    expect(tile.actions).toEqual([]);
  });

  it("leaves a package installation to the package manager, but lets it open", () => {
    const tile = deriveTile(app({ installed: installed("1.0.0", true), updateAvailable: false }), undefined);
    expect(tile.kind).toBe("systemPackage");
    expect(ids(tile.actions)).toEqual(["open"]);
    expect(ids(tile.extras)).toEqual(["whatsNew"]);
  });
});

describe("deriveTile: an app that is coming soon", () => {
  const soon = (overrides: Partial<AppInfo> = {}): AppInfo =>
    app({ id: "stack", name: "Siderea Stack", comingSoon: true, available: null, platforms: ["macos", "windows"], ...overrides });

  it("is shown, but offers nothing when it is not installed", () => {
    const tile = deriveTile(soon(), undefined);
    expect(tile.kind).toBe("comingSoon");
    expect(tile.actions).toEqual([]);
    expect(tile.extras).toEqual([]);
  });

  it("offers Open and nothing else when it happens to be installed", () => {
    const tile = deriveTile(soon({ installed: installed("0.9.0") }), undefined);
    expect(tile.kind).toBe("comingSoon");
    expect(tile.actions).toEqual([{ id: "open", primary: false }]);
    expect(tile.extras).toEqual([]);
  });

  it("never offers an update, whatever the facts say", () => {
    const tile = deriveTile(soon({ installed: installed("0.9.0"), updateAvailable: true }), undefined);
    expect(tile.kind).toBe("comingSoon");
    expect(ids(tile.actions)).toEqual(["open"]);
  });

  it("is not for a system it is not built for (the check for the system comes first)", () => {
    expect(deriveTile(soon({ supportedHere: false }), undefined).kind).toBe("notForSystem");
  });

  it("shows a failed Open as an error, like any other app", () => {
    const tile = deriveTile(soon({ installed: installed("0.9.0") }), { type: "open", failed: failure });
    expect(tile).toMatchObject({ kind: "error", retry: "open" });
  });
});

describe("deriveTile: errors", () => {
  it("shows a failed check with a retry that checks again, and keeps Open for an installed app", () => {
    const tile = deriveTile(app({ installed: installed("1.0.0"), available: null, checkError: failure }), undefined);
    expect(tile).toMatchObject({ kind: "error", error: failure, source: "check" });
    expect(ids(tile.actions)).toEqual(["retry", "open"]);
  });

  it("shows the failure of the last action, retrying that action", () => {
    const operation: Operation = { type: "install", failed: failure };
    const tile = deriveTile(app(), operation);
    expect(tile).toMatchObject({ kind: "error", error: failure, source: "action", retry: "install" });
    expect(ids(tile.actions)).toEqual(["retry"]);
  });

  it("a failed uninstall retries the uninstall", () => {
    const tile = deriveTile(app({ installed: installed("1.0.0") }), { type: "uninstall", failed: failure });
    expect(tile).toMatchObject({ kind: "error", retry: "uninstall" });
  });
});

describe("deriveTile: under way", () => {
  const progress = (phase: Progress["phase"], received: number, total: number | null): Progress => ({ id: "show", phase, received, total });

  it("shows the download with its percentage and a cancel button", () => {
    const tile = deriveTile(app(), { type: "install", progress: progress("downloading", 50, 200) });
    expect(tile).toMatchObject({ kind: "working", phase: "downloading", percent: 25, updating: false });
    expect(ids(tile.actions)).toEqual(["cancel"]);
  });

  it("knows it is an update when something is installed", () => {
    const tile = deriveTile(app({ installed: installed("1.0.0"), updateAvailable: true }), {
      type: "install",
      progress: progress("downloading", 1, 2),
    });
    expect(tile).toMatchObject({ kind: "working", updating: true });
  });

  it("cannot be cancelled once it is being verified or installed", () => {
    for (const phase of ["verifying", "installing"] as const) {
      const tile = deriveTile(app(), { type: "install", progress: progress(phase, 0, null) });
      expect(tile).toMatchObject({ kind: "working", phase, percent: null });
      expect(tile.actions).toEqual([]);
    }
  });

  it("is already busy in the moment between the click and the first progress", () => {
    const tile = deriveTile(app(), { type: "install" });
    expect(tile).toMatchObject({ kind: "working", phase: "downloading", percent: null });
  });

  it("shows removing for an uninstall under way", () => {
    expect(deriveTile(app({ installed: installed("1.0.0") }), { type: "uninstall" })).toMatchObject({ kind: "removing" });
  });

  it("an operation under way wins over everything else", () => {
    const tile = deriveTile(app({ supportedHere: false }), { type: "install" });
    expect(tile.kind).toBe("working");
  });
});
