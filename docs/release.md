# Release

Ein Tag `v<version>` baut Siderea Launcher für macOS, Windows und Linux, signiert und notarisiert die Mac-App und legt alles als
**Entwurf** (Draft) in GitHub Releases ab. Philipp prüft den Entwurf und veröffentlicht ihn. Der Ablauf steht in
`.github/workflows/release.yml`; geprüft wird bei jedem Push von `.github/workflows/ci.yml`. Es gibt eine Version für alle drei
Plattformen und nur Tags `v<version>`. Die Pipeline ist die von Siderea Show, **ohne alles, was zum Updater gehört**: der Launcher
aktualisiert sich noch nicht selbst (siehe „Offen“).

**Stand (2026-12-14): noch nie gelaufen.** Das Repository existiert noch nicht auf GitHub. `release.yml` und `ci.yml` sind mit `actionlint`
und durch Lesen geprüft, der Mac-Debug-Bau lokal. Windows und Linux sind noch nie gebaut worden, nicht einmal lokal.

## Was ein Release liefert

| Plattform | Dateien | Gebaut auf |
|---|---|---|
| macOS | `Siderea-Launcher_<version>_macOS-universal.dmg` (Apple Silicon und Intel), signiert und notarisiert | `macos-latest` |
| Windows | `…_Windows-x64-setup.exe` (NSIS) | `windows-latest` |
| Linux | `…_Linux-x64.AppImage` und `…_Linux-x64.deb` | `ubuntu-22.04` |
| alle | `SHA256SUMS.txt` über alle Dateien | |

Die Namen setzt `releaseAssetNamePattern` in `release.yml`. Linux baut auf 22.04, weil AppImage und `.deb` gegen die glibc der
Build-Maschine linken. Windows-Exe und Installer sind **nicht signiert** (SmartScreen warnt beim ersten Start). `tauri.windows.conf.json`
beschränkt die Windows-Bündel auf `nsis`.

## Kennungen

| Was | Wert |
|---|---|
| Repository | `github.com/SidereaSuite/SidereaLauncher` (öffentlich, noch nicht angelegt) |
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

Es gibt **keine** `TAURI_SIGNING_*`-Secrets: solange der Launcher keinen Updater hat, signiert der Bau keine Updater-Dateien.

```bash
base64 -i Zertifikat.p12 | gh secret set APPLE_CERTIFICATE --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_CERTIFICATE_PASSWORD --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_SIGNING_IDENTITY --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_API_KEY --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_API_ISSUER --repo SidereaSuite/SidereaLauncher
gh secret set APPLE_API_KEY_CONTENT --repo SidereaSuite/SidereaLauncher < AuthKey_XXXXXXXXXX.p8
```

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
6. **Entwurf prüfen:** alle Dateien der Tabelle da, Text aus dem Changelog, `SHA256SUMS.txt` vorhanden. Das `.dmg` auf einem Mac laden und
   öffnen (`spctl -a -vv -t exec "/Applications/Siderea Launcher.app"` nennt „Notarized Developer ID“). Installer und AppImage zumindest starten.
7. **Veröffentlichen:** „Publish release“.

Ein Probelauf mit einer Vorabversion (`0.1.0-rc.1`) geht wie bei Show; danach Entwurf und Tag löschen (`gh release delete v0.1.0-rc.1 --cleanup-tag`).

## Lokal prüfen

```bash
cd app && pnpm tauri build --debug --no-bundle     # Ergebnis: target/debug/launcher-app (am 2026-12-14 auf macOS gebaut)
cd app && pnpm tauri build --bundles app           # unsigniertes Mac-Bündel: target/release/bundle/macos/Siderea Launcher.app
```

## Offen

- **Selbstaktualisierung des Launchers.** Nicht angeschlossen, weil sie einen Schlüssel braucht, den nur Philipp anlegen kann. Schritte:
  1. `cd app && pnpm tauri signer generate -w ~/.tauri/siderea-launcher.key` (Kennwort nicht leer), den öffentlichen Schlüssel sichern, den privaten sichern.
  2. `tauri-plugin-updater` und `tauri-plugin-process` in `app/src-tauri/Cargo.toml` und `lib.rs` aufnehmen, `plugins.updater` (Endpunkt
     `https://github.com/SidereaSuite/SidereaLauncher/releases/latest/download/latest.json`, `pubkey`) in `tauri.conf.json`, eine Capability.
  3. `app/src-tauri/tauri.release.conf.json` mit `bundle.createUpdaterArtifacts: true` und `--config` in `release.yml`.
  4. Secrets `TAURI_SIGNING_PRIVATE_KEY` und `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, `uploadUpdaterJson: true` und die `latest.json`-Prüfung im Job
     „Checksums and completeness“ wieder aufnehmen (Vorlage: `SidereaShow/.github/workflows/release.yml`, `docs/release.md` dort).
  5. Oberfläche: eine Zeile in den Einstellungen und ein Dialog; Texte in `i18n.ts`.
- **Windows und Linux** sind nur mit Fakes getestet. Vor dem ersten Release: eine Installation, ein Update und ein Entfernen je System von
  Hand, mit `SIDEREA_LAUNCHER_SANDBOX` wo es geht. Das stille Verhalten des NSIS-Installers (`/S`, `_?=`-Deinstallation) ist nicht erprobt.
- **Windows-Signatur** fehlt (SmartScreen).
- **Lizenzhinweis der Abhängigkeiten** (`cargo about`, `about.toml` liegt bereit) wird noch nicht erzeugt oder angezeigt.
- Der Katalog nennt für Siderea Stack einen geratenen Windows-Exe-Namen (`Siderea Stack.exe`); Stack ist versteckt, bis es soweit ist.
