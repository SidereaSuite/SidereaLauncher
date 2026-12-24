# Changelog — Siderea Launcher

## Unreleased

## 0.4.0 — 2026-12-24

### English

- **Siderea Stack can be installed.** Siderea Stack 1.0.1 is no longer “Coming soon”: the launcher installs, updates, opens and removes it on macOS, Windows and Linux, and checks the signature of every download as for the other apps.

### Deutsch

- **Siderea Stack lässt sich installieren.** Siderea Stack 1.0.1 ist nicht mehr „Demnächst“: der Launcher installiert, aktualisiert, öffnet und entfernt es unter macOS, Windows und Linux und prüft wie bei den anderen Apps die Signatur jedes Downloads.

## 0.3.0 — 2026-12-15

### English

- **Settings now has a gear with its name.** The symbol was hard to tell from a sun; the button now reads “Settings” next to a clearer gear.
- **Licence notices.** Settings → “Show licence notices” lists the third-party packages in the launcher (Rust and npm) with their licence texts.
- **Siderea Search is shown as “iPhone only.”** The tile appears on every system, says that the app is in development and comes to the iPhone first; the App Store link will follow.

### Deutsch

- **Die Einstellungen haben ein Zahnrad mit Namen.** Das Symbol war kaum von einer Sonne zu unterscheiden; der Knopf heißt jetzt „Einstellungen“ neben einem deutlicheren Zahnrad.
- **Lizenzhinweise.** Unter Einstellungen → „Lizenzhinweise anzeigen“ stehen die Pakete von Drittanbietern im Launcher (Rust und npm) mit ihren Lizenztexten.
- **Siderea Search wird als „Nur für iPhone“ gezeigt.** Die Kachel erscheint auf jedem System, sagt, dass die App in Arbeit ist und zuerst für das iPhone kommt; der Link zum App Store folgt.

## 0.2.0 — 2026-12-14

### English

- **Siderea Stack is shown as “Coming soon.”** The tile appears next to Siderea Show and Siderea Planets (on macOS and Windows) but cannot be installed yet; it counts as a tool in the summary and never as an update.

### Deutsch

- **Siderea Stack wird als „Demnächst“ gezeigt.** Die Kachel erscheint neben Siderea Show und Siderea Planets (unter macOS und Windows), ist aber noch nicht zu installieren; in der Zusammenfassung zählt sie als Werkzeug und nie als Update.

## 0.1.0 — 2026-12-14

### English

- First version of the launcher: it shows the apps of the Siderea suite (Siderea Show and Siderea Planets), which of them are installed and in which version, and which have an update. Filter by All, Installed and Updates, and check for updates by hand or at start.
- **Install, update, open and uninstall** an app. Downloads are checked against the signature of the app before anything is installed, and a file that does not verify is never installed. Progress is shown on the tile and a download can be cancelled. An app that is running is not updated or removed; the launcher asks you to quit it first.
- **What’s new** shows the release notes of the available version in the language of the window.
- On macOS the app goes to `/Applications` (an app found in `~/Applications` is updated there) and an uninstall moves it to the Trash. On Windows the installer of the app runs silently and an uninstall runs its uninstaller. On Linux the AppImage is placed in the launcher’s own folder with a menu entry; an app installed as a `.deb` is shown, and its updates come through the package manager.
- **The launcher updates itself.** It looks for a new version of itself at start (at most once a day, with the same switch that checks the apps) and on demand in the settings. A new version opens a dialog with the release notes and **Install and restart**, **Later** or **Skip this version**; the update is checked against the launcher’s signature before it replaces the app. An installation that cannot update itself, such as a `.deb`, points to the release page instead.
- German and English, following the system language; dark and light, following the system appearance. The window uses Carbon, the shared design of the Siderea apps.

### Deutsch

- Erste Version des Launchers: Er zeigt die Apps der Siderea-Suite (Siderea Show und Siderea Planets), welche davon installiert sind und in welcher Version, und für welche ein Update vorliegt. Filter Alle, Installiert und Updates; die Suche nach Updates läuft von Hand oder beim Start.
- **Installieren, Aktualisieren, Öffnen und Deinstallieren** einer App. Downloads werden gegen die Signatur der App geprüft, bevor etwas installiert wird; eine Datei, die nicht stimmt, wird nie installiert. Der Fortschritt steht auf der Kachel, ein Download lässt sich abbrechen. Eine laufende App wird weder aktualisiert noch entfernt; der Launcher bittet darum, sie zu beenden.
- **Was ist neu** zeigt die Versionshinweise der verfügbaren Version in der Sprache des Fensters.
- Unter macOS kommt die App nach `/Applications` (eine App in `~/Applications` wird dort aktualisiert), und Deinstallieren legt sie in den Papierkorb. Unter Windows läuft das Installationsprogramm der App unauffällig, und Deinstallieren startet ihr Deinstallationsprogramm. Unter Linux liegt das AppImage im eigenen Ordner des Launchers mit einem Menüeintrag; eine App als `.deb` wird angezeigt, ihre Updates kommen über die Paketverwaltung.
- **Der Launcher aktualisiert sich selbst.** Er sucht beim Start (höchstens einmal am Tag, mit demselben Schalter, der die Apps prüft) und auf Wunsch in den Einstellungen nach einer neuen Version seiner selbst. Eine neue Version öffnet einen Dialog mit den Versionshinweisen und **Installieren und neu starten**, **Später** oder **Version überspringen**; das Update wird gegen die Signatur des Launchers geprüft, bevor es die App ersetzt. Eine Installation, die sich nicht selbst ersetzen kann (etwa ein `.deb`), verweist stattdessen auf die Release-Seite.
- Deutsch und Englisch nach der Systemsprache, dunkel und hell nach dem System. Das Fenster nutzt Carbon, das gemeinsame Design der Siderea-Apps.
