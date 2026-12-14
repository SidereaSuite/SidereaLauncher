// The release notes of a version are markdown from a remote feed, so they are never turned into HTML. This reads the small part of
// markdown the notes use (headings, bullet lists, paragraphs, bold, italic, code and https links) into blocks that a Vue template draws
// as text; everything else, HTML included, stays plain text.

export type Inline =
  | { type: "text"; text: string }
  | { type: "strong"; text: string }
  | { type: "em"; text: string }
  | { type: "code"; text: string }
  | { type: "link"; text: string; href: string };

export type Block =
  | { type: "heading"; content: Inline[] }
  | { type: "paragraph"; content: Inline[] }
  | { type: "list"; items: Inline[][] };

// One mark per match: `code`, **bold**, *italic*, [text](https://address).
const INLINE = /`([^`]+)`|\*\*([^*]+)\*\*|\*([^*\s][^*]*)\*|\[([^\]]+)\]\((https:\/\/[^\s)]+)\)/g;

export function parseInline(text: string): Inline[] {
  const parts: Inline[] = [];
  let last = 0;
  for (const match of text.matchAll(INLINE)) {
    const [whole, code, strong, em, label, href] = match;
    if (match.index > last) parts.push({ type: "text", text: text.slice(last, match.index) });
    if (code !== undefined) parts.push({ type: "code", text: code });
    else if (strong !== undefined) parts.push({ type: "strong", text: strong });
    else if (em !== undefined) parts.push({ type: "em", text: em });
    else parts.push({ type: "link", text: label, href });
    last = match.index + whole.length;
  }
  if (last < text.length) parts.push({ type: "text", text: text.slice(last) });
  return parts;
}

export function parseNotes(markdown: string): Block[] {
  const blocks: Block[] = [];
  let paragraph: string[] = [];
  let list: Inline[][] | null = null;

  const closeParagraph = (): void => {
    if (paragraph.length > 0) blocks.push({ type: "paragraph", content: parseInline(paragraph.join(" ")) });
    paragraph = [];
  };
  const closeList = (): void => {
    if (list) blocks.push({ type: "list", items: list });
    list = null;
  };

  for (const raw of markdown.split(/\r?\n/)) {
    const line = raw.trim();
    const heading = /^#{1,6}\s+(.*)$/.exec(line);
    const bullet = /^[-*+]\s+(.*)$/.exec(line);
    if (line === "") {
      closeParagraph();
      closeList();
    } else if (heading) {
      closeParagraph();
      closeList();
      blocks.push({ type: "heading", content: parseInline(heading[1]) });
    } else if (bullet) {
      closeParagraph();
      (list ??= []).push(parseInline(bullet[1]));
    } else {
      closeList();
      paragraph.push(line);
    }
  }
  closeParagraph();
  closeList();
  return blocks;
}
