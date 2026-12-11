import { test } from "node:test";
import assert from "node:assert/strict";
import { zhCN } from "../src/i18n/zh-CN.ts";
import { enUS } from "../src/i18n/en-US.ts";
import {
  FALLBACK_LOCALE,
  dictionaries,
  formatMessage,
  isLanguage,
  resolveLocale,
  translate,
} from "../src/i18n/index.ts";

const zhKeys = Object.keys(zhCN).sort();
const enKeys = Object.keys(enUS).sort();

const placeholders = (value) => new Set([...value.matchAll(/\{(\w+)\}/g)].map((match) => match[1]));

test("both dictionaries ship the exact same key set", () => {
  const onlyChinese = zhKeys.filter((key) => !(key in enUS));
  const onlyEnglish = enKeys.filter((key) => !(key in zhCN));
  assert.deepEqual(onlyChinese, [], `keys missing from en-US: ${onlyChinese.join(", ")}`);
  assert.deepEqual(onlyEnglish, [], `keys missing from zh-CN: ${onlyEnglish.join(", ")}`);
  assert.equal(zhKeys.length, enKeys.length);
  assert.ok(zhKeys.length >= 180, `expected a complete dictionary, found ${zhKeys.length} keys`);
});

test("no dictionary value is empty, padded or unbalanced", () => {
  for (const [locale, messages] of Object.entries(dictionaries)) {
    for (const [key, value] of Object.entries(messages)) {
      assert.equal(typeof value, "string", `${locale}/${key} must be a string`);
      assert.ok(value.trim().length > 0, `${locale}/${key} must not be empty`);
      assert.equal(value, value.trim(), `${locale}/${key} must not be padded with spaces`);
      const opens = (value.match(/\{/g) ?? []).length;
      const closes = (value.match(/\}/g) ?? []).length;
      assert.equal(opens, closes, `${locale}/${key} has unbalanced placeholders: ${value}`);
    }
  }
});

test("placeholders match one to one across languages", () => {
  for (const key of zhKeys) {
    const chinese = [...placeholders(zhCN[key])].sort();
    const english = [...placeholders(enUS[key])].sort();
    assert.deepEqual(english, chinese, `${key} placeholders differ: zh=${chinese} en=${english}`);
  }
});

test("the English dictionary leaves no Chinese UI copy behind", () => {
  // The language picker intentionally shows each language in its own script.
  const nativeLanguageNames = new Set(["settings.language.zhCN"]);
  const leftover = Object.entries(enUS)
    .filter(([key, value]) => !nativeLanguageNames.has(key) && /[\u4e00-\u9fff]/.test(value))
    .map(([key]) => key);
  assert.deepEqual(leftover, [], `untranslated keys: ${leftover.join(", ")}`);
});

test("resolveLocale honours explicit choices, system tags and the documented fallback", () => {
  assert.equal(resolveLocale("zh-CN", "en-US"), "zh-CN");
  assert.equal(resolveLocale("en-US", "zh-CN"), "en-US");
  assert.equal(resolveLocale("system", "en-US"), "en-US");
  assert.equal(resolveLocale("system", "en_US.UTF-8"), "en-US");
  assert.equal(resolveLocale("system", "en-GB"), "en-US");
  assert.equal(resolveLocale("system", "zh-CN"), "zh-CN");
  assert.equal(resolveLocale("system", "zh-Hans-CN"), "zh-CN");
  assert.equal(resolveLocale("system", "fr-FR"), FALLBACK_LOCALE);
  assert.equal(resolveLocale("system", null), FALLBACK_LOCALE);
  assert.equal(resolveLocale("system", ""), FALLBACK_LOCALE);
  assert.equal(resolveLocale(undefined, "en-US"), "en-US");
  assert.equal(FALLBACK_LOCALE, "zh-CN");
  assert.equal(resolveLocale("system", "  EN-us  "), "en-US");
});

test("isLanguage rejects unknown persisted values", () => {
  for (const value of ["system", "zh-CN", "en-US"]) assert.equal(isLanguage(value), true);
  for (const value of ["zh", "EN-us", "", null, undefined, 1]) assert.equal(isLanguage(value), false);
});

test("translate substitutes parameters and keeps unknown placeholders visible", () => {
  assert.equal(translate("en-US", "installed.list.count", { count: 3 }), "3 JDKs");
  assert.equal(translate("zh-CN", "installed.list.count", { count: 3 }), "3 个 JDK");
  assert.equal(
    translate("en-US", "projects.new.recommended", { major: 21, source: "build.gradle" }),
    "Recommends Java 21 · build.gradle",
  );
  assert.equal(formatMessage("v{version} · {missing}", { version: "0.3.0" }), "v0.3.0 · {missing}");
  assert.equal(formatMessage("no parameters"), "no parameters");
  assert.equal(translate("en-US", "app.nav.settings"), "Settings");
  assert.equal(translate("zh-CN", "app.nav.settings"), "设置");
});

test("every key resolves to a non-empty string in both locales", () => {
  for (const key of zhKeys) {
    for (const locale of ["zh-CN", "en-US"]) {
      assert.ok(translate(locale, key).length > 0, `${locale}/${key}`);
    }
  }
});
