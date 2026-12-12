import { ArrowDown, Download, Github, Sparkles } from "lucide-react";
import type { TFunction } from "../i18n/index.ts";
import { REPO_URL, selectDownloads, type Platform, type Release } from "../lib/github.ts";

interface HeroProps {
  t: TFunction;
  platform: Platform;
  release: Release;
}

export default function Hero({ t, platform, release }: HeroProps) {
  const downloads = selectDownloads(release);
  const primary =
    platform === "windows"
      ? downloads.windows.nsis ?? downloads.windows.msi ?? downloads.windows.portable
      : platform === "macos"
        ? downloads.macos.arm64 ?? downloads.macos.universal ?? downloads.macos.x64
        : undefined;

  const ctaKey =
    platform === "windows" ? "hero.cta.windows" : platform === "macos" ? "hero.cta.macos" : "hero.cta.other";

  const stats = [
    { value: t("hero.stat.size.value"), label: t("hero.stat.size.label") },
    { value: t("hero.stat.shim.value"), label: t("hero.stat.shim.label") },
    { value: t("hero.stat.tests.value"), label: t("hero.stat.tests.label") },
    { value: t("hero.stat.license.value"), label: t("hero.stat.license.label") },
  ];

  return (
    <section className="relative pt-28 sm:pt-32">
      <div className="mx-auto w-full max-w-7xl px-4 sm:px-6 lg:px-8">
        <div className="mx-auto max-w-3xl text-center">
          <div
            data-reveal
            className="inline-flex items-center gap-2 rounded-full border border-line bg-surface px-3 py-1 backdrop-blur-md"
          >
            <span className="live-dot" aria-hidden="true" />
            <span className="font-mono text-[10.5px] tracking-tight text-muted sm:text-[11.5px]">
              {t("hero.pill", { version: release.version })}
            </span>
          </div>

          <h1
            data-reveal
            style={{ transitionDelay: "60ms" }}
            className="mt-6 text-balance text-[clamp(2.1rem,6vw,4.1rem)] font-semibold leading-[1.06] tracking-tight text-ink"
          >
            <span className="block">{t("hero.title.1")}</span>
            <span className="block text-gradient pb-1">{t("hero.title.2")}</span>
          </h1>

          <p
            data-reveal
            style={{ transitionDelay: "120ms" }}
            className="mx-auto mt-5 max-w-2xl text-pretty text-[14.5px] leading-relaxed text-muted sm:text-[15.5px]"
          >
            {t("hero.subtitle")}
          </p>

          <div
            data-reveal
            style={{ transitionDelay: "180ms" }}
            className="mt-8 flex flex-col items-stretch justify-center gap-2.5 sm:flex-row sm:items-center"
          >
            <a href={primary?.url ?? release.url} className="btn-primary">
              <Download className="h-4 w-4" aria-hidden="true" />
              <span>{t(ctaKey)}</span>
              <span className="rounded-md bg-black/20 px-1.5 py-0.5 font-mono text-[10.5px] font-normal text-white/85">
                v{release.version}
              </span>
            </a>
            <a href={REPO_URL} target="_blank" rel="noreferrer" className="btn-ghost">
              <Github className="h-4 w-4" aria-hidden="true" />
              <span>{t("hero.cta.source")}</span>
            </a>
            <a
              href="#demo"
              className="inline-flex items-center justify-center gap-1.5 rounded-xl px-3 py-2.5 text-[13.5px] font-medium text-accent transition-colors hover:text-ink"
            >
              <Sparkles className="h-3.5 w-3.5" aria-hidden="true" />
              <span>{t("hero.cta.demo")}</span>
              <ArrowDown className="h-3.5 w-3.5" aria-hidden="true" />
            </a>
          </div>

          <div
            data-reveal
            style={{ transitionDelay: "240ms" }}
            className="mx-auto mt-11 grid max-w-3xl grid-cols-2 gap-y-6 rounded-2xl border border-line bg-surface px-4 py-5 backdrop-blur-md sm:grid-cols-4 sm:divide-x sm:divide-line"
          >
            {stats.map((stat) => (
              <div key={stat.label} className="px-2 text-center">
                <div className="font-mono text-[19px] font-semibold leading-none tabular-nums text-ink">
                  {stat.value}
                </div>
                <div className="mt-2 text-[10.5px] uppercase tracking-[0.12em] text-faint">{stat.label}</div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
