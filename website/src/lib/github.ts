/**
 * GitHub release data layer for the marketing site.
 *
 * Rules it has to respect:
 *  - never block first paint (callers render fallback data immediately),
 *  - never throw on network errors, rate limits, HTML error pages or odd JSON,
 *  - always map assets by OS *and* architecture, so a macOS visitor is never
 *    offered a Windows installer.
 */

export const REPO = "ruY9527/JDeck";
export const REPO_URL = `https://github.com/${REPO}`;
export const RELEASES_URL = `${REPO_URL}/releases`;
export const API_RELEASE_URL = `https://api.github.com/repos/${REPO}/releases/latest`;
export const API_REPO_URL = `https://api.github.com/repos/${REPO}`;
export const FALLBACK_VERSION = "0.4.0";
export const FALLBACK_RELEASE_URL = `${RELEASES_URL}/tag/v${FALLBACK_VERSION}`;

export type AssetOs = "windows" | "macos";
export type AssetArch = "x64" | "arm64" | "universal";
export type AssetKind = "nsis" | "msi" | "portable" | "dmg";
export type Platform = AssetOs | "other";

export interface ReleaseAsset {
  name: string;
  url: string;
  size: number;
  os: AssetOs;
  arch: AssetArch;
  kind: AssetKind;
}

export interface Release {
  version: string;
  tag: string;
  name: string;
  url: string;
  publishedAt: string | null;
  assets: ReleaseAsset[];
}

export interface ReleaseResult {
  release: Release;
  /** `live` only when GitHub answered with a usable payload. */
  source: "live" | "fallback";
}

export interface Downloads {
  windows: { nsis?: ReleaseAsset; msi?: ReleaseAsset; portable?: ReleaseAsset };
  macos: { arm64?: ReleaseAsset; x64?: ReleaseAsset; universal?: ReleaseAsset };
}

export interface FetcherInit {
  signal?: AbortSignal;
  headers?: Record<string, string>;
}

export interface FetcherResponse {
  ok: boolean;
  json: () => Promise<unknown>;
}

export type Fetcher = (input: string, init?: FetcherInit) => Promise<FetcherResponse>;

const FALLBACK_ASSETS: ReadonlyArray<{ name: string; size: number }> = [
  { name: `JDeck_${FALLBACK_VERSION}_x64-setup.exe`, size: 2_086_700 },
  { name: `JDeck_${FALLBACK_VERSION}_x64_en-US.msi`, size: 3_424_256 },
  { name: `JDeck_${FALLBACK_VERSION}_x86_64-pc-windows-msvc_portable.zip`, size: 3_056_994 },
  { name: `JDeck_${FALLBACK_VERSION}_aarch64.dmg`, size: 6_412_288 },
  { name: `JDeck_${FALLBACK_VERSION}_x64.dmg`, size: 6_508_544 },
  { name: `JDeck_${FALLBACK_VERSION}_universal.dmg`, size: 11_223_040 },
];

/**
 * Classify a release asset from its file name. Returns `null` for anything that
 * is not an installable build (signatures, checksum manifests, source archives).
 */
export function classifyAsset(name: string): { os: AssetOs; arch: AssetArch; kind: AssetKind } | null {
  const lower = name.toLowerCase();
  if (lower.endsWith(".sig") || lower.endsWith(".txt") || lower.endsWith(".json")) return null;
  if (lower.endsWith(".sha256") || lower.includes("sha256sums")) return null;

  let os: AssetOs;
  let kind: AssetKind;

  if (lower.endsWith(".dmg")) {
    os = "macos";
    kind = "dmg";
  } else if (lower.endsWith(".msi")) {
    os = "windows";
    kind = "msi";
  } else if (lower.endsWith(".exe")) {
    os = "windows";
    kind = "nsis";
  } else if (lower.endsWith(".zip")) {
    // Only the Windows portable archive is an installable artifact for the site.
    if (!lower.includes("portable") && !lower.includes("windows")) return null;
    os = "windows";
    kind = "portable";
  } else {
    return null;
  }

  let arch: AssetArch;
  if (lower.includes("universal")) arch = "universal";
  else if (lower.includes("aarch64") || lower.includes("arm64")) arch = "arm64";
  else if (lower.includes("x86_64") || lower.includes("x64") || lower.includes("amd64") || lower.includes("intel")) arch = "x64";
  else return null;

  return { os, arch, kind };
}

function toAsset(name: string, url: string, size: number): ReleaseAsset | null {
  const meta = classifyAsset(name);
  if (!meta) return null;
  return { name, url, size, ...meta };
}

