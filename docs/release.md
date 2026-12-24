# Release

Ein Tag `v<version>` baut Siderea Launcher für macOS, Windows und Linux, signiert und notarisiert die Mac-App und legt alles als
**Entwurf** (Draft) in GitHub Releases ab. Philipp prüft den Entwurf und veröffentlicht ihn. Der Ablauf steht in
`.github/workflows/release.yml`; geprüft wird bei jedem Push von `.github/workflows/ci.yml`. Es gibt eine Version für alle drei
Plattformen und nur Tags `v<version>`. Die Pipeline ist die von Siderea Show, **einschließlich des Updaters**: der Launcher aktualisiert
sich über GitHub Releases selbst (Abschnitt „Selbstaktualisierung“).

**Stand (2026-12-14): die Release-Pipeline ist einmal gelaufen, für `v0.1.0`.** Alle drei Systeme bauten, der Entwurf war vollständig
(`latest.json`, `SHA256SUMS.txt`, `.dmg`, `.app.tar.gz`, Setup, AppImage, `.deb`, die `.sig`-Dateien). Geprüft auf einem Mac: Prüfsummen von
`.dmg` und `.app.tar.gz` stimmen, die App im Archiv ist universal, mit Developer ID signiert, notarisiert und geheftet. Das `.dmg` selbst ist
signiert, aber nicht notarisiert, wie bei Siderea Planets. Installer, AppImage und `.deb` wurden noch auf keinem Windows- oder Linux-Rechner gestartet,
und die Selbstaktualisierung ist noch nie gegen einen zweiten Release gelaufen.

## Was ein Release liefert

| Plattform | Dateien | Gebaut auf |
|---|---|---|
| macOS | `Siderea-Launcher_<version>_macOS-universal.dmg` (Apple Silicon und Intel), signiert und notarisiert | `macos-latest` |
| Windows | `…_Windows-x64-setup.exe` (NSIS) | `windows-latest` |
| Linux | `…_Linux-x64.AppImage` und `…_Linux-x64.deb` | `ubuntu-22.04` |
| Updater | `latest.json` (Version, Notizen, je System Adresse und Signatur), `…_macOS-universal.app.tar.gz`, dazu je eine `.sig` für `.app.tar.gz`, `…-setup.exe` und `.AppImage` | `tauri-action` (`uploadUpdaterJson`) |
| alle | `SHA256SUMS.txt` über alle Dateien | |

Die Namen setzt `releaseAssetNamePattern` in `release.yml`. Linux baut auf 22.04, weil AppImage und `.deb` gegen die glibc der
Build-Maschine linken. Windows-Exe und Installer sind **nicht signiert** (SmartScreen warnt beim ersten Start). `tauri.windows.conf.json`
beschränkt die Windows-Bündel auf `nsis`.

## Kennungen

| Was | Wert |
|---|---|
| Repository | `github.com/SidereaSuite/SidereaLauncher` (öffentlich) |
| Bundle-ID | `de.kuhlmay.siderea.launcher` |
| Produktname | `Siderea Launcher` (Bündel `Siderea Launcher.app`) |
| Apple-Team | `75QWYYP7DB` (wie bei Show und Planets) |
| Exe (Windows/Linux) | `launcher-app` (Crate `launcher-app`) |

## Einmal einrichten: GitHub-Secrets

Entweder als **Organisations-Secrets** in `SidereaSuite` (mit Zugriff für `SidereaLauncher`) oder je Repository
(`gh secret set <NAME> --repo SidereaSuite/SidereaLauncher`). Ohne diese Secrets bricht der Release-Lauf vor dem langen Bau mit einer Liste
der fehlenden ab. Nichts davon gehört ins Repo. Zertifikat und App-Store-Connect-Schlüssel sind dieselben wie bei Show und Planets (sie
hängen am Team, nicht an der App).

| Secret | Inhalt |
|---|---|
| `APPLE_CERTIFICATE` | Zertifikat „Developer ID Application“ mit privatem Schlüssel als `.p12`, base64-kodiert |
| `APPLE_CERTIFICATE_PASSWORD` | Kennwort, mit dem die `.p12` beim Export geschützt wurde |
| `APPLE_SIGNING_IDENTITY` | Name des Zertifikats: `Developer ID Application: <Name> (75QWYYP7DB)` |
| `APPLE_API_KEY` | Schlüssel-ID des App-Store-Connect-API-Schlüssels (zehn Zeichen) |
| `APPLE_API_ISSUER` | Issuer-ID desselben Schlüssels (UUID) |
| `APPLE_API_KEY_CONTENT` | Inhalt der `AuthKey_<ID>.p8`, samt `-----BEGIN PRIVATE KEY-----`-Zeilen |

