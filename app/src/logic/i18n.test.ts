import { describe, expect, it } from "vitest";
import { detectLanguage, dictionaries, plural, t, type Key } from "./i18n";

describe("detectLanguage", () => {
  it("picks German for a German system and English otherwise", () => {
    expect(detectLanguage(["de-DE", "en-US"])).toBe("de");
    expect(detectLanguage(["en-GB"])).toBe("en");
    expect(detectLanguage(["fr-FR"])).toBe("en");
    expect(detectLanguage([])).toBe("en");
  });

  it("goes by the first language it knows, in the order of the preference", () => {
    expect(detectLanguage(["fr-FR", "de"])).toBe("de");
    expect(detectLanguage(["en-US", "de-DE"])).toBe("en");
  });
});

describe("t", () => {
  it("fills placeholders and keeps unknown ones visible", () => {
    expect(t("en", "error.running", { name: "Siderea Show" })).toBe("Siderea Show is running. Quit it first.");
    expect(t("de", "error.running", { name: "Siderea Show" })).toBe("Siderea Show läuft. Beende die App zuerst.");
    expect(t("en", "error.running")).toBe("{name} is running. Quit it first.");
  });

  it("has a different text per language where the languages differ", () => {
    expect(t("de", "action.install")).toBe("Installieren");
    expect(t("en", "action.install")).toBe("Install");
  });
});

describe("plural", () => {
  it("chooses zero, one and other", () => {
    expect(plural("en", "count.updates", 0)).toBe("no updates");
    expect(plural("en", "count.updates", 1)).toBe("1 update available");
    expect(plural("en", "count.updates", 3)).toBe("3 updates available");
    expect(plural("de", "count.apps", 1)).toBe("1 Werkzeug");
    expect(plural("de", "count.apps", 2)).toBe("2 Werkzeuge");
  });

  it("uses other for zero where a text has no zero form", () => {
    expect(plural("en", "status.apps", 0)).toBe("0 apps");
  });
});

describe("the dictionaries", () => {
  const placeholders = (text: string): string[] => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

  it("have no empty text and the same placeholders in both languages", () => {
    for (const key of Object.keys(dictionaries.en) as Key[]) {
      expect(dictionaries.en[key].length, `en ${key}`).toBeGreaterThan(0);
      expect(dictionaries.de[key].length, `de ${key}`).toBeGreaterThan(0);
      expect(placeholders(dictionaries.de[key]), key).toEqual(placeholders(dictionaries.en[key]));
    }
  });

  it("use no exclamation marks (the design asks for a sober voice)", () => {
    for (const lang of ["en", "de"] as const) {
      for (const [key, text] of Object.entries(dictionaries[lang])) expect(text, `${lang} ${key}`).not.toContain("!");
    }
  });
});

describe("the texts of the launcher update", () => {
  it("name the new version and the one in use, in both languages", () => {
    expect(t("en", "update.title", { version: "0.2.0" })).toBe("Siderea Launcher 0.2.0 is available");
    expect(t("de", "update.title", { version: "0.2.0" })).toBe("Siderea Launcher 0.2.0 ist verfügbar");
    expect(t("en", "update.current", { version: "0.1.0" })).toBe("You have version 0.1.0.");
    expect(t("de", "update.current", { version: "0.1.0" })).toBe("Du hast Version 0.1.0.");
  });

  it("have the three answers of the dialog", () => {
    expect([t("en", "update.install"), t("en", "update.later"), t("en", "update.skip")]).toEqual(["Install and restart", "Later", "Skip this version"]);
    expect([t("de", "update.install"), t("de", "update.later"), t("de", "update.skip")]).toEqual(["Installieren und neu starten", "Später", "Version überspringen"]);
  });
});

describe("the texts of an app that is coming soon", () => {
  it("name the state in a word and say, with the app name, that it is on its way", () => {
    expect(t("en", "state.comingSoon")).toBe("Coming soon");
    expect(t("de", "state.comingSoon")).toBe("Demnächst");
    expect(t("en", "hint.comingSoon", { name: "Siderea Stack" })).toBe("Siderea Stack is in development and will come to the launcher soon.");
    expect(t("de", "hint.comingSoon", { name: "Siderea Stack" })).toBe("Siderea Stack ist in Arbeit und kommt bald in den Launcher.");
  });
});
