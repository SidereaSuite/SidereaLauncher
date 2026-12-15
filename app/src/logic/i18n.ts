// The texts of the window in English and German. A small dictionary instead of a library: the keys are typed, so a text that is missing
// in one language, or a key that does not exist, fails the build. English is the fallback for every other system language.

export type Lang = "en" | "de";

const en = {
  "app.name": "Siderea",
  "page.title": "Siderea Suite",

  "filter.label": "Show",
  "filter.all": "All",
  "filter.installed": "Installed",
  "filter.updates": "Updates",
  "toolbar.check": "Check for updates",
  "toolbar.checking": "Checking…",
  "toolbar.settings": "Settings",

  "summary": "{apps} for astrophotography: {installed}, {updates}.",
  "count.apps.one": "{n} tool",
  "count.apps.other": "{n} tools",
  "count.installed.zero": "none installed",
  "count.installed.one": "{n} installed",
  "count.installed.other": "{n} installed",
  "count.updates.zero": "no updates",
  "count.updates.one": "{n} update available",
  "count.updates.other": "{n} updates available",

  "status.apps.one": "{n} app",
  "status.apps.other": "{n} apps",
  "status.installed": "{n} installed",
  "status.updates.one": "{n} update",
  "status.updates.other": "{n} updates",
  "status.checkedAt": "Last checked {time}",
  "status.neverChecked": "Not checked yet",
  "status.checking": "Checking…",

  "empty.installed": "Nothing is installed yet.",
  "empty.updates": "Everything is up to date.",

  "platform.macos": "macOS",
  "platform.windows": "Windows",
  "platform.linux": "Linux",
  "platform.iphone": "iPhone",

  "row.installed": "Installed",
  "row.available": "Available",

  "state.updateAvailable": "Update available",
  "state.upToDate": "Up to date",
  "state.installed": "Installed",
  "state.notInstalled": "Not installed",
  "state.downloading": "Downloading",
  "state.verifying": "Checking signature",
  "state.installing": "Installing",
  "state.removing": "Removing",
  "state.failed": "Failed",
  "state.checkFailed": "Check failed",
  "state.iphoneOnly": "Only for iPhone",
  "state.notForSystem": "Not available for {system}",
  "state.systemPackage": "Installed as a package",
  "state.noBuild": "No build for this system",
  "state.comingSoon": "Coming soon",

  "hint.systemPackage": "Updates come through the package manager.",
  "hint.comingSoon": "{name} is in development and will come to the launcher soon.",
  "hint.iphoneSoon": "{name} is in development and comes to the iPhone first. The App Store link will follow.",

  "action.install": "Install",
  "action.update": "Update",
  "action.open": "Open",
  "action.uninstall": "Uninstall",
  "action.cancel": "Cancel",
  "action.retry": "Retry",
  "action.whatsNew": "What’s new",
  "action.releases": "All releases",
  "action.close": "Close",

  "error.network": "Could not reach GitHub. Check the connection.",
  "error.feed": "The release information could not be read.",
  "error.noBuild": "This release has no build for this system.",
  "error.signature": "The signature of the download did not match. Nothing was installed.",
  "error.running": "{name} is running. Quit it first.",
  "error.cancelled": "Cancelled.",
  "error.permissionDenied": "No permission to write to the install folder.",
  "error.install": "Installing failed.",
  "error.notInstalled": "The app is not installed.",
  "error.systemPackage": "Installed through the package manager. Update it there.",
  "error.unknownApp": "This app is not in the catalogue.",
  "error.busy": "Another action on this app is still running.",
  "error.io": "A file could not be written.",
  "error.unsupported": "Not available on this system.",

  "notes.title": "What’s new in {name} {version}",
  "notes.empty": "There are no release notes.",

  "confirm.uninstall.title": "Remove {name}?",
  "confirm.uninstall.trash": "{name} is moved to the Trash. Your own files stay where they are.",
  "confirm.uninstall.installer": "The uninstaller of {name} runs. Your own files stay where they are.",

  "settings.title": "Settings",
  "settings.autoCheck": "Check for updates when the launcher starts (apps and the launcher itself)",
  "settings.installFolder": "Install folder",
  "settings.version": "Launcher version",
  "settings.licence": "Siderea Launcher is free software under the GPL-3.0-or-later.",
  "settings.licences": "Show licence notices",
  "licences.title": "Third-party licences",
  "licences.intro": "Siderea Launcher contains software by others. These are the packages with their licence texts.",
  "licences.count": "Packages: {count}",
  "licences.noText": "No licence file came with these packages; the licence is named above.",
  "licences.missing": "This version has no licence notice built in (a development build). The released versions have it.",
  "update.title": "Siderea Launcher {version} is available",
  "update.current": "You have version {version}.",
  "update.notes": "What’s new",
  "update.noNotes": "This release has no notes.",
  "update.install": "Install and restart",
  "update.later": "Later",
  "update.skip": "Skip this version",
  "update.unsupported": "This installation cannot update itself. Download the new version instead.",
  "update.releasePage": "Open the release page",
  "update.busy": "An app is being installed or removed. Install the update when that is done.",
  "update.downloading": "Downloading…",
  "update.downloadingPercent": "Downloading… {percent} %",
  "update.installing": "Installing…",
  "update.failed": "Could not install the update: {detail}",
  "settings.checkLauncher": "Check for launcher updates",
  "settings.checkingLauncher": "Checking…",
  "settings.launcherUpToDate": "Siderea Launcher is up to date.",
  "settings.launcherCheckFailed": "No update information could be fetched. Check your internet connection or try again later.",
} as const;

