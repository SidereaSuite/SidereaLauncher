# Schnittstelle zwischen Fenster und Shell

Das Frontend (`app/src/api.ts`) ruft Commands der Rust-Shell (`app/src-tauri/src/lib.rs`) und hört auf ein Ereignis. Die Shell ist dünn: sie
packt Argumente, führt den `Engine` aus `launcher-core` auf einem Arbeitsthread aus (Installieren blockiert Minuten) und gibt das Ergebnis zurück.
Alle Namen sind camelCase auf der JavaScript-Seite (`invoke("install_app", { id })` schreibt `id`; die Felder der Antworten heißen
`managedBySystem`, `supportedHere` …). Die Typen stehen in `app/src/types.ts`.

## Commands

| Command | Argumente | Antwort | Zweck |
|---|---|---|---|
| `list_apps` | – | `AppInfo[]` | Die gezeigten Apps (nicht `hidden`) mit dem, was installiert ist, und dem Ergebnis der letzten Prüfung. Schnell, kein Netz. |
| `check_updates` | – | `AppInfo[]` | Liest die Feeds aller gezeigten Apps (parallel), merkt sich die Zeit der Prüfung. Ein Feed, der fehlschlägt, setzt nur `checkError` seiner App. |
| `install_app` | `id` | `AppInfo` | Installiert oder aktualisiert. Lädt den Feed neu, lädt die Datei, prüft die Signatur, installiert. Meldet `install-progress`. |
| `cancel_install` | `id` | – | Setzt die Abbruchmarke; der Download stoppt beim nächsten Stück und `install_app` antwortet mit `cancelled`. |
| `open_app` | `id` | – | Startet die installierte App. |
| `uninstall_app` | `id` | `AppInfo` | Papierkorb (macOS, Linux) bzw. Deinstallationsprogramm (Windows). |
| `get_settings` | – | `Settings` | `os`, `installFolder` (nur macOS), `autoCheck`, `lastChecked` (Sekunden seit 1970). |
| `set_auto_check` | `autoCheck` | `Settings` | Prüfung beim Start an oder aus. |

Zu jeder App höchstens eine Aktion gleichzeitig; eine zweite antwortet mit `busy`.

**Fehler** kommen als Objekt `{ code, detail }` (`ErrorDto`). `code` ist einer von `network`, `feed`, `noBuild`, `signature`, `running`,
`cancelled`, `permissionDenied`, `install`, `notInstalled`, `systemPackage`, `unknownApp`, `busy`, `io`, `unsupported`; das Fenster macht daraus
einen Satz (`app/src/logic/errors.ts`), `detail` ist der technische Text für einen Fehlerbericht.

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
| | `fresh` | beide nicht installiert |
| | `all` | sechs Kacheln, jeder Zustand: Update, aktuell, nicht installiert, **installiert gerade** (bleibt bei 40 %, bis man abbricht), Fehler (Prüfung fehlgeschlagen), nur iPhone |
| `lang` | `en`, `de` | überschreibt die Systemsprache (nur im Demo-Backend) |

Das Demo-Backend schreibt nichts auf die Platte; ein Neuladen setzt alles zurück. Die Erscheinung folgt dem System des Browsers.

## Sandbox

`SIDEREA_LAUNCHER_SANDBOX=<Ordner>` beim Start der App (`pnpm tauri dev`) legt alle Orte, in die der Launcher schreibt, unter diesen Ordner
(`Config::sandboxed`): `Applications/` und `UserApplications/` (macOS), `data/` (Downloads, `state.json`, unter Linux die AppImages) und
`desktop-entries/` (Linux). Prozesse und Papierkorb sind die echten, aber angefasst wird nur, was unter dem Ordner liegt.
Ohne die Variable gilt `Config::system()`: `/Applications`, `~/Applications`, der Datenordner des Nutzers (`siderea-launcher/`).