| `TAURI_SIGNING_PRIVATE_KEY` | Privater Schlüssel des Updaters (minisign), Inhalt der Datei `~/.tauri/siderea-launcher.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Kennwort dieses Schlüssels (Schlüsselbund-Eintrag `siderea-launcher-updater-key`) |

Die sechs Apple-Secrets liegen laut Philipp auf Organisationsebene, die beiden `TAURI_SIGNING_*` am Repository (Stand 2026-12-14). Die
Prüfung am Anfang des Release-Laufs (`create-release`) bricht ab, wenn eines der acht fehlt oder `tauri.conf.json` noch den Platzhalter-Schlüssel hat.

```bash
base64 -i Zertifikat.p12 | gh secret set APPLE_CERTIFICATE --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_CERTIFICATE_PASSWORD --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_SIGNING_IDENTITY --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_API_KEY --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_API_ISSUER --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_API_KEY_CONTENT --repo SidereaSuite/SidereaLauncher < AuthKey_XXXXXXXXXX.p8
```

## Selbstaktualisierung

Der Launcher aktualisiert sich selbst wie Siderea Show: das Tauri-Plugin `tauri-plugin-updater` liest beim Start (höchstens einmal am Tag,
nur wenn der Schalter „Beim Start nach Updates suchen“ in den Einstellungen an ist) und auf Knopfdruck („Nach Launcher-Updates suchen“ in den
Einstellungen) die Datei

    https://github.com/SidereaSuite/SidereaLauncher/releases/latest/download/latest.json

(`plugins.updater.endpoints` in `app/src-tauri/tauri.conf.json`). `latest.json` schreibt `tauri-action` beim Bau in den Entwurf; sie liegt erst
im Release, wenn Philipp den Entwurf **veröffentlicht** („latest“ gibt es nur für veröffentlichte Releases). Das Plugin prüft die Signatur des
Downloads gegen den öffentlichen Schlüssel `plugins.updater.pubkey` und ersetzt dann die App; danach startet `tauri-plugin-process` sie neu.

- **Schlüssel:** das Paar wurde mit `pnpm tauri signer generate -w ~/.tauri/siderea-launcher.key` erzeugt. Der öffentliche Teil steht in
  `tauri.conf.json` (Schlüssel-ID `8EBECDD8440AF7AD`, ein Test hält das fest), der private Teil und das Kennwort nur in den beiden Secrets, in der Datei
  und im Schlüsselbund. **Geht der private Schlüssel verloren, kann kein installierter Launcher mehr ein Update annehmen**; dann hilft nur eine
  neue Installation von Hand mit einem neuen Schlüssel. Der Schlüssel des Launchers ist ein anderer als der von Show und Planets.
- **Release-Overlay:** `app/src-tauri/tauri.release.conf.json` schaltet nur `bundle.createUpdaterArtifacts` ein; `release.yml` übergibt es mit
  `--config`, `ci.yml` und der lokale Bau nicht (sonst bräuchte jeder Bau den privaten Schlüssel).
- **Vollständigkeitsprüfung:** der Job „Checksums and completeness“ verlangt `latest.json` mit Eintrag und Signatur für `darwin-aarch64`, `darwin-x86_64`,
  `windows-x86_64` und `linux-x86_64` und der Version des Tags, dazu die `.app.tar.gz` und alle `.sig`-Dateien. Drei Jobs schreiben `latest.json` nacheinander;
  ein verlorener Schreibvorgang fällt dort auf.
- **Linux `.deb`** aktualisiert sich nicht selbst (die Paketverwaltung ist zuständig); der Dialog verweist dann auf die Release-Seite. Ein
  AppImage, die macOS-App und der Windows-Installer können es. Ein Debug-Build (`pnpm tauri dev`) sucht nie.
- **Der erste Launcher, der sich aktualisieren kann, ist 0.1.0.** Ein echtes Update lässt sich erst mit dem **zweiten** Release erproben
  (0.1.1 oder 0.2.0): eine installierte 0.1.0 muss es dann finden, laden, prüfen und sich ersetzen. Das ist lokal nicht möglich und noch nicht geschehen.

## Veröffentlichen

1. **Version setzen** in `Cargo.toml` (`[workspace.package]`), `app/package.json` und `app/src-tauri/tauri.conf.json`, überall dieselbe
   Nummer; danach `cargo update --workspace`. Der Release-Lauf bricht ab, wenn der Tag nicht zu allen dreien passt.
2. **Changelog:** in `app/CHANGELOG.md` den Abschnitt `## Unreleased` zu `## <version> — <JJJJ-MM-TT>` machen (mit `### English` und
   `### Deutsch`), darüber ein neuer leerer `## Unreleased`. Genau dieser Abschnitt wird der Text des Releases
   (`scripts/changelog-section.sh <version>` zeigt ihn).
