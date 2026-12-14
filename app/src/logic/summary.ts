// The sentences built from counts: the line under the page title and the status bar.

import type { Counts } from "./filter";
import { formatDateTime } from "./format";
import { plural, t, type Lang } from "./i18n";

/** `2 tools for astrophotography. 1 installed, 1 update available.` */
export function summaryLine(counts: Counts, lang: Lang): string {
  return t(lang, "summary", {
    apps: plural(lang, "count.apps", counts.apps),
    installed: plural(lang, "count.installed", counts.installed),
    updates: plural(lang, "count.updates", counts.updates),
  });
}

/** The pieces of the status bar, in the order they are shown. */
export function statusParts(counts: Counts, lastChecked: number | null, checking: boolean, lang: Lang, timeZone?: string): string[] {
  const checked = checking
    ? t(lang, "status.checking")
    : lastChecked === null
      ? t(lang, "status.neverChecked")
      : t(lang, "status.checkedAt", { time: formatDateTime(lastChecked, lang, timeZone) });
  return [
    plural(lang, "status.apps", counts.apps),
    t(lang, "status.installed", { n: counts.installed }),
    plural(lang, "status.updates", counts.updates),
    checked,
  ];
}
