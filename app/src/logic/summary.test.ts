import { describe, expect, it } from "vitest";
import { statusParts, summaryLine } from "./summary";

describe("summaryLine", () => {
  it("says how many tools there are, how many are installed and how many have an update", () => {
    expect(summaryLine({ apps: 2, installed: 1, updates: 1 }, "en")).toBe("2 tools for astrophotography: 1 installed, 1 update available.");
    expect(summaryLine({ apps: 2, installed: 1, updates: 1 }, "de")).toBe("2 Werkzeuge für Astrofotografie: 1 installiert, 1 Update verfügbar.");
  });

  it("says none where there is none", () => {
    expect(summaryLine({ apps: 2, installed: 0, updates: 0 }, "en")).toBe("2 tools for astrophotography: none installed, no updates.");
  });
});

describe("statusParts", () => {
  it("lists the counts and when the last check was", () => {
    expect(statusParts({ apps: 2, installed: 2, updates: 1 }, 1_765_714_320, false, "en", "UTC")).toEqual([
      "2 apps",
      "2 installed",
      "1 update",
      "Last checked Dec 14, 2025, 12:12 PM",
    ]);
  });

  it("says so before the first check and while checking", () => {
    const counts = { apps: 2, installed: 0, updates: 0 };
    expect(statusParts(counts, null, false, "de").at(-1)).toBe("Noch nicht geprüft");
    expect(statusParts(counts, 1_765_714_320, true, "de").at(-1)).toBe("Suche läuft …");
  });
});
