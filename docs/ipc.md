# Schnittstelle zwischen Fenster und Shell

Das Frontend (`app/src/api.ts`) ruft Commands der Rust-Shell (`app/src-tauri/src/lib.rs`) und hört auf ein Ereignis. Die Shell ist dünn: sie
packt Argumente, führt den `Engine` aus `launcher-core` auf einem Arbeitsthread aus (Installieren blockiert Minuten) und gibt das Ergebnis zurück.
Alle Namen sind camelCase auf der JavaScript-Seite (`invoke("install_app", { id })` schreibt `id`; die Felder der Antworten heißen
`managedBySystem`, `supportedHere` …). Die Typen stehen in `app/src/types.ts`.

## Commands

| Command | Argumente | Antwort | Zweck |
|---|---|---|---|
| `list_apps` | – | `AppInfo[]` | Die gezeigten Apps (nicht `hidden`) mit dem, was installiert ist, und dem Ergebnis der letzten Prüfung. Schnell, kein Netz. |
| `check_updates` | – | `AppInfo[]` | Liest die Feeds aller gezeigten Apps (parallel), merkt sich die Zeit der Prüfung. Ein Feed, der fehlschlägt, setzt nur `checkError` seiner App. Eine App mit `comingSoon` wird nie geprüft. |
| `install_app` | `id` | `AppInfo` | Installiert oder aktualisiert. Lädt den Feed neu, lädt die Datei, prüft die Signatur, installiert. Meldet `install-progress`. Für eine App mit `comingSoon` antwortet er mit `unsupported`. |
| `cancel_install` | `id` | – | Setzt die Abbruchmarke; der Download stoppt beim nächsten Stück und `install_app` antwortet mit `cancelled`. |
| `open_app` | `id` | – | Startet die installierte App. |
| `uninstall_app` | `id` | `AppInfo` | Papierkorb (macOS, Linux) bzw. Deinstallationsprogramm (Windows). |
| `get_settings` | – | `Settings` | `os`, `installFolder` (nur macOS), `autoCheck`, `lastChecked` (Sekunden seit 1970). |
| `set_auto_check` | `autoCheck` | `Settings` | Prüfung beim Start an oder aus. Gilt für die Apps **und** für den Launcher selbst. |
| `update_install_supported` | – | `bool` | Ob sich diese Installation selbst ersetzen kann: nie im Debug-Build, unter Linux nur als AppImage (ein `.deb` gehört der Paketverwaltung). `app/src-tauri/src/update_commands.rs`. |

Zu jeder App höchstens eine Aktion gleichzeitig; eine zweite antwortet mit `busy`.

**`AppInfo.comingSoon`** (`catalog.json`: `"comingSoon": true`): die App wird gezeigt, ist aber noch nicht zu installieren, weil sie noch keinen Feed
und keinen Schlüssel hat (Siderea Stack von 0.2.0 bis 0.3.0; seit 0.4.0 ist Stack installierbar). Sie wird nie gegen einen Feed geprüft (kein Netz, kein `checkError`, `available` bleibt `null`,
`updateAvailable` bleibt `false`) und `install_app` lehnt sie ab; was installiert ist, wird wie bei jeder App erkannt, damit sie sich öffnen lässt.
Ein Eintrag, der gezeigt wird (nicht `hidden`), braucht Feed und Schlüssel, außer er ist `comingSoon`. Ein Launcher 0.1.0 kennt Stack nicht und
einer vor 0.4.0 bietet es nicht an, weil der Katalog in die App einkompiliert ist und nie zur Laufzeit geladen wird.

Eine iPhone-App (`"kind": "ios"`, Siderea Search) ist ebenfalls `comingSoon`, bis es sie im App Store gibt. `supportedHere` ist auf jedem System `false`; das Fenster
listet sie trotzdem auf jedem System (`appsForThisSystem`), mit der Kachel „Nur für iPhone“ und einem Hinweis, dass der Link zum App Store folgt. Der
Katalog hat dafür `storeUrl` vorgesehen; der Link und der Knopf dazu kommen mit dem Store-Eintrag.

**Fehler** kommen als Objekt `{ code, detail }` (`ErrorDto`). `code` ist einer von `network`, `feed`, `noBuild`, `signature`, `running`,
`cancelled`, `permissionDenied`, `install`, `notInstalled`, `systemPackage`, `unknownApp`, `busy`, `io`, `unsupported`; das Fenster macht daraus
einen Satz (`app/src/logic/errors.ts`), `detail` ist der technische Text für einen Fehlerbericht.

