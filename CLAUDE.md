# Siderea Launcher

Der **Launcher** der Siderea-Suite (Astrofotografie-Werkzeuge): zeigt, welche Siderea-Apps es gibt, welche installiert sind und
für welche ein Update vorliegt, und installiert, aktualisiert, öffnet und entfernt sie. Gehört zur Suite um Siderea Stack,
Siderea Planets, Siderea Show und Siderea Search, übernimmt die Technik von Siderea Show und das gemeinsame Design Carbon
(`SidereaDesign`).

**Name:** Die App heißt **Siderea Launcher** (macOS, Windows, Linux). Repo und Ordner `SidereaLauncher`, Rust-Crates `launcher-*`,
Bundle-ID `de.kuhlmay.siderea.launcher`.

## Status

**Veröffentlicht sind 0.1.0 bis 0.3.0** (GitHub Releases `v0.1.0` bis `v0.3.0`; 0.4.0 wird gerade freigegeben). Seit 0.1.0 gilt: Katalog, Feed-Auswertung, Signaturprüfung, Installieren,
Aktualisieren, Öffnen und Entfernen für macOS, Windows und Linux, das Fenster „Regal“ mit Demo-Backend, die Selbstaktualisierung des
Launchers über GitHub Releases. Die Release-Pipeline ist einmal gelaufen und hat für alle drei Systeme gebaut; das `latest.json` des
Launchers ist öffentlich erreichbar (Einzelheiten in `docs/release.md`, „Stand“). Von Hand ausprobiert ist der Launcher nur auf **macOS**;
Windows und Linux sind nur über Fakes im Test und über CI geprüft, ihre Installer wurden noch auf keinem Rechner gestartet.
Angezeigt und installiert werden **Siderea Show**, **Siderea Planets** und, ab 0.4.0, **Siderea Stack** (vorher von 0.2.0 an
als Kachel „Demnächst“; Stack liefert seit 1.0.1 ein signiertes `latest.json`, Schlüssel-ID `87871D835EAAD722`, auch für Linux);
**Siderea Search** (nur iPhone) steht ab 0.3.0 als Kachel „Nur für iPhone“ mit Hinweis im Regal (`"comingSoon": true`, `kind` `ios`, auf jedem System; der Link zum App Store folgt). Die **Selbstaktualisierung des Launchers** ist wie bei Siderea Show angeschlossen
(`tauri-plugin-updater`, Schlüssel und Secrets in `docs/release.md`, „Selbstaktualisierung“); sie ist noch nie gegen ein zweites Release
gelaufen, der erste echte Test ist das Update von 0.1.0 auf die nächste Version.

Verbindlich sind:

- `docs/design.md` — Aufbau und Verhalten des Fensters. Farben, Schrift, Abstände und Bausteine sind das gemeinsame Design
  **Carbon** aus dem Schwesterrepository `SidereaDesign` (`DESIGN.md`, Referenz `reference/index.html`)
- `docs/ipc.md` — Commands, Ereignisse, Demo-Backend und Sandbox
- `catalog.json` — die festen Angaben je App (einzige Quelle, wird in die App einkompiliert)

## Tech Stack

- Rust stable (Edition 2024), Cargo-Workspace, `unsafe_code` verboten (Workspace-Lint), Toolchain in `rust-toolchain.toml`
- App-Shell: **Tauri 2** (Rust-Kern + Web-UI), Frontend **Vue 3 + TypeScript (strict, kein `any`) + Vite** (`pnpm`) — wie Siderea Show
- Plattformen: **macOS, Windows, Linux** aus derselben App `app/`; der Kern (`crates/core`) ist plattformunabhängig und GUI-frei
- Netz: `ureq` (rustls, Zertifikate des Systems); Signatur: `minisign-verify` wie der Tauri-Updater; Entpacken: `tar` + `flate2`;
  Info.plist: `plist`; Papierkorb: `trash`; laufende Prozesse: `sysinfo`; Windows-Registry: `winreg`
- Texte der Oberfläche auf Deutsch und Englisch (`app/src/logic/i18n.ts`, eigenes Wörterbuch, Englisch ist der Rückfall)

## Dev-Commands

```
cargo test --workspace                       # Rechenkern: Katalog, Feed, Signatur, Installieren (in Temp-Ordnern)
cargo test -p launcher-core --test network -- --ignored   # echte Feeds und ein echter Download (Netz nötig)
cargo clippy --workspace --all-targets       # soll ohne Warnungen laufen
cargo fmt --all
cargo deny check                             # Lizenzen, Advisories, Quellen (deny.toml)
cd app && pnpm install && pnpm tauri dev     # App mit Hot-Reload (Vite-Port 1440; Planets 1420, Show 1430)
cd app && pnpm build                         # Frontend bauen (vue-tsc + vite)
cd app && pnpm test                          # Frontend-Tests (vitest)
cd app && pnpm check:literals                # Carbon-Prüfung: darf nichts melden (braucht ../SidereaDesign)
cd app && pnpm sync:design                   # docs/design/tokens.css aus SidereaDesign neu schreiben
cd app && pnpm gen:licenses                  # Lizenzhinweis (app/src/generated/, nicht eingecheckt; braucht cargo-about)
scripts/make-icons.sh                        # Icon-Satz aus docs/design/icon/icon.svg
actionlint                                   # Workflows prüfen
```

