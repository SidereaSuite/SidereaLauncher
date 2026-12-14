# Contributing to Siderea Launcher

Thanks for helping. Bug reports, feature ideas, documentation fixes and pull requests are all welcome. For a larger change, open an
issue first so we can agree on the direction before you spend time on it.

Siderea Launcher is licensed under the GPL-3.0-or-later. By contributing you agree that your contribution is licensed the same way.

The launcher installs and updates the apps of the Siderea suite. It is not a general package manager: apps are added to
`catalog.json` by the maintainers, and every app needs its own signed update feed.

## Setup

Prerequisites: Rust through [rustup](https://rustup.rs) (the version is pinned in `rust-toolchain.toml` and installed on the first
`cargo` call). The app shell in `app/` also needs Node 24, pnpm and, on Linux, the Tauri system libraries.

```bash
git clone https://github.com/SidereaSuite/SidereaLauncher.git
cd SidereaLauncher
cargo test --workspace
```

## Development commands

```bash
cargo test --workspace                    # Rust: catalogue, feeds, signature check, install logic (in temp folders)
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo deny check                          # licences and advisories of the Rust crates
actionlint                                # GitHub workflows
```

In `app/`, `pnpm install && pnpm tauri dev` runs the app with hot reload, `pnpm build` builds the frontend and `pnpm test` runs its
tests. `pnpm dev` alone serves the window in a browser with a demo backend (`docs/ipc.md`).

**Never test against your real applications.** Tests use temp folders and fakes. To try an installation by hand, start the app with
`SIDEREA_LAUNCHER_SANDBOX=<folder>`. A test that downloads from the network must be `#[ignore]`.

## Before you open a pull request

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cd app && pnpm build && pnpm test`
- [ ] `cargo deny check`; new dependencies are GPL-compatible

Rules for the code:

- The core (`crates/core`) has no GUI code; its logic works through traits and a `Config`, so it is tested in temp folders on any system.
- A file is installed only after its signature has been verified against the key in `catalog.json`.
- A running app is neither updated nor removed.
- The window uses only tokens of the Carbon design, no colour, size, spacing, radius or duration written out.
- Texts are in `app/src/logic/i18n.ts`, in English and German, without exclamation marks.
- `unsafe` code is forbidden in the workspace. TypeScript is strict: no `any`.
- Code comments are in English.
- New or changed behaviour comes with a test that fails without the change.
- Keep a change focused. Do not mix a refactoring with a bug fix.
