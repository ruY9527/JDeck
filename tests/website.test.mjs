import { test } from "node:test";
import assert from "node:assert/strict";
import { zh } from "../website/src/i18n/zh.ts";
import { en } from "../website/src/i18n/en.ts";
import {
  DEFAULT_LOCALE,
  dictionaries,
  formatMessage,
  isLocale,
  resolveLocale,
  translate,
} from "../website/src/i18n/index.ts";
import {
  FALLBACK_VERSION,
  classifyAsset,
  detectPlatform,
  fallbackRelease,
  fetchLatestRelease,
  fetchStars,
  formatBytes,
  formatStars,
  parseRelease,
  selectDownloads,
} from "../website/src/lib/github.ts";

const zhKeys = Object.keys(zh).sort();
const enKeys = Object.keys(en).sort();

const placeholders = (value) => new Set([...value.matchAll(/\{(\w+)\}/g)].map((match) => match[1]));

const okJson = (payload) => async () => ({ ok: true, json: async () => payload });
const offline = async () => {
  throw new Error("network down");
};

const LIVE_PAYLOAD = {
  tag_name: "v0.4.0",
  name: "JDeck v0.4.0",
  html_url: "https://github.com/ruY9527/JDeck/releases/tag/v0.4.0",
  published_at: "2026-11-01T10:00:00Z",
  assets: [
    { name: "JDeck_0.4.0_x64-setup.exe", browser_download_url: "https://example.test/nsis", size: 2_100_000 },
    { name: "JDeck_0.4.0_x64_en-US.msi", browser_download_url: "https://example.test/msi", size: 3_500_000 },
    {
      name: "JDeck_0.4.0_x86_64-pc-windows-msvc_portable_abcd1234.zip",
      browser_download_url: "https://example.test/zip",
      size: 3_100_000,
    },
    { name: "JDeck_0.4.0_aarch64.dmg", browser_download_url: "https://example.test/arm", size: 6_400_000 },
    { name: "JDeck_0.4.0_x64.dmg", browser_download_url: "https://example.test/intel", size: 6_500_000 },
    { name: "JDeck_0.4.0_universal.dmg", browser_download_url: "https://example.test/universal", size: 11_000_000 },
    { name: "JDeck_0.4.0_x64-setup.exe.sig", browser_download_url: "https://example.test/sig", size: 400 },
    { name: "SHA256SUMS.txt", browser_download_url: "https://example.test/sums", size: 200 },
    { name: "jdeck-0.4.0-source.tar.gz", browser_download_url: "https://example.test/src", size: 1_000_000 },
  ],
};

// ---------------------------------------------------------------- i18n ----

test("website dictionaries ship the exact same key set", () => {
  const onlyChinese = zhKeys.filter((key) => !(key in en));
  const onlyEnglish = enKeys.filter((key) => !(key in zh));
  assert.deepEqual(onlyChinese, [], `keys missing from en.ts: ${onlyChinese.join(", ")}`);
  assert.deepEqual(onlyEnglish, [], `keys missing from zh.ts: ${onlyEnglish.join(", ")}`);
  assert.equal(zhKeys.length, enKeys.length);
  assert.ok(zhKeys.length >= 200, `expected a complete website dictionary, found ${zhKeys.length} keys`);
});

test("no website string is empty, padded or unbalanced", () => {
  for (const [locale, messages] of Object.entries(dictionaries)) {
    for (const [key, value] of Object.entries(messages)) {
      assert.equal(typeof value, "string", `${locale}/${key} must be a string`);
      assert.ok(value.trim().length > 0, `${locale}/${key} must not be empty`);
      assert.equal(value, value.trim(), `${locale}/${key} must not be padded`);
      assert.equal(
        (value.match(/\{/g) ?? []).length,
        (value.match(/\}/g) ?? []).length,
        `${locale}/${key} has unbalanced placeholders: ${value}`,
      );
    }
  }
});

test("placeholders match across languages", () => {
  for (const key of zhKeys) {
    const chinese = [...placeholders(zh[key])].sort();
    const english = [...placeholders(en[key])].sort();
    assert.deepEqual(english, chinese, `${key}: zh=${chinese} en=${english}`);
  }
});

