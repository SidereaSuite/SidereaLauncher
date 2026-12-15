// The filter of the toolbar and the counts of the summary line and the status bar.

import type { AppInfo } from "../types";

export type Filter = "all" | "installed" | "updates";

export const FILTERS: readonly Filter[] = ["all", "installed", "updates"];

// A system has its own installer, so the shelf only lists what runs on this one. An iPhone app is listed on every system: its tile
// says "only for iPhone" (and, while it is not out, that it is coming), so nobody looks for it in vain.
export function appsForThisSystem(apps: readonly AppInfo[]): AppInfo[] {
  return apps.filter((app) => app.supportedHere || app.kind === "ios");
}

// An app that is coming soon has no release, so it never counts as an update.
const isUpdate = (app: AppInfo): boolean => app.updateAvailable && !app.comingSoon;

export function filterApps(apps: readonly AppInfo[], filter: Filter): AppInfo[] {
  switch (filter) {
    case "all":
      return [...apps];
    case "installed":
      return apps.filter((app) => app.installed !== null);
    case "updates":
      return apps.filter((app) => isUpdate(app));
  }
}

export interface Counts {
  apps: number;
  installed: number;
  updates: number;
}

export function countApps(apps: readonly AppInfo[]): Counts {
  return {
    apps: apps.length,
    installed: apps.filter((app) => app.installed !== null).length,
    updates: apps.filter(isUpdate).length,
  };
}
