/**
 * Zero-dependency i18n core plus the `useI18n` hook.
 *
 * The module is deliberately free of app imports (`@/…`) so
 * `tests/i18n.test.mjs` can import it directly through Node's type stripping:
 * the same `resolveLocale` and `translate` implementation that ships to users is
 * what the tests exercise.
 */
import { useSyncExternalStore } from "react";
import { zhCN, type MessageKey, type Messages } from "./zh-CN.ts";
import { enUS } from "./en-US.ts";

export type { MessageKey, Messages };

/** Persisted preference, mirroring `jdeck_core::model::Language`. */
export type Language = "system" | "zh-CN" | "en-US";
/** Concrete locale after resolving `system`. */
export type Locale = "zh-CN" | "en-US";

export type TranslationParams = Record<string, string | number>;

export const FALLBACK_LOCALE: Locale = "zh-CN";

export const dictionaries: Record<Locale, Messages> = {
  "zh-CN": zhCN,
  "en-US": enUS,
};

export const languages: readonly Language[] = ["system", "zh-CN", "en-US"];

export function isLanguage(value: unknown): value is Language {
  return typeof value === "string" && (languages as readonly string[]).includes(value);
}

/** Map any BCP 47 tag ("en-GB", "en_US.UTF-8", "zh-Hans-CN") to a bundled locale. */
export function resolveLocale(language: Language | undefined, navigatorLanguage?: string | null): Locale {
  if (language === "zh-CN" || language === "en-US") return language;
  const tag = (navigatorLanguage ?? "").trim().toLowerCase().replace(/_/g, "-");
  if (!tag) return FALLBACK_LOCALE;
  const primary = tag.split("-")[0];
  if (primary === "en") return "en-US";
  if (primary === "zh") return "zh-CN";
  return FALLBACK_LOCALE;
}

/** Replace `{name}` placeholders; unknown placeholders stay visible instead of turning into "undefined". */
export function formatMessage(template: string, params?: TranslationParams): string {
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = params[name];
    return value === undefined ? match : String(value);
  });
}

export function translate(locale: Locale, key: MessageKey, params?: TranslationParams): string {
  const messages = dictionaries[locale] ?? dictionaries[FALLBACK_LOCALE];
  return formatMessage(messages[key] ?? key, params);
}

let activeLanguage: Language = "system";
const listeners = new Set<() => void>();

export function setLanguage(language: Language): void {
  if (activeLanguage === language) return;
  activeLanguage = language;
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function currentNavigatorLanguage(): string | null {
  if (typeof navigator === "undefined") return null;
  return navigator.language ?? null;
}

/** Locale for code paths outside React (typed IPC errors, native command results). */
export function currentLocale(): Locale {
  return resolveLocale(activeLanguage, currentNavigatorLanguage());
}

/** Translate outside React. Components should prefer `useI18n()` so they re-render on changes. */
export function t(key: MessageKey, params?: TranslationParams): string {
  return translate(currentLocale(), key, params);
}

export interface I18n {
  locale: Locale;
  language: Language;
  t: (key: MessageKey, params?: TranslationParams) => string;
}

export function useI18n(): I18n {
  const language = useSyncExternalStore(subscribe, () => activeLanguage, () => activeLanguage);
  const locale = resolveLocale(language, currentNavigatorLanguage());
  return {
    locale,
    language,
    t: (key, params) => translate(locale, key, params),
  };
}
