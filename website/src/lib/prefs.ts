import { isLocale, resolveLocale, type Locale } from "../i18n/index.ts";
import { detectPlatform, type Platform } from "./github.ts";

/** Theme + locale persistence. Wrapped in try/catch: private mode can throw. */
export type Theme = "dark" | "light";

export const LOCALE_KEY = "jdeck.website.locale";
export const THEME_KEY = "jdeck.website.theme";

function readStorage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

export function readTheme(): Theme {
  try {
    return readStorage()?.getItem(THEME_KEY) === "light" ? "light" : "dark";
  } catch {
    return "dark";
  }
}

export function saveTheme(theme: Theme): void {
  try {
    readStorage()?.setItem(THEME_KEY, theme);
  } catch {
    /* 忽略隐私模式下的写入失败 */
  }
}

/** Stored choice wins, otherwise the browser language decides (Chinese fallback). */
export function readLocale(): Locale {
  try {
    const stored = readStorage()?.getItem(LOCALE_KEY);
    if (isLocale(stored)) return stored;
  } catch {
    /* fall through to navigator */
  }
  return resolveLocale(typeof navigator === "undefined" ? null : navigator.language);
}

export function saveLocale(locale: Locale): void {
  try {
    readStorage()?.setItem(LOCALE_KEY, locale);
  } catch {
    /* 忽略隐私模式下的写入失败 */
  }
}

export function detectOs(): Platform {
  if (typeof navigator === "undefined") return "other";
  return detectPlatform(navigator.userAgent, navigator.platform);
}
