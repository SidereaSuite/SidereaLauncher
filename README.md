# Siderea Launcher

The launcher of the Siderea suite of astrophotography tools. It shows which Siderea apps exist, which of them are installed
and which have an update, and it installs, updates, opens and removes them.

- Reads the available version of each app from the app's own update feed (the `latest.json` of its Tauri updater).
- Installs and updates in the background. **Every download is checked against the app's minisign signature before anything is
  installed**, the same check the apps' own updaters do. A file that does not verify is never installed.
- Detects what is installed and in which version: the app bundle on macOS, the registry entry of the installer on Windows,
  the launcher's own state (and `dpkg` for a `.deb`) on Linux.
- Never touches a running app: it asks you to quit it first. Removing an app moves it to the Trash (macOS, Linux) or runs
  its uninstaller (Windows).
- Updates itself over GitHub Releases, the way Siderea Show does: it looks for a new launcher at start (at most once a day) and on demand in
  the settings, and the update is checked against the launcher's own minisign key. A Linux `.deb` is updated by the package manager.
- German and English, following the system language; dark and light, following the system appearance.

Built with Rust and [Tauri 2](https://tauri.app), the window with Vue 3 and TypeScript. It uses the shared design **Carbon**
of the suite.

| Platform | What the launcher installs |
|---|---|
| macOS | the `.app.tar.gz` of the app, unpacked into `/Applications` (an app found in `~/Applications` is updated there) |
| Windows | the NSIS `setup.exe` of the app, run silently |
| Linux | the AppImage, placed under `~/.local/share/siderea-launcher/apps/<app>/` with a `.desktop` entry |

## Build and run

Prerequisites: Rust through [rustup](https://rustup.rs) (the version is pinned in `rust-toolchain.toml`), Node 24, pnpm and, on
Linux, the [Tauri system libraries](https://tauri.app/start/prerequisites/).

```bash
git clone https://github.com/SidereaSuite/SidereaLauncher.git
cd SidereaLauncher
cargo test --workspace
cd app && pnpm install && pnpm tauri dev
```

To try the real installation without touching your applications, start it with `SIDEREA_LAUNCHER_SANDBOX=/some/folder`: every
folder the launcher writes to then lies below that one. To see the window alone in a browser, run `pnpm dev` in `app/` and open
`http://localhost:1440/?scenario=all`; a demo backend answers instead of the shell ([docs/ipc.md](docs/ipc.md)).

## Catalogue

`catalog.json` lists the apps with the facts that do not change: id, name, description, platforms, the address of the feed,
the public key of the app's updater, and the identifiers the launcher needs to find the app on each system. It is compiled into
the launcher and not fetched at run time, because it carries the signature keys. Everything that changes with a release
(version, notes, download addresses, signatures, date) comes from the feed of the app.

## Documentation

- [docs/design.md](docs/design.md) — the window: layout and behaviour (German)
- [docs/ipc.md](docs/ipc.md) — commands, events, demo backend, sandbox
- [docs/release.md](docs/release.md) — how a release is built, secrets, open points (German)
- [CONTRIBUTING.md](CONTRIBUTING.md)

## Licence

GPL-3.0-or-later, see [LICENSE](LICENSE).
