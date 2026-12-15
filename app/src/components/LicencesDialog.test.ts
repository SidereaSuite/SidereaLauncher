import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import { describe, expect, it } from "vitest";
import type { Notice } from "../logic/licenses";
import { tr } from "../text";
import LicencesDialog from "./LicencesDialog.vue";

const notice: Notice = {
  packages: [
    { name: "serde", version: "1.0.1", license: "MIT", source: "rust", text: "t1" },
    { name: "anyhow", version: "1.0.2", license: "MIT", source: "rust", text: "t1" },
    { name: "vue", version: "3.5.1", license: "MIT", source: "npm", text: "" },
  ],
  texts: { t1: "MIT License <b>Copyright</b> (c) A" },
};

const render = (value: Notice | null): Promise<string> => renderToString(createSSRApp(LicencesDialog, { notice: value }));

describe("LicencesDialog", () => {
  it("shows each package with its version and the licence text of its group", async () => {
    const html = await render(notice);
    expect(html).toContain("serde 1.0.1");
    expect(html).toContain("anyhow 1.0.2");
    expect(html).toContain("MIT License");
    expect(html).toContain(tr("licences.count", { count: 2 }));
  });

  it("never draws the text as markup", async () => {
    const html = await render(notice);
    expect(html).not.toContain("<b>Copyright</b>");
    expect(html).toContain("&lt;b&gt;Copyright&lt;/b&gt;");
  });

  it("says so for a package without a licence text", async () => {
    expect(await render(notice)).toContain(tr("licences.noText"));
  });

  it("tells a development build that there is no notice", async () => {
    const html = await render(null);
    expect(html).toContain(tr("licences.missing"));
    expect(html).not.toContain("<details");
  });
});