export type Key = keyof typeof en;

const de: Record<Key, string> = {
  "app.name": "Siderea",
  "page.title": "Siderea Suite",

  "filter.label": "Anzeigen",
  "filter.all": "Alle",
  "filter.installed": "Installiert",
  "filter.updates": "Updates",
  "toolbar.check": "Nach Updates suchen",
  "toolbar.checking": "Suche läuft …",
  "toolbar.settings": "Einstellungen",

  "summary": "{apps} für Astrofotografie: {installed}, {updates}.",
  "count.apps.one": "{n} Werkzeug",
  "count.apps.other": "{n} Werkzeuge",
  "count.installed.zero": "keines installiert",
  "count.installed.one": "{n} installiert",
  "count.installed.other": "{n} installiert",
  "count.updates.zero": "keine Updates",
  "count.updates.one": "{n} Update verfügbar",
  "count.updates.other": "{n} Updates verfügbar",

  "status.apps.one": "{n} App",
  "status.apps.other": "{n} Apps",
  "status.installed": "{n} installiert",
  "status.updates.one": "{n} Update",
  "status.updates.other": "{n} Updates",
  "status.checkedAt": "Zuletzt geprüft {time}",
  "status.neverChecked": "Noch nicht geprüft",
  "status.checking": "Suche läuft …",

  "empty.installed": "Noch nichts installiert.",
  "empty.updates": "Alles ist aktuell.",

  "platform.macos": "macOS",
  "platform.windows": "Windows",
  "platform.linux": "Linux",
  "platform.iphone": "iPhone",

  "row.installed": "Installiert",
  "row.available": "Verfügbar",

  "state.updateAvailable": "Update verfügbar",
  "state.upToDate": "Aktuell",
  "state.installed": "Installiert",
  "state.notInstalled": "Nicht installiert",
  "state.downloading": "Wird geladen",
  "state.verifying": "Signatur wird geprüft",
  "state.installing": "Wird installiert",
  "state.removing": "Wird entfernt",
  "state.failed": "Fehlgeschlagen",
  "state.checkFailed": "Prüfung fehlgeschlagen",
  "state.iphoneOnly": "Nur für iPhone",
  "state.notForSystem": "Nicht für {system} verfügbar",
  "state.systemPackage": "Als Paket installiert",
  "state.noBuild": "Kein Build für dieses System",
  "state.comingSoon": "Demnächst",

  "hint.systemPackage": "Updates kommen über die Paketverwaltung.",
  "hint.comingSoon": "{name} ist in Arbeit und kommt bald in den Launcher.",
  "hint.iphoneSoon": "{name} ist in Arbeit und kommt zuerst für das iPhone. Der Link zum App Store folgt.",

  "action.install": "Installieren",
  "action.update": "Aktualisieren",
  "action.open": "Öffnen",
  "action.uninstall": "Deinstallieren",
  "action.cancel": "Abbrechen",
  "action.retry": "Erneut versuchen",
  "action.whatsNew": "Was ist neu",
  "action.releases": "Alle Versionen",
  "action.close": "Schließen",

  "error.network": "GitHub ist nicht erreichbar. Prüfe die Verbindung.",
  "error.feed": "Die Versionsangaben konnten nicht gelesen werden.",
  "error.noBuild": "Diese Version hat keinen Build für dieses System.",
  "error.signature": "Die Signatur des Downloads stimmt nicht. Es wurde nichts installiert.",
  "error.running": "{name} läuft. Beende die App zuerst.",
  "error.cancelled": "Abgebrochen.",
  "error.permissionDenied": "Keine Berechtigung für den Installationsordner.",
  "error.install": "Die Installation ist fehlgeschlagen.",
  "error.notInstalled": "Die App ist nicht installiert.",
  "error.systemPackage": "Über die Paketverwaltung installiert. Aktualisiere sie dort.",
  "error.unknownApp": "Diese App steht nicht im Katalog.",
  "error.busy": "Eine andere Aktion für diese App läuft noch.",
  "error.io": "Eine Datei konnte nicht geschrieben werden.",
  "error.unsupported": "Auf diesem System nicht verfügbar.",

  "notes.title": "Neu in {name} {version}",
  "notes.empty": "Es gibt keine Versionshinweise.",

  "confirm.uninstall.title": "{name} entfernen?",
  "confirm.uninstall.trash": "{name} kommt in den Papierkorb. Deine eigenen Dateien bleiben, wo sie sind.",
  "confirm.uninstall.installer": "Das Deinstallationsprogramm von {name} läuft. Deine eigenen Dateien bleiben, wo sie sind.",

  "settings.title": "Einstellungen",
  "settings.autoCheck": "Beim Start nach Updates suchen (Apps und Launcher selbst)",
  "settings.installFolder": "Installationsordner",
  "settings.version": "Version des Launchers",
  "settings.licence": "Siderea Launcher ist freie Software unter der GPL-3.0-or-later.",
  "settings.licences": "Lizenzhinweise anzeigen",
  "licences.title": "Lizenzen von Drittanbietern",
  "licences.intro": "Siderea Launcher enthält Software von anderen. Hier stehen die Pakete mit ihren Lizenztexten.",
  "licences.count": "Pakete: {count}",
  "licences.noText": "Zu diesen Paketen lag keine Lizenzdatei bei; die Lizenz steht oben.",
  "licences.missing": "In dieser Version ist kein Lizenzhinweis eingebaut (Entwicklungsstand). Die veröffentlichten Versionen enthalten ihn.",
  "update.title": "Siderea Launcher {version} ist verfügbar",
  "update.current": "Du hast Version {version}.",
  "update.notes": "Was ist neu",
  "update.noNotes": "Diese Version hat keine Versionshinweise.",
  "update.install": "Installieren und neu starten",
  "update.later": "Später",
  "update.skip": "Version überspringen",
  "update.unsupported": "Diese Installation kann sich nicht selbst aktualisieren. Lade stattdessen die neue Version herunter.",
  "update.releasePage": "Release-Seite öffnen",
  "update.busy": "Gerade wird eine App installiert oder entfernt. Installiere das Update, wenn das fertig ist.",
  "update.downloading": "Wird geladen …",
  "update.downloadingPercent": "Wird geladen … {percent} %",
  "update.installing": "Wird installiert …",
  "update.failed": "Das Update konnte nicht installiert werden: {detail}",
  "settings.checkLauncher": "Nach Launcher-Updates suchen",
  "settings.checkingLauncher": "Suche läuft …",
  "settings.launcherUpToDate": "Siderea Launcher ist aktuell.",
  "settings.launcherCheckFailed": "Es konnten keine Versionsangaben geladen werden. Prüfe die Internetverbindung oder versuche es später noch einmal.",
};

