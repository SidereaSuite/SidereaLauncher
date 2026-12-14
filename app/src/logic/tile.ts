// What a tile shows and offers, derived from the facts about the app and the operation under way. Pure: the component only draws it.

import type { AppInfo, ErrorInfo, Phase, Progress } from "../types";
import { percent } from "./format";

/** The last thing the window did to an app: running (with progress) or failed. */
export interface Operation {
  type: "install" | "uninstall" | "open";
  progress?: Progress;
  failed?: ErrorInfo;
}

export type ActionId = "install" | "update" | "open" | "uninstall" | "cancel" | "retry" | "whatsNew";

export interface TileAction {
  id: ActionId;
  primary: boolean;
}

interface Base {
  /** The buttons at the bottom of the tile. */
  actions: TileAction[];
  /** The quiet links below them. */
  extras: TileAction[];
}

export type Tile = Base &
  (
    | { kind: "notInstalled" | "upToDate" | "updateAvailable" | "installed" | "noBuild" | "iphoneOnly" | "notForSystem" | "systemPackage" | "comingSoon" }
    | { kind: "working"; phase: Phase; percent: number | null; updating: boolean }
    | { kind: "removing" }
    | { kind: "error"; error: ErrorInfo; source: "check" | "action"; retry: "install" | "uninstall" | "open" | "check" }
  );

const action = (id: ActionId, primary = false): TileAction => ({ id, primary });

export function deriveTile(app: AppInfo, operation: Operation | undefined): Tile {
  const empty: Base = { actions: [], extras: [] };

  if (operation?.failed) {
    return {
      kind: "error",
      error: operation.failed,
      source: "action",
      retry: operation.type,
      actions: [action("retry")],
      extras: [],
    };
  }
  if (operation?.type === "uninstall") return { kind: "removing", ...empty };
  if (operation?.type === "install") {
    const progress = operation.progress;
    const phase = progress?.phase ?? "downloading";
    return {
      kind: "working",
      phase,
      percent: progress && phase === "downloading" ? percent(progress.received, progress.total) : null,
      updating: app.installed !== null,
      actions: phase === "downloading" ? [action("cancel")] : [],
      extras: [],
    };
  }

  if (!app.supportedHere) return { kind: app.kind === "ios" ? "iphoneOnly" : "notForSystem", ...empty };

  // Shown, but not for installing: no feed, no update, no notes. If it happens to be on the machine, it can be opened.
  if (app.comingSoon) return { kind: "comingSoon", actions: app.installed ? [action("open")] : [], extras: [] };

  const notes = app.available === null ? [] : [action("whatsNew")];
  const installed = app.installed;

  if (installed?.managedBySystem) {
    return { kind: "systemPackage", actions: [action("open")], extras: notes };
  }
  const installedExtras = [...notes, action("uninstall")];

  if (app.checkError) {
    return {
      kind: "error",
      error: app.checkError,
      source: "check",
      retry: "check",
      actions: [action("retry"), ...(installed ? [action("open")] : [])],
      extras: installed ? [action("uninstall")] : [],
    };
  }
  if (installed) {
    if (app.updateAvailable) return { kind: "updateAvailable", actions: [action("update", true), action("open")], extras: installedExtras };
    return { kind: app.available === null ? "installed" : "upToDate", actions: [action("open")], extras: installedExtras };
  }
  if (app.available !== null && !app.available.installable) return { kind: "noBuild", ...empty };
  return { kind: "notInstalled", actions: [action("install")], extras: notes };
}
