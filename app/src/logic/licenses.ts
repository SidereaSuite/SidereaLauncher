// The third-party licence notice: the packages inside the launcher with their licence and the licence text. `scripts/gen-licenses.ts`
// collects the raw lists (cargo about for the Rust crates, pnpm for the npm packages) and writes what `buildNotice` returns; the
// settings window shows it grouped by text (`groupByText`). No file access in here, so both are unit tests.

export interface NoticePackage {
  name: string;
  version: string;
  /** The SPDX identifier ("MIT", "Apache-2.0", ...). */
  license: string;
  source: "rust" | "npm";
  /** Key into `Notice.texts`; empty when no licence text was found for the package. */
  text: string;
}

export interface Notice {
  packages: NoticePackage[];
  /** Licence texts by key; many packages share one text, so each text is stored once. */
  texts: Record<string, string>;
}

/** The part of `cargo about generate --format json` that is used. */
export interface AboutOutput {
  licenses: { id: string; text: string; used_by: { crate: { name: string; version: string } }[] }[];
}

/** The part of `pnpm licenses list --json` that is used: licence name -> packages. */
export type PnpmLicenses = Record<string, { name: string; versions: string[]; paths: string[] }[]>;

export interface NoticeInput {
  rust: AboutOutput;
  npm: PnpmLicenses;
  /** The licence text in the folder of an npm package, null when there is none. */
  readNpmText: (folder: string) => string | null;
}

const compare = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0);

export function buildNotice(input: NoticeInput): Notice {
  const raw: { name: string; version: string; license: string; source: "rust" | "npm"; body: string }[] = [];
  for (const license of input.rust.licenses) {
    for (const { crate } of license.used_by) {
      raw.push({ name: crate.name, version: crate.version, license: license.id, source: "rust", body: license.text.trim() });
    }
  }
  for (const [license, packages] of Object.entries(input.npm)) {
    for (const pkg of packages) {
      const body = (pkg.paths[0] ? input.readNpmText(pkg.paths[0]) : null)?.trim() ?? "";
      for (const version of pkg.versions) raw.push({ name: pkg.name, version, license, source: "npm", body });
    }
  }
  raw.sort((a, b) => compare(a.name, b.name) || compare(a.version, b.version) || compare(a.license, b.license) || compare(a.source, b.source));

  // Keys by first use in the sorted list, so the same input always gives the same file.
  const texts: Record<string, string> = {};
  const keys = new Map<string, string>();
  const seen = new Set<string>();
  const packages: NoticePackage[] = [];
  for (const { body, ...pkg } of raw) {
    const id = `${pkg.source}:${pkg.name}@${pkg.version}:${pkg.license}`;
    if (seen.has(id)) continue;
    seen.add(id);
    let text = "";
    if (body) {
      text = keys.get(body) ?? `t${keys.size + 1}`;
      if (!keys.has(body)) {
        keys.set(body, text);
        texts[text] = body;
      }
    }
    packages.push({ ...pkg, text });
  }
  return { packages, texts };
}

export interface TextGroup {
  /** Key of the text in `Notice.texts`. */
  text: string;
  licenses: string[];
  packages: { name: string; version: string }[];
}

/** The packages grouped by their licence text, in the order of the first package of each group; packages without a text come last. */
export function groupByText(notice: Notice): TextGroup[] {
  const groups = new Map<string, TextGroup>();
  for (const pkg of notice.packages) {
    const group = groups.get(pkg.text) ?? { text: pkg.text, licenses: [], packages: [] };
    groups.set(pkg.text, group);
    if (!group.licenses.includes(pkg.license)) group.licenses.push(pkg.license);
    if (!group.packages.some((p) => p.name === pkg.name && p.version === pkg.version)) group.packages.push({ name: pkg.name, version: pkg.version });
  }
  const all = [...groups.values()];
  return [...all.filter((g) => g.text !== ""), ...all.filter((g) => g.text === "")];
}
