import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import { describe, expect, it } from "vitest";
import { tr } from "../text";
import SettingsDialog from "./SettingsDialog.vue";

describe("SettingsDialog", () => {
  it("offers the licence notices", async () => {
    const settings = { autoCheck: true, installFolder: "/Applications", lastChecked: null, os: "macos" };
    const html = await renderToString(createSSRApp(SettingsDialog, { settings, checking: false, note: null }));
    expect(html).toContain(tr("settings.licences"));
  });
});
