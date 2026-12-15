// Loads the licence notice that `pnpm gen:licenses` wrote (src/generated/licenses.json, not checked in). It is its own chunk, read
// only when the window is opened. A build made without the file (`pnpm dev`, the tests) has none; that is null, not an error.

import type { Notice } from "./logic/licenses";

const files = import.meta.glob<Notice>("./generated/licenses.json", { import: "default" });

export async function loadNotice(): Promise<Notice | null> {
  const load = files["./generated/licenses.json"];
  return load ? await load() : null;
}
