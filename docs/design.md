# Siderea Launcher — Fenster

Was zum Aufbau und Verhalten des Launcher-Fensters gehört. Farben, Schrift, Abstände, Radien, Dauern und die Bausteine
(Schaltfläche, Umschalter, Leisten, Dialog) sind **nicht** Sache dieser App, sondern des gemeinsamen Designs **Carbon** im
Schwesterrepository `SidereaDesign` (`DESIGN.md`); hier steht nur, wie der Launcher sie anordnet. Das Fenster zeichnet nur mit
Tokens aus `docs/design/tokens.css` und den Bausteinen aus `app/src/styles/base.css`.

Das freigegebene Bild ist das **Regal**: ein Regal aus Kacheln, eine je App.

## Fenster

- Etwa 1040 × 640, mindestens 720 × 480. Titelleiste und Menüleiste gehören dem Betriebssystem. Kein Menüleisten- oder Tray-Modus.
- Erscheinung: Carbon dunkel oder hell nach dem System (`data-theme` auf `<html>`, `app/src/logic/theme.ts`). Kein Rotlicht.
- Sprache: Deutsch oder Englisch nach der Systemsprache, Englisch sonst (`app/src/logic/i18n.ts`). Namen der Apps bleiben „Siderea Show“ usw.

## Aufbau (von oben nach unten)

1. **Werkzeugleiste** (`Toolbar.vue`): der vierzackige Stern der Marke, „Siderea“, der Umschalter **Alle / Installiert / Updates**,
   dann rechts die Schaltfläche **Nach Updates suchen** (während der Suche „Suche läuft …“ und gesperrt) und die Einstellungen als Symbolknopf.
2. **Seitentitel** „Siderea Suite“ mit **einer** Zeile darunter: wie viele Werkzeuge, wie viele installiert, wie viele mit Update.
3. **Regal** (`AppTile.vue`): ein Raster aus Kacheln, `repeat(auto-fill, minmax(…, 1fr))`. So viele Kacheln nebeneinander, wie bei der
   kleinsten Kachelbreite (`--tile-min` in `app/src/styles/tokens.css`) passen; zwei Kacheln bleiben Kacheln statt das Fenster zu füllen,
   bei vier steht in 1040 Pixeln Breite alles in einer Reihe.
4. **Statusleiste** in Mono: Anzahl Apps, installiert, Updates; rechts „Zuletzt geprüft …“ (oder „Noch nicht geprüft“, „Suche läuft …“).

## Die Kachel

Von oben nach unten: App-Symbol (die echte SVG der App aus `app/src/assets/app-icons/<id>.svg`, sonst der Stern), Name, Plattformen in
Mono, **ein** Satz Beschreibung (immer zwei Zeilen hoch, damit die Kacheln eines Regals bündig sind), die **Zustandszeile**, die
Zeilen **Installiert** und **Verfügbar** (Werte in Mono: Version und Datum), die Aktionen unten, darunter leise Nebenaktionen.

Der Zustand steht nie nur in Farbe, immer als Symbol **und** Wort:

| Zustand | Symbol / Wort | Aktionen |
|---|---|---|
| Update verfügbar | Pfeil nach unten, Akzent | **Aktualisieren** (primär), Öffnen; Was ist neu, Deinstallieren |
| Aktuell | Haken, `ok` | Öffnen; Was ist neu, Deinstallieren |
| Installiert (vor der ersten Prüfung) | Haken, gedämpft | Öffnen; Deinstallieren |
| Nicht installiert | gestrichelter Kreis, gedämpft | Installieren; Was ist neu |
| Installiert wird | „Wird geladen 42 %“ mit Fortschrittsbalken, dann „Signatur wird geprüft“, „Wird installiert“ | Abbrechen (nur beim Laden) |
| Wird entfernt | „Wird entfernt“ | — |
| Fehler | Warnsymbol, `danger`: „Fehlgeschlagen“ bzw. „Prüfung fehlgeschlagen“, darunter ein Satz, was los ist | Erneut versuchen (wiederholt genau das Fehlgeschlagene); Öffnen, wenn installiert |
| Als Paket installiert (Linux, `.deb`) | Paket, gedämpft; Hinweis „Updates kommen über die Paketverwaltung“ | Öffnen |
| Kein Build für dieses System | Sperre, gedämpft | — |
| Nur für iPhone / nicht für dieses System | Telefon bzw. Sperre | — |

Nur **eine** primäre Schaltfläche je Kachel (das Update). Installieren ist eine normale Schaltfläche.

## Verhalten

- **Prüfen:** beim Start (abschaltbar in den Einstellungen) und auf Knopfdruck. Jeder Feed einzeln: schlägt einer fehl, ist nur seine Kachel
  im Fehlerzustand. Eine erfolgreiche Prüfung räumt alte Fehler von Aktionen weg.
- **Installieren und Aktualisieren** laufen im Hintergrund; das Fenster bleibt bedienbar. Reihenfolge: laden, Signatur prüfen, installieren.
  Eine Signatur, die nicht stimmt, bricht ab, es wird nichts installiert. Abbrechen geht nur beim Laden.
- **Läuft die App, wird sie weder aktualisiert noch entfernt**: die Kachel zeigt „<App> läuft. Beende die App zuerst.“
- **Deinstallieren** fragt vorher (Dialog mit der sicheren Antwort fokussiert): macOS und Linux legen die App in den Papierkorb, Windows
  startet ihr Deinstallationsprogramm. Eigene Dateien bleiben.
- **Was ist neu:** Dialog mit den Versionshinweisen der verfügbaren Version in der Sprache des Fensters. Die Hinweise sind fremder Inhalt und
  werden nie als HTML gezeichnet (`app/src/logic/markdown.ts`); Links gehen nur mit `https://` und öffnen im Browser.
- **Einstellungen:** Prüfung beim Start (Schalter), Installationsordner (macOS, nur Anzeige), Version des Launchers, Lizenzhinweis.
- **Dialoge:** Esc und Klick auf den Hintergrund schließen; die Schaltfläche, die ohne Folgen ist, hat den Fokus.
- **Tastatur und Vorlesen:** alles ist mit Tab erreichbar, der Fokusring ist der Carbon-Ring; Zustandszeilen sind `role="status"`,
  der Balken ein `progressbar`.

## Texte

Nüchtern, in der Sprache der Astrofotografie, ohne Ausrufezeichen. Jeder Text steht in beiden Sprachen im Wörterbuch; ein fehlender
Schlüssel bricht den Build, ein Test prüft, dass beide Sprachen dieselben Platzhalter haben.
