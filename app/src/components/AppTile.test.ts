import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import { describe, expect, it } from "vitest";
import { deriveTile } from "../logic/tile";
import { tr } from "../text";
import type { AppInfo } from "../types";
import AppTile from "./AppTile.vue";

const phoneApp = (comingSoon: boolean): AppInfo => ({
  id: "search",
  name: "Siderea Search",
  description: { en: "Find objects.", de: "Objekte finden." },
  kind: "ios",
  platforms: ["iphone"],
  supportedHere: false,
  homepage: "",
  releasesUrl: "",
  storeUrl: null,
  installed: null,
  available: null,
  checkError: null,
  updateAvailable: false,
  comingSoon,
});

const render = (app: AppInfo): Promise<string> => renderToString(createSSRApp(AppTile, { app, tile: deriveTile(app, undefined), system: "macOS" }));

describe("the tile of an iPhone app", () => {
  it("says iPhone only and that the app is coming, with no installed or available rows", async () => {
    const html = await render(phoneApp(true));
    expect(html).toContain(tr("state.iphoneOnly"));
    expect(html).toContain(tr("hint.iphoneSoon", { name: "Siderea Search" }));
    expect(html).not.toContain(tr("row.installed"));
  });

  it("has no hint about the coming release once it is out", async () => {
    const html = await render(phoneApp(false));
    expect(html).toContain(tr("state.iphoneOnly"));
    expect(html).not.toContain(tr("hint.iphoneSoon", { name: "Siderea Search" }));
  });
});
