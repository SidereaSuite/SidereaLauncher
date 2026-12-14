// The window follows the system: Carbon dark or light (data-theme on <html>). There is no red-light mode in the launcher.

export type DataTheme = "dark" | "light";

export function themeFor(systemDark: boolean): DataTheme {
  return systemDark ? "dark" : "light";
}

/** Puts the theme of the system on <html> and keeps it in step when the system changes it. */
export function followSystemTheme(): void {
  const query = window.matchMedia("(prefers-color-scheme: dark)");
  const apply = (): void => {
    document.documentElement.dataset.theme = themeFor(query.matches);
  };
  apply();
  query.addEventListener("change", apply);
}
