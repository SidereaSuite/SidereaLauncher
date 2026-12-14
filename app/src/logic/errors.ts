// Turns what an invoke rejects with into an `ErrorInfo`, and an `ErrorInfo` into the sentence the window shows.

import type { ErrorCode, ErrorInfo } from "../types";
import { t, type Key, type Lang } from "./i18n";

const CODES: readonly ErrorCode[] = [
  "network",
  "feed",
  "noBuild",
  "signature",
  "running",
  "cancelled",
  "permissionDenied",
  "install",
  "notInstalled",
  "systemPackage",
  "unknownApp",
  "busy",
  "io",
  "unsupported",
];

/** What an invoke rejected with: the shell sends `{ code, detail }`; anything else is shown as a plain failure. */
export function toErrorInfo(rejection: unknown): ErrorInfo {
  if (typeof rejection === "object" && rejection !== null) {
    const { code, detail } = rejection as { code?: unknown; detail?: unknown };
    if (typeof code === "string" && (CODES as readonly string[]).includes(code)) {
      return { code: code as ErrorCode, detail: typeof detail === "string" ? detail : "" };
    }
  }
  return { code: "install", detail: typeof rejection === "string" ? rejection : String(rejection) };
}

/** The sentence for an error. `name` is the app, for the one message that names it. */
export function errorMessage(error: ErrorInfo, name: string, lang: Lang): string {
  return t(lang, `error.${error.code}` satisfies Key, { name });
}