test("the English website copy leaves no Chinese characters behind", () => {
  const leftovers = Object.entries(en)
    .filter(([, value]) => /[\u4e00-\u9fff]/.test(value))
    .map(([key]) => key);
  assert.deepEqual(leftovers, [], `untranslated website keys: ${leftovers.join(", ")}`);
});

test("locale resolution and translation behave predictably", () => {
  assert.equal(DEFAULT_LOCALE, "zh");
  assert.equal(resolveLocale("zh-CN"), "zh");
  assert.equal(resolveLocale("zh-Hans-CN"), "zh");
  assert.equal(resolveLocale("en_GB"), "en");
  assert.equal(resolveLocale("de-DE"), "zh");
  assert.equal(resolveLocale(null), "zh");
  assert.equal(resolveLocale(""), "zh");
  assert.equal(isLocale("zh"), true);
  assert.equal(isLocale("en"), true);
  for (const value of ["EN", "cn", "", null, undefined, 1]) assert.equal(isLocale(value), false);

  assert.equal(translate("zh", "nav.download"), "下载");
  assert.equal(translate("en", "nav.download"), "Download");
  assert.equal(translate("en", "hero.pill", { version: "0.3.0" }).includes("v0.3.0"), true);
  assert.equal(formatMessage("v{version} · {missing}", { version: "0.3.0" }), "v0.3.0 · {missing}");
  assert.equal(formatMessage("plain"), "plain");
});

// ------------------------------------------------------------- releases ----

test("asset classification respects os, architecture and installer kind", () => {
  assert.deepEqual(classifyAsset("JDeck_0.3.0_x64-setup.exe"), { os: "windows", arch: "x64", kind: "nsis" });
  assert.deepEqual(classifyAsset("JDeck_0.3.0_x64_en-US.msi"), { os: "windows", arch: "x64", kind: "msi" });
  assert.deepEqual(classifyAsset("JDeck_0.3.0_x86_64-pc-windows-msvc_portable_abcd.zip"), {
    os: "windows",
    arch: "x64",
    kind: "portable",
  });
  assert.deepEqual(classifyAsset("JDeck_0.3.0_aarch64.dmg"), { os: "macos", arch: "arm64", kind: "dmg" });
  assert.deepEqual(classifyAsset("JDeck_0.3.0_arm64.dmg"), { os: "macos", arch: "arm64", kind: "dmg" });
  assert.deepEqual(classifyAsset("JDeck_0.3.0_x64.dmg"), { os: "macos", arch: "x64", kind: "dmg" });
  assert.deepEqual(classifyAsset("JDeck_0.3.0_universal.dmg"), { os: "macos", arch: "universal", kind: "dmg" });

  for (const ignored of [
    "JDeck_0.3.0_x64-setup.exe.sig",
    "SHA256SUMS.txt",
    "jdeck-0.3.0-source.tar.gz",
    "JDeck.dmg",
    "notes.md",
  ]) {
    assert.equal(classifyAsset(ignored), null, `${ignored} must not be treated as an installer`);
  }
});

test("the built-in fallback release covers every download slot", () => {
  assert.equal(fallbackRelease.version, FALLBACK_VERSION);
  assert.equal(fallbackRelease.assets.length, 6);
  for (const asset of fallbackRelease.assets) {
    assert.ok(
      asset.url.startsWith(`https://github.com/ruY9527/JDeck/releases/download/v${FALLBACK_VERSION}/`),
      `unexpected fallback url: ${asset.url}`,
    );
  }

  const slots = selectDownloads(fallbackRelease);
  assert.equal(slots.windows.nsis?.kind, "nsis");
  assert.equal(slots.windows.msi?.kind, "msi");
  assert.equal(slots.windows.portable?.kind, "portable");
  assert.equal(slots.macos.arm64?.arch, "arm64");
  assert.equal(slots.macos.x64?.arch, "x64");
  assert.equal(slots.macos.universal?.arch, "universal");
});

