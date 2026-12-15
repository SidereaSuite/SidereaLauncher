import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import { describe, expect, it } from "vitest";
import { tr } from "../text";
import Toolbar from "./Toolbar.vue";

async function render(): Promise<string> {
  return renderToString(createSSRApp(Toolbar, { filter: "all", checking: false }));
}

const visibleText = (html: string): string => html.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ");

describe("Toolbar", () => {
  it("writes the word Settings next to the symbol, not only in an attribute", async () => {
    expect(visibleText(await render())).toContain(tr("toolbar.settings"));
  });

  it("draws the settings symbol inside that same button", async () => {
    const html = await render();
    const button = /<button[^>]*>(?:(?!<\/button>).)*<\/button>/gs;
    const settings = [...html.matchAll(button)].map((m) => m[0]).find((b) => visibleText(b).includes(tr("toolbar.settings")));
    expect(settings).toBeDefined();
    expect(settings).toContain("<svg");
  });
});