export const fallbackRelease: Release = {
  version: FALLBACK_VERSION,
  tag: `v${FALLBACK_VERSION}`,
  name: `JDeck v${FALLBACK_VERSION}`,
  url: FALLBACK_RELEASE_URL,
  publishedAt: null,
  assets: FALLBACK_ASSETS.map((asset) =>
    toAsset(asset.name, `${RELEASES_URL}/download/v${FALLBACK_VERSION}/${asset.name}`, asset.size),
  ).filter((asset): asset is ReleaseAsset => asset !== null),
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function asString(value: unknown): string | null {
  return typeof value === "string" && value.trim().length > 0 ? value : null;
}

/** Turn the GitHub `/releases/latest` payload into our shape, or `null` when unusable. */
export function parseRelease(payload: unknown): Release | null {
  if (!isRecord(payload)) return null;

  const tag = asString(payload.tag_name);
  if (!tag) return null;

  const version = tag.replace(/^v/i, "");
  if (!/^\d+\.\d+\.\d+/.test(version)) return null;

  const rawAssets = Array.isArray(payload.assets) ? payload.assets : [];
  const assets: ReleaseAsset[] = [];
  for (const raw of rawAssets) {
    if (!isRecord(raw)) continue;
    const name = asString(raw.name);
    const url = asString(raw.browser_download_url);
    if (!name || !url) continue;
    const size = typeof raw.size === "number" && raw.size > 0 ? raw.size : 0;
    const asset = toAsset(name, url, size);
    if (asset) assets.push(asset);
  }

  return {
    version,
    tag,
    name: asString(payload.name) ?? tag,
    url: asString(payload.html_url) ?? `${RELEASES_URL}/tag/${tag}`,
    publishedAt: asString(payload.published_at),
    assets,
  };
}

function resolveFetcher(fetcher?: Fetcher): Fetcher | null {
  if (fetcher) return fetcher;
  if (typeof fetch !== "function") return null;
  return (input, init) => fetch(input, init);
}

/** Group assets into the slots the download section renders. */
export function selectDownloads(release: Release): Downloads {
  const windows: Downloads["windows"] = {};
  const macos: Downloads["macos"] = {};

  for (const asset of release.assets) {
    if (asset.os === "windows") {
      if (asset.kind === "nsis" && !windows.nsis) windows.nsis = asset;
      else if (asset.kind === "msi" && !windows.msi) windows.msi = asset;
      else if (asset.kind === "portable" && !windows.portable) windows.portable = asset;
    } else if (asset.kind === "dmg") {
      if (!macos[asset.arch]) macos[asset.arch] = asset;
    }
  }

  return { windows, macos };
}

/** Last-resort link when no slot matched: the release page itself. */
export function releasePage(release: Release): string {
  return release.url || FALLBACK_RELEASE_URL;
}

export interface FetchOptions {
  fetcher?: Fetcher;
  timeoutMs?: number;
}

/** Fetch the latest release; never rejects, never returns `null`. */
export async function fetchLatestRelease(options: FetchOptions = {}): Promise<ReleaseResult> {
  const fetcher = resolveFetcher(options.fetcher);
  const fallback: ReleaseResult = { release: fallbackRelease, source: "fallback" };
  if (!fetcher) return fallback;

  const controller = new AbortController();
  const timer: ReturnType<typeof setTimeout> = setTimeout(() => controller.abort(), options.timeoutMs ?? 5000);

  try {
    const response = await fetcher(API_RELEASE_URL, {
      signal: controller.signal,
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!response.ok) return fallback;
    const release = parseRelease(await response.json());
    return release ? { release, source: "live" } : fallback;
  } catch {
    return fallback;
  } finally {
    clearTimeout(timer);
  }
}

/** Star count, or `null` when the request fails — the navbar simply hides the number. */
export async function fetchStars(options: FetchOptions = {}): Promise<number | null> {
  const fetcher = resolveFetcher(options.fetcher);
  if (!fetcher) return null;

  const controller = new AbortController();
  const timer: ReturnType<typeof setTimeout> = setTimeout(() => controller.abort(), options.timeoutMs ?? 5000);

  try {
    const response = await fetcher(API_REPO_URL, {
      signal: controller.signal,
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!response.ok) return null;
    const payload = await response.json();
    if (!isRecord(payload)) return null;
    const stars = payload.stargazers_count;
    return typeof stars === "number" && Number.isFinite(stars) && stars >= 0 ? stars : null;
  } catch {
    return null;
  } finally {
    clearTimeout(timer);
  }
}

/** Best-effort platform sniffing; `other` keeps the CTA honest. */
export function detectPlatform(userAgent?: string, platform?: string): Platform {
  const haystack = `${(platform ?? "").toLowerCase()} ${(userAgent ?? "").toLowerCase()}`;
  if (!haystack.trim()) return "other";
  if (haystack.includes("win")) return "windows";
  if (haystack.includes("mac")) return "macos";
  return "other";
}

export function formatStars(count: number): string {
  if (!Number.isFinite(count) || count < 0) return "0";
  if (count < 1000) return String(Math.round(count));
  const thousands = count / 1000;
  return `${thousands >= 10 ? Math.round(thousands) : thousands.toFixed(1)}k`;
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "—";
  const units = ["B", "KB", "MB", "GB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const rounded = unit === 0 || value >= 10 ? Math.round(value).toString() : value.toFixed(1);
  return `${rounded} ${units[unit]}`;
}