test("selectDownloads matches windows kinds and macOS architectures", () => {
  const release = parseRelease(LIVE_PAYLOAD);
  assert.ok(release);
  assert.equal(release.version, "0.4.0");
  assert.equal(release.assets.length, 6, "signatures, checksums and source archives are filtered out");

  const slots = selectDownloads(release);
  assert.equal(slots.windows.nsis?.url, "https://example.test/nsis");
  assert.equal(slots.windows.msi?.url, "https://example.test/msi");
  assert.equal(slots.windows.portable?.url, "https://example.test/zip");
  assert.equal(slots.macos.arm64?.url, "https://example.test/arm");
  assert.equal(slots.macos.x64?.url, "https://example.test/intel");
  assert.equal(slots.macos.universal?.url, "https://example.test/universal");
});

test("parseRelease rejects payloads it cannot use", () => {
  assert.equal(parseRelease(null), null);
  assert.equal(parseRelease({}), null);
  assert.equal(parseRelease({ tag_name: "nightly" }), null);
  assert.equal(parseRelease({ tag_name: "" }), null);
  assert.equal(parseRelease("nope"), null);

  const withoutAssets = parseRelease({ tag_name: "v1.2.3" });
  assert.ok(withoutAssets);
  assert.deepEqual(withoutAssets.assets, []);
  assert.equal(withoutAssets.url, "https://github.com/ruY9527/JDeck/releases/tag/v1.2.3");
});

test("a failing network request falls back to the bundled v0.3.0 data", async () => {
  const result = await fetchLatestRelease({ fetcher: offline, timeoutMs: 20 });
  assert.equal(result.source, "fallback");
  assert.equal(result.release.version, FALLBACK_VERSION);
  assert.equal(result.release.assets.length, 6);

  const notFound = await fetchLatestRelease({
    fetcher: async () => ({ ok: false, json: async () => ({}) }),
    timeoutMs: 20,
  });
  assert.equal(notFound.source, "fallback");
  assert.equal(notFound.release.version, FALLBACK_VERSION);

  const garbage = await fetchLatestRelease({ fetcher: okJson({ unexpected: true }), timeoutMs: 20 });
  assert.equal(garbage.source, "fallback");
  assert.equal(garbage.release.version, FALLBACK_VERSION);
});

test("a healthy GitHub response is used verbatim", async () => {
  const result = await fetchLatestRelease({ fetcher: okJson(LIVE_PAYLOAD), timeoutMs: 20 });
  assert.equal(result.source, "live");
  assert.equal(result.release.version, "0.4.0");
  assert.equal(result.release.tag, "v0.4.0");
  assert.equal(result.release.publishedAt, "2026-11-01T10:00:00Z");
  assert.equal(selectDownloads(result.release).windows.nsis?.size, 2_100_000);
});

test("star counts degrade to null instead of breaking the navbar", async () => {
  assert.equal(await fetchStars({ fetcher: okJson({ stargazers_count: 4321 }), timeoutMs: 20 }), 4321);
  assert.equal(await fetchStars({ fetcher: okJson({ stargazers_count: "many" }), timeoutMs: 20 }), null);
  assert.equal(await fetchStars({ fetcher: okJson({}), timeoutMs: 20 }), null);
  assert.equal(await fetchStars({ fetcher: okJson([1, 2, 3]), timeoutMs: 20 }), null);
  assert.equal(await fetchStars({ fetcher: offline, timeoutMs: 20 }), null);
  assert.equal(await fetchStars({ fetcher: async () => ({ ok: false, json: async () => ({}) }), timeoutMs: 20 }), null);
});

// -------------------------------------------------------------- display ----

test("platform sniffing prefers Windows and macOS only", () => {
  assert.equal(detectPlatform("Mozilla/5.0 (Windows NT 10.0; Win64; x64)", "Win32"), "windows");
  assert.equal(detectPlatform("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", "MacIntel"), "macos");
  assert.equal(detectPlatform("Mozilla/5.0 (X11; Linux x86_64)", "Linux x86_64"), "other");
  assert.equal(detectPlatform(undefined, undefined), "other");
});

test("byte and star formatting stays compact", () => {
  assert.equal(formatBytes(0), "—");
  assert.equal(formatBytes(2_086_700), "2.0 MB");
  assert.equal(formatBytes(512), "512 B");
  assert.equal(formatStars(999), "999");
  assert.equal(formatStars(4321), "4.3k");
  assert.equal(formatStars(12_345), "12k");
});
