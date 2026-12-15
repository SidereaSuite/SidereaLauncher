// `pnpm gen:licenses`: writes src/generated/licenses.json, the third-party licence notice the settings window shows.
//
// The Rust crates come from `cargo about` (about.toml in the repository root: accepted licences and the five target platforms), the npm
// packages from `pnpm licenses list --prod` plus the licence file in each package folder. The file is not checked in: it is made again
// for every build (`beforeBuildCommand` in tauri.conf.json), so it always matches Cargo.lock and pnpm-lock.yaml. Needs cargo-about
// (`cargo install --locked cargo-about --features cli`). The merging is `buildNotice` in src/logic/licenses.ts.

import { execFileSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildNotice, type AboutOutput, type PnpmLicenses } from "../src/logic/licenses.ts";

const app = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = resolve(app, "..");
const output = join(app, "src", "generated", "licenses.json");

function run(command: string, args: string[], cwd: string): string {
  // pnpm is a .cmd file on Windows, which only a shell starts.
  return execFileSync(command, args, { cwd, encoding: "utf8", maxBuffer: 256 * 1024 * 1024, shell: process.platform === "win32" });
}

const LICENCE_FILE = /^(licen[cs]e|copying|unlicense)([-._].*)?$/i;

function readNpmText(folder: string): string | null {
  try {
    const name = readdirSync(folder).sort().find((file) => LICENCE_FILE.test(file));
    return name ? readFileSync(join(folder, name), "utf8") : null;
  } catch {
    return null;
  }
}

const rust = JSON.parse(run("cargo", ["about", "generate", "--format", "json", "--config", "about.toml", "--workspace"], root)) as AboutOutput;
const npm = JSON.parse(run("pnpm", ["licenses", "list", "--prod", "--json"], app)) as PnpmLicenses;
const notice = buildNotice({ rust, npm, readNpmText });

mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, JSON.stringify(notice));
console.log(`${output}: ${notice.packages.length} packages, ${Object.keys(notice.texts).length} licence texts`);
