import { describe, expect, it } from "vitest";
import { buildNotice, groupByText, type NoticeInput } from "./licenses";

const MIT_A = "MIT License\n\nCopyright (c) A";
const MIT_B = "MIT License\n\nCopyright (c) B";

const input = (): NoticeInput => ({
  rust: {
    licenses: [
      { id: "MIT", text: MIT_A, used_by: [{ crate: { name: "serde", version: "1.0.1" } }, { crate: { name: "anyhow", version: "1.0.2" } }] },
      { id: "Apache-2.0", text: "Apache text", used_by: [{ crate: { name: "serde", version: "1.0.1" } }] },
    ],
  },
  npm: {
    MIT: [
      { name: "vue", versions: ["3.5.1"], paths: ["/x/vue"] },
      { name: "@vue/shared", versions: ["3.5.1"], paths: ["/x/shared"] },
    ],
  },
  readNpmText: (folder) => (folder === "/x/vue" ? MIT_B : folder === "/x/shared" ? MIT_A : null),
});

describe("buildNotice", () => {
  it("lists every package once per licence, sorted by name, with its source", () => {
    const { packages } = buildNotice(input());
    expect(packages.map((p) => `${p.source}:${p.name}@${p.version}:${p.license}`)).toEqual([
      "npm:@vue/shared@3.5.1:MIT",
      "rust:anyhow@1.0.2:MIT",
      "rust:serde@1.0.1:Apache-2.0",
      "rust:serde@1.0.1:MIT",
      "npm:vue@3.5.1:MIT",
    ]);
  });

  it("stores a text that several packages share only once", () => {
    const notice = buildNotice(input());
    expect(Object.values(notice.texts).sort()).toEqual(["Apache text", MIT_A, MIT_B].sort());
    const keys = notice.packages.filter((p) => p.name === "anyhow" || p.name === "@vue/shared").map((p) => p.text);
    expect(keys[0]).toBe(keys[1]);
  });

  it("keeps a package whose licence file is missing, without a text", () => {
    const notice = buildNotice({ ...input(), readNpmText: () => null });
    const vue = notice.packages.find((p) => p.name === "vue");
    expect(vue).toMatchObject({ license: "MIT", text: "" });
  });
});

describe("groupByText", () => {
  it("collects the packages of one text under it, with the licence names", () => {
    const notice = buildNotice(input());
    const groups = groupByText(notice);
    const mitA = groups.find((g) => notice.texts[g.text] === MIT_A);
    expect(mitA?.licenses).toEqual(["MIT"]);
    expect(mitA?.packages.map((p) => p.name)).toEqual(["@vue/shared", "anyhow", "serde"]);
  });

  it("puts packages without a text in a group of their own at the end", () => {
    const groups = groupByText(buildNotice({ ...input(), readNpmText: () => null }));
    expect(groups.at(-1)?.text).toBe("");
    expect(groups.at(-1)?.packages.map((p) => p.name)).toEqual(["@vue/shared", "vue"]);
  });
});