Nicht `target/debug/…` direkt starten: der Debug-Build erwartet den Vite-Server. Immer `pnpm tauri dev`. Das Fenster allein ansehen
(ohne Tauri): `cd app && pnpm dev`, dann `http://localhost:1440/?scenario=all&lang=de` im Browser; es antwortet das Demo-Backend
(`docs/ipc.md`). **Zum Ausprobieren der echten Installation `SIDEREA_LAUNCHER_SANDBOX=<Ordner>` setzen**: dann liegen alle
Ordner (Anwendungen, Daten, Starter) unter diesem Ordner und nichts im echten `/Applications`.
`@tauri-apps/api` und `@tauri-apps/cli` stehen auf `~2.13`, damit sie zur `tauri`-Crate in `Cargo.lock` passen (sonst meldet
`tauri dev` „version mismatched Tauri packages“); beim Aktualisieren npm und Crate zusammen anheben.
`docs/design/tokens.css` ist die eingecheckte Kopie der Carbon-Tokens (nie von Hand ändern; `pnpm sync:design` schreibt sie neu und
nennt den Commit im Kopf), `app/src/styles/tokens.css` importiert sie.

## Verzeichnisstruktur

```
catalog.json    die festen Angaben je App (id, Name, Texte, Plattformen, hidden, Feed, Schlüssel, Kennungen) — in die App einkompiliert
crates/core/    launcher-core: Katalog, Feed, Version, Signatur, Download, Installieren/Erkennen/Entfernen je System — GUI-frei
app/            Tauri-App: app/src = Vue-Frontend (selfUpdate.ts = Ablauf der Selbstaktualisierung), app/src-tauri = dünne Rust-Shell
                (Commands, Fortschritts-Ereignisse, Updater- und Process-Plugin, `update_commands.rs`)
docs/           design.md (Fenster), ipc.md (Schnittstelle), release.md (Ablauf, Secrets, Selbstaktualisierung, Offenes), design/ (Tokens, Icon)
scripts/        make-icons.sh, changelog-section.sh
.github/        ci.yml, release.yml
```

## Regeln

- **Nie eine echte App anfassen.** Tests und Entwicklung schreiben nicht in `/Applications`, `~/Applications`, den Papierkorb oder
  den echten Datenordner des Nutzers: alle Orte sind Felder von `Config`, Tests nutzen Temp-Ordner und Fakes (`platform.rs`),
  zum Ausprobieren gilt die Sandbox (oben). Ein Test, der aus dem Netz lädt, ist `#[ignore]`.
- **Nie eine Datei installieren, deren Signatur nicht passt.** Prüfung wie beim Tauri-Updater (`minisign-verify`, Schlüssel aus
  `catalog.json`); die Prüfung steht zwischen Download und Installieren, es gibt keinen Weg daran vorbei.
- **Der private Updater-Schlüssel gehört nie ins Repo und nie in eine Ausgabe.** Der Launcher aktualisiert sich selbst; was er annimmt, bestimmt
  allein `plugins.updater.pubkey` in `tauri.conf.json` (ein Test hält die Schlüssel-ID fest). Ein Austausch macht jeden installierten Launcher taub.
- **Nichts Laufendes anfassen:** eine laufende App wird weder aktualisiert noch entfernt; das Fenster sagt, dass sie beendet werden soll.
- Entfernen heißt Papierkorb (macOS, Linux) bzw. das Deinstallationsprogramm der App (Windows), nie `rm`.
- `catalog.json` wird nie zur Laufzeit geladen (es trägt die Schlüssel). Was sich mit einer Version ändert (Version, Notizen,
  Adressen, Signaturen, Datum), kommt aus dem `latest.json` der jeweiligen App.
- Oberfläche nur mit Tokens aus `docs/design/tokens.css` und den Bausteinen aus `app/src/styles/base.css`; kein Wert wird
  ausgeschrieben (`pnpm check:literals` meldet 0). Eigene Maße des Layouts stehen in `app/src/styles/tokens.css`.
- Release-Notizen sind fremder Inhalt: nur über `app/src/logic/markdown.ts` (Blöcke, nie HTML), Links nur `https://`; gezeichnet von
  `NotesBody.vue`, für Apps wie für das Update des Launchers.
- Zu jedem neuen Verhalten ein Test, der vorher rot war (Assertion, nicht Import-Fehler).
- `clippy` ohne Warnungen, `cargo fmt`; kein `unsafe`; Code und Kommentare auf Englisch, Doku in `docs/` und diese Datei auf Deutsch.
- Nur Texte des Wörterbuchs `i18n.ts` zeigen: jeder Schlüssel in beiden Sprachen, nüchtern, ohne Ausrufezeichen.

## Lizenz

**GPL-3.0-or-later** (`LICENSE`). Neue Abhängigkeiten müssen GPL-kompatibel sein (`cargo deny check`).

## Repo, Tickets und Commits

- GitHub: `github.com/SidereaSuite/SidereaLauncher`, **öffentlich**. Pushen und Taggen nur nach Philipps OK.
- Tickets im OpenBoard-Projekt **SLAUN** (lokal auf Philipps Mac, kein Jira). Umgesetzte Tickets gehen in die Spalte „Test“,
  nach „Done“ nur über `/test-tickets` mit Philipps Freigabe (Claude-Kit, `.claude/kit/config.yaml`).
- Commits: `[TYPE] SLAUN-<n> - Message in English` mit `[FEATURE]`, `[TASK]`, `[BUGFIX]`; ohne Ticket `[TYPE] Message in English`.
- Commits, Tags und Pull Requests tragen keine Claude-Zeile (kein `Co-Authored-By`, kein „Generated with Claude Code“).
