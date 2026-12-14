import { describe, expect, it } from "vitest";
import { parseNotes } from "./markdown";

describe("parseNotes: blocks", () => {
  it("reads bullet lists, paragraphs and headings", () => {
    const blocks = parseNotes("#### Added\n\nSome text\nover two lines.\n\n- one\n- two\n* three");
    expect(blocks).toEqual([
      { type: "heading", content: [{ type: "text", text: "Added" }] },
      { type: "paragraph", content: [{ type: "text", text: "Some text over two lines." }] },
      {
        type: "list",
        items: [[{ type: "text", text: "one" }], [{ type: "text", text: "two" }], [{ type: "text", text: "three" }]],
      },
    ]);
  });

  it("returns no blocks for empty notes", () => {
    expect(parseNotes("")).toEqual([]);
    expect(parseNotes("  \n\n ")).toEqual([]);
  });
});

describe("parseNotes: inline", () => {
  const first = (md: string) => {
    const [block] = parseNotes(md);
    return block.type === "list" ? block.items[0] : block.content;
  };

  it("reads bold, italic and code", () => {
    expect(first("- a **bold** and *soft* and `code` word")).toEqual([
      { type: "text", text: "a " },
      { type: "strong", text: "bold" },
      { type: "text", text: " and " },
      { type: "em", text: "soft" },
      { type: "text", text: " and " },
      { type: "code", text: "code" },
      { type: "text", text: " word" },
    ]);
  });

  it("reads a link with an https address", () => {
    expect(first("- see [the docs](https://example.org/docs)")).toEqual([
      { type: "text", text: "see " },
      { type: "link", text: "the docs", href: "https://example.org/docs" },
    ]);
  });

  it("leaves unmatched marks as plain text", () => {
    expect(first("- a * b and `c")).toEqual([{ type: "text", text: "a * b and `c" }]);
  });
});

describe("parseNotes: the notes are remote content", () => {
  const allText = (md: string): string =>
    parseNotes(md)
      .flatMap((block) => (block.type === "list" ? block.items.flat() : block.content))
      .map((part) => part.text)
      .join("|");

  it("never turns HTML into markup: it stays text", () => {
    const blocks = parseNotes("- <img src=x onerror=alert(1)> and <script>alert(1)</script>");
    const parts = blocks[0].type === "list" ? blocks[0].items[0] : [];
    expect(parts.every((part) => part.type === "text")).toBe(true);
    expect(allText("- <img src=x onerror=alert(1)>")).toContain("<img src=x onerror=alert(1)>");
  });

  it("refuses links that are not https", () => {
    for (const href of ["javascript:alert(1)", "http://example.org", "data:text/html,x", "file:///etc/passwd", "//example.org"]) {
      const [block] = parseNotes(`- [click](${href})`);
      const parts = block.type === "list" ? block.items[0] : [];
      expect(parts.some((part) => part.type === "link"), href).toBe(false);
      expect(allText(`- [click](${href})`)).toContain("click");
    }
  });
});
