import { useEffect, useRef, useState } from "react";
import { Apple, ArrowUpRight, Check, Copy, Download, Monitor, PackageOpen, RefreshCw } from "lucide-react";
import type { TFunction } from "../i18n/index.ts";
import {
  REPO_URL,
  RELEASES_URL,
  formatBytes,
  releasePage,
  selectDownloads,
  type Platform,
  type Release,
  type ReleaseAsset,
} from "../lib/github.ts";
import SectionHeading from "./SectionHeading.tsx";

interface DownloadSectionProps {
  t: TFunction;
  release: Release;
  live: boolean;
  platform: Platform;
}

type TabId = "windows" | "macos";

interface CardDef {
  id: string;
  title: string;
  desc: string;
  asset: ReleaseAsset | undefined;
  recommended: boolean;
}

function CardIcon({ id, tab }: { id: string; tab: TabId }) {
  if (tab === "macos") return <Apple className="h-3.5 w-3.5" aria-hidden="true" />;
  if (id === "portable") return <PackageOpen className="h-3.5 w-3.5" aria-hidden="true" />;
  return <Monitor className="h-3.5 w-3.5" aria-hidden="true" />;
}

export default function DownloadSection({ t, release, live, platform }: DownloadSectionProps) {
  const downloads = selectDownloads(release);
  const [tab, setTab] = useState<TabId>(platform === "macos" ? "macos" : "windows");
  const [copied, setCopied] = useState(false);
  const copyTimer = useRef<number | null>(null);

  useEffect(
    () => () => {
      if (copyTimer.current !== null) window.clearTimeout(copyTimer.current);
    },
    [],
  );

  const windowsCards: CardDef[] = [
    {
      id: "nsis",
      title: t("download.win.nsis.name"),
      desc: t("download.win.nsis.desc"),
      asset: downloads.windows.nsis,
      recommended: platform !== "macos",
    },
    {
      id: "msi",
      title: t("download.win.msi.name"),
      desc: t("download.win.msi.desc"),
      asset: downloads.windows.msi,
      recommended: false,
    },
    {
      id: "portable",
      title: t("download.win.portable.name"),
      desc: t("download.win.portable.desc"),
      asset: downloads.windows.portable,
      recommended: false,
    },
  ];

  const macCards: CardDef[] = [
    {
      id: "arm64",
      title: t("download.mac.arm64.name"),
      desc: t("download.mac.arm64.desc"),
      asset: downloads.macos.arm64,
      recommended: platform === "macos",
    },
    {
      id: "x64",
      title: t("download.mac.x64.name"),
      desc: t("download.mac.x64.desc"),
      asset: downloads.macos.x64,
      recommended: false,
    },
    {
      id: "universal",
      title: t("download.mac.universal.name"),
      desc: t("download.mac.universal.desc"),
      asset: downloads.macos.universal,
      recommended: false,
    },
  ];

  const cards = tab === "windows" ? windowsCards : macCards;
  const verifyAsset =
    tab === "windows"
      ? downloads.windows.nsis ?? downloads.windows.msi ?? downloads.windows.portable
      : downloads.macos.arm64 ?? downloads.macos.universal ?? downloads.macos.x64;
  const verifyTarget = verifyAsset?.name ?? `JDeck_${release.version}_<file>`;
  const verifyCommand =
    tab === "windows"
      ? `certutil -hashfile "${verifyTarget}" SHA256`
      : `shasum -a 256 "${verifyTarget}"`;

  const platformLabel = t(
    platform === "windows" ? "download.os.windows" : platform === "macos" ? "download.os.macos" : "download.os.other",
  );

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(verifyCommand);
      setCopied(true);
      if (copyTimer.current !== null) window.clearTimeout(copyTimer.current);
      copyTimer.current = window.setTimeout(() => setCopied(false), 2000);
    } catch {
      /* 剪贴板被拒绝时保持按钮原状即可 */
    }
  };

  return (
    <section id="download" className="relative mx-auto mt-24 w-full max-w-7xl px-4 sm:mt-28 sm:px-6 lg:px-8">
      <SectionHeading
        eyebrow={t("download.eyebrow")}
        title={t("download.title")}
        subtitle={t("download.subtitle")}
      />

      <div data-reveal className="mt-10 rounded-2xl border border-line bg-surface p-4 backdrop-blur-md sm:p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="inline-flex rounded-xl border border-line bg-canvas p-1">
            {(["windows", "macos"] as const).map((id) => (
              <button
                key={id}
                type="button"
                onClick={() => setTab(id)}
                aria-pressed={tab === id}
                className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-[12px] transition-colors ${
                  tab === id ? "bg-accent-soft text-accent" : "text-muted hover:text-ink"
                }`}
              >
                {id === "windows" ? (
                  <Monitor className="h-3.5 w-3.5" aria-hidden="true" />
                ) : (
                  <Apple className="h-3.5 w-3.5" aria-hidden="true" />
                )}
                {t(id === "windows" ? "download.os.windows" : "download.os.macos")}
              </button>
            ))}
          </div>

          <div className="flex w-full flex-wrap items-center gap-2 sm:w-auto sm:justify-end">
            <span className="font-mono text-[10px] text-faint">{t("download.detected", { os: platformLabel })}</span>
            <span
              className={`inline-flex items-center gap-1 whitespace-nowrap rounded-full border px-2 py-0.5 font-mono text-[9.5px] ${
                live ? "border-ok/30 bg-ok/10 text-ok" : "border-warn/30 bg-warn/10 text-warn"
              }`}
            >
              {live ? <Check className="h-2.5 w-2.5" aria-hidden="true" /> : <RefreshCw className="h-2.5 w-2.5" aria-hidden="true" />}
              {t(live ? "download.live" : "download.fallback")}
            </span>
          </div>
        </div>

        <div className="mt-4 grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
          {cards.map((card) => {
            const href = card.asset?.url ?? releasePage(release);
            return (
              <div
                key={card.id}
                className={`group flex flex-col rounded-xl border p-3.5 transition-colors ${
                  card.recommended
                    ? "border-accent/35 bg-accent-soft/40"
                    : "border-line bg-canvas hover:border-line-strong"
                }`}
              >
                <div className="flex items-center justify-between">
                  <span className="grid h-7 w-7 place-items-center rounded-lg border border-line bg-surface text-muted">
                    <CardIcon id={card.id} tab={tab} />
                  </span>
                  {card.recommended ? (
                    <span className="rounded-full border border-accent/40 bg-accent/10 px-2 py-0.5 font-mono text-[9px] text-accent">
                      {t("download.recommended")}
                    </span>
                  ) : null}
                </div>

                <h3 className="mt-2.5 text-[13px] font-medium text-ink">{card.title}</h3>
                <p className="mt-1 text-[11px] leading-relaxed text-muted">{card.desc}</p>

                <div className="mt-3 flex items-center justify-between gap-2 border-t border-line pt-2 font-mono text-[9px] text-faint">
                  <span className="min-w-0 truncate" title={card.asset?.name}>
                    {card.asset?.name ?? "—"}
                  </span>
                  <span className="shrink-0 tabular-nums">{card.asset ? formatBytes(card.asset.size) : ""}</span>
                </div>

                <a
                  href={href}
                  className="mt-2 inline-flex items-center justify-center gap-1.5 rounded-lg border border-line bg-surface px-3 py-1.5 text-[11.5px] text-body transition-colors hover:border-accent/45 hover:text-accent"
                >
                  <Download className="h-3 w-3" aria-hidden="true" />
                  {t("nav.download")}
                </a>
              </div>
            );
          })}
        </div>

        <div className="mt-4 rounded-xl border border-line bg-canvas p-3.5">
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="min-w-0">
              <h3 className="text-[12.5px] font-medium text-ink">{t("download.verify")}</h3>
              <p className="mt-1 max-w-2xl text-[11px] leading-relaxed text-muted">{t("download.verify.desc")}</p>
            </div>
            <button
              type="button"
              onClick={() => void handleCopy()}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-line bg-surface px-2.5 py-1.5 font-mono text-[10.5px] text-body transition-colors hover:border-accent/45 hover:text-accent"
            >
              {copied ? <Check className="h-3 w-3 text-ok" aria-hidden="true" /> : <Copy className="h-3 w-3" aria-hidden="true" />}
              {copied ? t("download.copied") : t("download.copy")}
            </button>
          </div>
          <pre className="mt-2.5 overflow-x-auto rounded-lg border border-line bg-surface px-2.5 py-2 font-mono text-[10.5px] leading-relaxed text-body">
            <code>{verifyCommand}</code>
          </pre>
        </div>

        <div className="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-line pt-3">
          <span className="font-mono text-[10px] text-faint">
            {t("download.latest", { version: `v${release.version}` })} · {t("download.license")}
          </span>
          <div className="flex flex-wrap items-center gap-3">
            <a
              href={`${REPO_URL}#readme`}
              className="inline-flex items-center gap-1 font-mono text-[10px] text-muted transition-colors hover:text-accent"
            >
              {t("download.build")}
              <ArrowUpRight className="h-2.5 w-2.5" aria-hidden="true" />
            </a>
            <a
              href={RELEASES_URL}
              className="inline-flex items-center gap-1 font-mono text-[10px] text-muted transition-colors hover:text-accent"
            >
              {t("download.all")}
              <ArrowUpRight className="h-2.5 w-2.5" aria-hidden="true" />
            </a>
          </div>
        </div>
      </div>
    </section>
  );
}