3. **Prüfen**, wie die CI es tut: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `cd app && pnpm build && pnpm test && pnpm check:literals`.
4. **Committen und taggen:** ein Commit `[TASK] Release <version>`, dann `git tag -a v<version> -m "Siderea Launcher <version>"`.
5. **Pushen, nur nach Philipps OK:** `git push origin main v<version>`. Der Lauf startet nur, wenn die Repository-Variable
   `RELEASES_ENABLED` auf `true` steht: `gh variable set RELEASES_ENABLED --body true -R SidereaSuite/SidereaLauncher`.
6. **Entwurf prüfen:** alle Dateien der Tabelle da (auch `latest.json` und die `.sig`-Dateien), Text aus dem Changelog, `SHA256SUMS.txt` vorhanden. Das `.dmg` auf einem Mac laden und
   öffnen (`spctl -a -vv -t exec "/Applications/Siderea Launcher.app"` nennt „Notarized Developer ID“). Installer und AppImage zumindest starten.
7. **Veröffentlichen:** „Publish release“.

Ein Probelauf mit einer Vorabversion (`0.1.0-rc.1`) geht wie bei Show; danach Entwurf und Tag löschen (`gh release delete v0.1.0-rc.1 --cleanup-tag`).

## Lokal prüfen

```bash
cd app && pnpm tauri build --debug --no-bundle     # Ergebnis: target/debug/launcher-app (am 2026-12-14 auf macOS gebaut)
cd app && pnpm tauri build --bundles app           # unsigniertes Mac-Bündel: target/release/bundle/macos/Siderea Launcher.app
cd app && pnpm tauri build --debug --bundles app   # dasselbe als Debug-Bau: target/debug/bundle/macos/Siderea Launcher.app
```

Beide bauen **ohne** Updater-Dateien (kein `--config src-tauri/tauri.release.conf.json`, kein privater Schlüssel nötig).

## Lizenzhinweis

Der Hinweis auf die Lizenzen der Abhängigkeiten (GPL-3.0-or-later verlangt ihn) entsteht bei jedem Bau: `pnpm gen:licenses`
(`app/scripts/gen-licenses.ts`) liest die Rust-Crates mit `cargo about` (`about.toml`) und die npm-Pakete mit `pnpm licenses list --prod`
samt Lizenzdatei und schreibt `app/src/generated/licenses.json`. Die Datei ist nicht eingecheckt; `beforeBuildCommand` in `tauri.conf.json`
erzeugt sie vor `pnpm build`, CI und Release installieren dafür `cargo-about` (festgelegte Version). Der Launcher zeigt sie unter
Einstellungen → Lizenzhinweise. Lokal braucht `pnpm tauri build` `cargo install --locked cargo-about --features cli`; `pnpm dev` und die Tests laufen auch
ohne die Datei. Eine neue Lizenz kommt in `deny.toml` **und** `about.toml`.

## Offen

- **Die Selbstaktualisierung ist noch nie gegen ein echtes Release gelaufen**: weder die Signatur der Updater-Dateien noch `latest.json` noch der Ersatz
  der laufenden App. Erster echter Test: nach dem zweiten Release eine installierte 0.1.0 starten und das Update annehmen (auf allen drei Systemen).
- **Windows und Linux** sind nur mit Fakes getestet. Vor dem ersten Release: eine Installation, ein Update und ein Entfernen je System von
  Hand, mit `SIDEREA_LAUNCHER_SANDBOX` wo es geht. Das stille Verhalten des NSIS-Installers (`/S`, `_?=`-Deinstallation) ist nicht erprobt.
- **Windows-Signatur** fehlt (SmartScreen).
- **Siderea Stack** ist seit 0.4.0 installierbar (Feed und Schlüssel aus Stack 1.0.1). Die Namen im Katalog (`stack-app.exe`,
  `siderea-stack`, `/usr/bin/stack-app`) sind aus den Paketen von Stack 1.0.0 ausgelesen; Installieren, Aktualisieren und Entfernen von
  Stack sind wie bei den anderen Apps nur auf macOS von Hand geprüft.
