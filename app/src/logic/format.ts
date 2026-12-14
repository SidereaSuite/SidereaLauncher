// Formatting of what the tiles show: dates, times, versions, percentages. Pure, so the tests fix the language and the time zone.

import type { Lang } from "./i18n";

/** `7 Dec 2026` / `07.12.2026`: the day a version was published. `null` for a missing or unreadable date. */
export function formatDate(iso: string | null, lang: Lang, timeZone?: string): string | null {
  if (iso === null) return null;
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return null;
  return new Intl.DateTimeFormat(lang, { dateStyle: "medium", timeZone }).format(date);
}

/** Date and time of the last check, from seconds since the Unix epoch. */
export function formatDateTime(epochSeconds: number, lang: Lang, timeZone?: string): string {
  return new Intl.DateTimeFormat(lang, { dateStyle: "medium", timeStyle: "short", timeZone }).format(new Date(epochSeconds * 1000));
}

/** `1.1.0 · 7 Dec 2026`, or just the version when the date is unknown. */
export function versionWithDate(version: string, isoDate: string | null, lang: Lang, timeZone?: string): string {
  const date = formatDate(isoDate, lang, timeZone);
  return date === null ? version : `${version} · ${date}`;
}

/** Whole percent of `received` in `total`, or `null` when the total is unknown or zero. Never above 100. */
export function percent(received: number, total: number | null): number | null {
  if (total === null || total <= 0) return null;
  return Math.min(100, Math.floor((received / total) * 100));
}
