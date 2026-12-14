// The shapes the Rust shell sends (docs/ipc.md). Field names are the camelCase of the Rust structs.

export type Platform = "macos" | "windows" | "linux" | "iphone";
export type OsName = "macos" | "windows" | "linux";
export type AppKind = "desktop" | "ios";

export type ErrorCode =
  | "network"
  | "feed"
  | "noBuild"
  | "signature"
  | "running"
  | "cancelled"
  | "permissionDenied"
  | "install"
  | "notInstalled"
  | "systemPackage"
  | "unknownApp"
  | "busy"
  | "io"
  | "unsupported";

export interface ErrorInfo {
  code: ErrorCode;
  /** The technical text, for a bug report. */
  detail: string;
}

export interface Localized {
  en: string;
  de: string;
}

export interface InstalledInfo {
  version: string;
  location: string;
  /** Installed through the package manager: no update and no removal from here. */
  managedBySystem: boolean;
}

export interface AvailableInfo {
  version: string;
  /** ISO 8601, as the feed gives it. */
  pubDate: string | null;
  notes: Localized;
  /** There is a file for this system. */
  installable: boolean;
}

export interface AppInfo {
  id: string;
  name: string;
  description: Localized;
  kind: AppKind;
  platforms: Platform[];
  /** The app is built for the system the launcher runs on. */
  supportedHere: boolean;
  /** Shown, but not installable yet: the app has no release feed. Never checked, never offered. */
  comingSoon: boolean;
  homepage: string;
  releasesUrl: string;
  storeUrl: string | null;
  installed: InstalledInfo | null;
  available: AvailableInfo | null;
  checkError: ErrorInfo | null;
  updateAvailable: boolean;
}

export type Phase = "downloading" | "verifying" | "installing";

export interface Progress {
  id: string;
  phase: Phase;
  received: number;
  total: number | null;
}

export interface Settings {
  os: OsName;
  installFolder: string | null;
  autoCheck: boolean;
  /** Seconds since the Unix epoch. */
  lastChecked: number | null;
}

/** A new version of the launcher itself, as the updater plugin found it, with the two steps that fetch and install it. */
export interface UpdateOffer {
  version: string;
  /** The release notes as the release has them (`### English` and `### Deutsch` sections); empty when there are none. */
  notes: string;
  /** Downloads the update and checks its signature; `onProgress` gets the share done (0..1), or null while the size is not known. */
  download(onProgress: (fraction: number | null) => void): Promise<void>;
  /** Installs what was downloaded. On Windows this ends the app, so it comes last before `relaunch`. */
  install(): Promise<void>;
  /** Lets go of what the plugin holds for this update; called when the dialog closes without installing. */
  close(): Promise<void> | void;
}

/** Everything the window asks of the shell. `api.ts` has the real one and the demo one. */
export interface Backend {
  listApps(): Promise<AppInfo[]>;
  checkUpdates(): Promise<AppInfo[]>;
  installApp(id: string): Promise<AppInfo>;
  cancelInstall(id: string): Promise<void>;
  openApp(id: string): Promise<void>;
  uninstallApp(id: string): Promise<AppInfo>;
  getSettings(): Promise<Settings>;
  setAutoCheck(autoCheck: boolean): Promise<Settings>;
  /** Hears the progress of installations; returns the function that stops listening. */
  onProgress(handler: (progress: Progress) => void): Promise<() => void>;
  openUrl(url: string): Promise<void>;
  /** Asks the release feed of the launcher; null when this version is the newest. Rejects when the feed cannot be reached. */
  checkSelfUpdate(): Promise<UpdateOffer | null>;
  /** Whether this installation can replace itself (false for a Linux `.deb` and for a development build). */
  selfUpdateSupported(): Promise<boolean>;
  /** Starts the launcher again, after an update. */
  relaunch(): Promise<void>;
}
