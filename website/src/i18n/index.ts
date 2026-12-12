/**
 * Website i18n core — deliberately React-free so `tests/website.test.mjs` can
 * import it directly through Node's type stripping, exercising the very same
 * `resolveLocale` / `translate` implementation that ships to the browser.
 */
import { zh, type MessageKey, type Messages } from "./zh.ts";
import { en } from "./en.ts";

export type { MessageKey, Messages };

export type Locale = "zh" | "en";
export type TranslationParams = Record<string, string | number>;
export type TFunction = (key: MessageKey, params?: TranslationParams) => string;

/** Chinese is the richest dictionary and the project's primary audience. */
export const DEFAULT_LOCALE: Locale = "zh";
export const LOCALES: readonly Locale[] = ["zh", "en"];

export const dictionaries: Record<Locale, Messages> = { zh, en };

export function isLocale(value: unknown): value is Locale {
  return value === "zh" || value === "en";
}

/**
 * Map any BCP 47 tag ("zh-Hans-CN", "en_US.UTF-8", "en-GB") onto a bundled
 * locale, falling back to Chinese for everything else.
 */
export function resolveLocale(tag?: string | null): Locale {
  const normalized = (tag ?? "").trim().toLowerCase().replace(/_/g, "-");
  if (!normalized) return DEFAULT_LOCALE;
  const primary = normalized.split("-")[0];
  if (primary === "zh") return "zh";
  if (primary === "en") return "en";
  return DEFAULT_LOCALE;
}

/** Replace `{name}` placeholders; unknown names stay visible instead of becoming "undefined". */
export function formatMessage(template: string, params?: TranslationParams): string {
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (match, name: string) => {
    const value = params[name];
    return value === undefined ? match : String(value);
  });
}

export function translate(locale: Locale, key: MessageKey, params?: TranslationParams): string {
  const messages = dictionaries[locale] ?? dictionaries[DEFAULT_LOCALE];
  return formatMessage(messages[key] ?? key, params);
}

export function createTranslator(locale: Locale): TFunction {
  return (key, params) => translate(locale, key, params);
}

/** Human label for a locale, used by the navbar switch. */
export function localeLabel(locale: Locale): string {
  return locale === "zh" ? "中" : "EN";
}
