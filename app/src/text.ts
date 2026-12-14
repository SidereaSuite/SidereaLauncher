// The language of the window and the `t` bound to it. The system language decides; in the demo (a plain browser) `?lang=de` overrides it
// so both languages can be looked at.

import { inTauri } from "./api";
import { t, systemLanguage, type Key, type Lang, type Params } from "./logic/i18n";

function chooseLanguage(): Lang {
  if (!inTauri() && typeof window !== "undefined") {
    const forced = new URLSearchParams(window.location.search).get("lang");
    if (forced === "de" || forced === "en") return forced;
  }
  return systemLanguage();
}

export const lang: Lang = chooseLanguage();

export function tr(key: Key, params?: Params): string {
  return t(lang, key, params);
}