## Selbstaktualisierung des Launchers

Sie läuft **nicht** über `launcher-core`, sondern über die Plugins `tauri-plugin-updater` und `tauri-plugin-process`, die das Fenster direkt
aufruft (`@tauri-apps/plugin-updater`, `@tauri-apps/plugin-process`, in `app/src/api.ts`); die Capability `updater` (`capabilities/updater.json`)
erlaubt `updater:default`, `process:allow-restart` und `core:resources:allow-close` (für `Update.close()`). Das Plugin liest `latest.json` aus
`plugins.updater.endpoints`, prüft die Signatur gegen `plugins.updater.pubkey` und installiert. Im `Backend` (`app/src/types.ts`) sind es
`checkSelfUpdate()` (liefert `UpdateOffer` oder `null`; wirft, wenn der Feed nicht erreichbar ist), `selfUpdateSupported()` (der Command oben)
und `relaunch()`. Ablauf und Regeln: `app/src/selfUpdate.ts` und `app/src/logic/updates.ts`; die Notizen der Version (`### English` /
`### Deutsch`) trennt `splitNotes`. Gemerkt werden im `localStorage` des Fensters nur die Zeit der letzten Prüfung und die übersprungene Version.

## Ereignis

`install-progress`, Nutzlast `{ id, phase, received, total }`:

- `phase`: `downloading`, `verifying` oder `installing`
- `received`, `total`: Bytes; `total` ist `null`, wenn der Server keine Länge nennt und in den Phasen nach dem Laden
- beim Laden höchstens zehnmal pro Sekunde, der erste und der letzte Stand immer

## Demo-Backend

Läuft die Seite **nicht** in Tauri (ein normaler Browser auf dem Vite-Port), antwortet statt der Shell das Demo-Backend
(`app/src/demo.ts`): Beispieldaten und eine Installation, die mit Fortschritt abläuft. So lässt sich das Fenster ansehen und
fotografieren, ohne die Shell. `cd app && pnpm dev`, dann `http://localhost:1440/?scenario=…&lang=…`:

| Parameter | Werte | Wirkung |
|---|---|---|
| `scenario` | `default` | Show mit Update, Planets aktuell |
| | `fresh` | Show, Planets und Stack 1.0.1, alle nicht installiert |
| | `all` | acht Kacheln, jeder Zustand: Update, aktuell, Stack nicht installiert, **eine Demo-App als „Demnächst“**, nicht installiert, **installiert gerade** (bleibt bei 40 %, bis man abbricht), Fehler (Prüfung fehlgeschlagen), nur iPhone |
| | `update` | wie `default`, dazu öffnet sich nach etwa zwei Sekunden der Dialog „Siderea Launcher 0.2.0 ist verfügbar“; „Installieren und neu starten“ läuft mit Fortschritt ab, der „Neustart“ lädt die Seite neu und der Launcher ist danach aktuell |
| | `update-deb` | wie `update`, aber die Installation kann sich nicht selbst aktualisieren (Hinweis und Link zur Release-Seite, der Knopf ist gesperrt) |
| `lang` | `en`, `de` | überschreibt die Systemsprache (nur im Demo-Backend) |

In jedem Szenario außer `fresh` findet auch „Nach Launcher-Updates suchen“ in den Einstellungen die Version 0.2.0 und öffnet den Dialog; in `fresh`
meldet es „Siderea Launcher ist aktuell.“ Das Demo-Backend schreibt nichts auf die Platte (die Prüfzeit liegt nur im Speicher, damit jedes Laden wieder
sucht); ein Neuladen setzt alles zurück. Die Erscheinung folgt dem System des Browsers.

## Sandbox

`SIDEREA_LAUNCHER_SANDBOX=<Ordner>` beim Start der App (`pnpm tauri dev`) legt alle Orte, in die der Launcher schreibt, unter diesen Ordner
(`Config::sandboxed`): `Applications/` und `UserApplications/` (macOS), `data/` (Downloads, `state.json`, unter Linux die AppImages) und
`desktop-entries/` (Linux). Prozesse und Papierkorb sind die echten, aber angefasst wird nur, was unter dem Ordner liegt.
Ohne die Variable gilt `Config::system()`: `/Applications`, `~/Applications`, der Datenordner des Nutzers (`siderea-launcher/`).