export const dictionaries: Record<Lang, Record<Key, string>> = { en, de };

export type Params = Record<string, string | number>;

/** The text for `key`, with `{name}` placeholders filled from `params`. */
export function t(lang: Lang, key: Key, params: Params = {}): string {
  return dictionaries[lang][key].replace(/\{(\w+)\}/g, (placeholder, name: string) => {
    const value = params[name];
    return value === undefined ? placeholder : String(value);
  });
}

/** Keys that come in forms for a count: `<base>.one`, `<base>.other` and, for some, `<base>.zero`. */
export type PluralBase = Key extends infer K ? (K extends `${infer B}.other` ? B : never) : never;

/** The form of `base` for `n`: `.zero` when there is one and n is 0, `.one` for 1, else `.other`. */
export function plural(lang: Lang, base: PluralBase, n: number): string {
  const zero = `${base}.zero` as Key;
  const form = n === 0 && zero in en ? zero : n === 1 ? (`${base}.one` as Key) : (`${base}.other` as Key);
  return t(lang, form, { n });
}

/** The language of the window for the languages the system prefers (`navigator.languages`): German for German, else English. */
export function detectLanguage(preferred: readonly string[]): Lang {
  for (const tag of preferred) {
    const language = tag.toLowerCase().split("-")[0];
    if (language === "de") return "de";
    if (language === "en") return "en";
  }
  return "en";
}

export function systemLanguage(): Lang {
  return detectLanguage(typeof navigator === "undefined" ? [] : navigator.languages ?? [navigator.language]);
}
