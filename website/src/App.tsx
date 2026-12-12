import { useCallback, useEffect, useMemo, useState } from "react";
import Navbar from "./components/Navbar.tsx";
import Hero from "./components/Hero.tsx";
import InteractiveDemo from "./components/InteractiveDemo.tsx";
import BentoFeatures from "./components/BentoFeatures.tsx";
import Architecture from "./components/Architecture.tsx";
import Comparison from "./components/Comparison.tsx";
import DownloadSection from "./components/DownloadSection.tsx";
import Footer from "./components/Footer.tsx";
import { createTranslator, type Locale } from "./i18n/index.ts";
import { fallbackRelease, fetchLatestRelease, fetchStars, type Platform, type ReleaseResult } from "./lib/github.ts";
import { detectOs, readLocale, readTheme, saveLocale, saveTheme, type Theme } from "./lib/prefs.ts";

/** Ambient layers: top nebula, dot grid, and two slow-drifting blobs. */
function Background() {
  return (
    <div aria-hidden="true" className="pointer-events-none fixed inset-0 -z-10 overflow-hidden">
      <div className="absolute inset-0 bg-canvas" />
      <div className="dot-grid absolute inset-0" />
      <div
        className="absolute inset-x-0 top-0 h-[620px] opacity-80"
        style={{
          background:
            "radial-gradient(ellipse 55% 55% at 50% -10%, var(--c-glow-a), transparent 70%), radial-gradient(ellipse 40% 40% at 82% 8%, var(--c-glow-b), transparent 72%)",
        }}
      />
      <div className="aurora-blob left-[-12%] top-[18%] h-[420px] w-[420px] opacity-50" style={{ background: "var(--c-glow-a)" }} />
      <div
        className="aurora-blob right-[-10%] top-[46%] h-[380px] w-[380px] opacity-40"
        style={{ background: "var(--c-glow-b)", animationDelay: "-8s" }}
      />
      <div
        className="aurora-blob left-[46%] top-[72%] h-[320px] w-[320px] opacity-30"
        style={{ background: "var(--c-glow-c)", animationDelay: "-14s" }}
      />
      <div
        className="absolute inset-0 opacity-[0.55]"
        style={{
          background:
            "linear-gradient(to bottom, transparent 0%, transparent 62%, var(--c-canvas) 100%)",
        }}
      />
    </div>
  );
}

export default function App() {
  const [locale, setLocale] = useState<Locale>(readLocale);
  const [theme, setTheme] = useState<Theme>(readTheme);
  const [releaseResult, setReleaseResult] = useState<ReleaseResult>({
    release: fallbackRelease,
    source: "fallback",
  });
  const [stars, setStars] = useState<number | null>(null);

  const t = useMemo(() => createTranslator(locale), [locale]);
  const platform = useMemo<Platform>(() => detectOs(), []);

  useEffect(() => {
    const root = document.documentElement;
    root.classList.toggle("light", theme === "light");
    root.classList.toggle("dark", theme === "dark");
    saveTheme(theme);
  }, [theme]);

  useEffect(() => {
    document.documentElement.lang = locale === "en" ? "en" : "zh-CN";
    saveLocale(locale);
  }, [locale]);

  // Release + stars are progressive enhancement: fallback data renders instantly.
  useEffect(() => {
    let alive = true;
    void fetchLatestRelease().then((result) => {
      if (alive) setReleaseResult(result);
    });
    void fetchStars().then((count) => {
      if (alive) setStars(count);
    });
    return () => {
      alive = false;
    };
  }, []);

  // Fade-up on scroll for every [data-reveal] node.
  useEffect(() => {
    const nodes = Array.from(document.querySelectorAll<HTMLElement>("[data-reveal]"));
    if (nodes.length === 0) return;
    if (typeof IntersectionObserver === "undefined") {
      nodes.forEach((node) => node.classList.add("is-in"));
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (!entry.isIntersecting) continue;
          entry.target.classList.add("is-in");
          observer.unobserve(entry.target);
        }
      },
      { rootMargin: "0px 0px -10% 0px", threshold: 0.06 },
    );
    nodes.forEach((node) => observer.observe(node));
    return () => observer.disconnect();
  }, []);

  const toggleTheme = useCallback(() => {
    setTheme((current) => (current === "dark" ? "light" : "dark"));
  }, []);

  const changeLocale = useCallback((next: Locale) => {
    setLocale(next);
  }, []);

  return (
    <div className="relative min-h-screen overflow-x-clip">
      <Background />

      <a
        href="#demo"
        className="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-[60] focus:rounded-lg focus:bg-surface-strong focus:px-4 focus:py-2 focus:text-sm focus:text-ink"
      >
        {t("nav.demo")}
      </a>

      <Navbar
        t={t}
        locale={locale}
        onLocaleChange={changeLocale}
        theme={theme}
        onToggleTheme={toggleTheme}
        version={releaseResult.release.version}
        stars={stars}
      />

      <main id="top">
        <Hero t={t} platform={platform} release={releaseResult.release} />
        <InteractiveDemo t={t} />
        <BentoFeatures t={t} />
        <Architecture t={t} />
        <Comparison t={t} />
        <DownloadSection
          t={t}
          release={releaseResult.release}
          live={releaseResult.source === "live"}
          platform={platform}
        />
      </main>

      <Footer t={t} version={releaseResult.release.version} />
    </div>
  );
}
