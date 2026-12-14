// The filter of the toolbar and the counts of the summary line and the status bar.

import type { AppInfo } from "../types";

export type Filter = "all" | "installed" | "updates";

export const FILTERS: readonly Filter[] = ["all", "installed", "updates"];

// A system has its own installer, so the shelf only lists what runs on this one.
export function appsForThisSystem(apps: readonly AppInfo[]): AppInfo[] {
  return apps.filter((app) => app.supportedHere);
}

export function filterApps(apps: readonly AppInfo[], filter: Filter): AppInfo[] {
  switch (filter) {
    case "all":
      return [...apps];
    case "installed":
      return apps.filter((app) => app.installed !== null);
    case "updates":
      return apps.filter((app) => app.updateAvailable);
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
    updates: apps.filter((app) => app.updateAvailable).length,
  };
}
