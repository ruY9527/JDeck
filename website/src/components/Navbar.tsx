import { useEffect, useState } from "react";
import { Github, Menu, Moon, Star, Sun, X } from "lucide-react";
import type { Locale, MessageKey, TFunction } from "../i18n/index.ts";
import { REPO_URL, formatStars } from "../lib/github.ts";
import type { Theme } from "../lib/prefs.ts";

interface NavbarProps {
  t: TFunction;
  locale: Locale;
  onLocaleChange: (locale: Locale) => void;
  theme: Theme;
  onToggleTheme: () => void;
  version: string;
  stars: number | null;
}

const LINKS: ReadonlyArray<{ href: string; key: MessageKey }> = [
  { href: "#features", key: "nav.features" },
  { href: "#demo", key: "nav.demo" },
  { href: "#architecture", key: "nav.architecture" },
  { href: "#compare", key: "nav.compare" },
  { href: "#download", key: "nav.download" },
];

function BrandMark() {
  return (
    <svg width="18" height="18" viewBox="0 0 64 64" aria-hidden="true" focusable="false">
      <defs>
        <linearGradient id="nav-mark" x1="0" y1="0" x2="1" y2="0">
          <stop offset="0" stopColor="#818cf8" />
          <stop offset="1" stopColor="#22d3ee" />
        </linearGradient>
      </defs>
      <rect x="14" y="17" width="36" height="9" rx="4.5" fill="url(#nav-mark)" />
      <rect x="18" y="29.5" width="32" height="8" rx="4" fill="url(#nav-mark)" opacity="0.8" />
      <rect x="22" y="41" width="23" height="7" rx="3.5" fill="#f59e0b" opacity="0.92" />
    </svg>
  );
}

export default function Navbar({
  t,
  locale,
  onLocaleChange,
  theme,
  onToggleTheme,
  version,
  stars,
}: NavbarProps) {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 12);
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") setOpen(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open]);

  const langSwitch = (
    <div className="flex items-center rounded-lg border border-line bg-surface p-0.5">
      {(["zh", "en"] as const).map((code) => (
        <button
          key={code}
          type="button"
          onClick={() => onLocaleChange(code)}
          aria-pressed={locale === code}
          aria-label={code === "zh" ? t("nav.lang.zh") : t("nav.lang.en")}
          className={`rounded-md px-2 py-1 text-[11px] font-medium leading-none transition-colors ${
            locale === code ? "bg-accent-soft text-accent" : "text-faint hover:text-ink"
          }`}
        >
          {code === "zh" ? "中" : "EN"}
        </button>
      ))}
    </div>
  );

  const themeButton = (
    <button
      type="button"
      onClick={onToggleTheme}
      aria-label={theme === "dark" ? t("nav.theme.light") : t("nav.theme.dark")}
      className="grid h-8 w-8 place-items-center rounded-lg border border-line bg-surface text-muted transition-colors hover:border-line-strong hover:text-ink"
    >
      {theme === "dark" ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
    </button>
  );

  const githubButton = (
    <a
      href={REPO_URL}
      target="_blank"
      rel="noreferrer"
      aria-label={t("nav.github")}
      className="inline-flex h-8 items-center gap-1.5 rounded-lg border border-line bg-surface px-2.5 text-[12px] text-body transition-colors hover:border-line-strong hover:text-ink"
    >
      <Github className="h-3.5 w-3.5" />
      {stars !== null ? (
        <span className="hidden items-center gap-1 font-mono text-[11px] tabular-nums sm:inline-flex">
          <Star className="h-3 w-3 text-java" aria-hidden="true" />
          {formatStars(stars)}
        </span>
      ) : null}
    </a>
  );

  return (
    <header className="fixed inset-x-0 top-0 z-50">
      <div className="mx-auto w-full max-w-7xl px-3 sm:px-6 lg:px-8">
        <nav
          aria-label="Primary"
          className={`mt-3 flex h-14 items-center gap-2 rounded-2xl border px-2.5 transition-all duration-300 sm:gap-3 sm:px-3.5 ${
            scrolled || open
              ? "border-line bg-surface-strong shadow-[0_24px_60px_-46px_rgba(2,6,23,0.95)] backdrop-blur-xl"
              : "border-transparent bg-transparent"
          }`}
        >
          <a href="#top" className="flex shrink-0 items-center gap-2" aria-label="JDeck home">
            <span className="grid h-8 w-8 place-items-center rounded-[10px] border border-line bg-surface">
              <BrandMark />
            </span>
            <span className="text-[15px] font-semibold tracking-tight text-ink">
              JDeck<span className="text-aqua">.</span>
            </span>
            <span className="ml-0.5 hidden rounded-full border border-line bg-accent-soft px-2 py-0.5 font-mono text-[10px] leading-none text-accent sm:inline-block">
              v{version}
            </span>
          </a>

          <div className="hidden flex-1 items-center justify-center gap-0.5 lg:flex">
            {LINKS.map((link) => (
              <a
                key={link.href}
                href={link.href}
                className="rounded-lg px-3 py-1.5 text-[13px] text-muted transition-colors hover:bg-accent-soft hover:text-ink"
              >
                {t(link.key)}
              </a>
            ))}
          </div>

          <div className="ml-auto flex items-center gap-1.5 lg:ml-0">
            {langSwitch}
            {themeButton}
            {githubButton}
            <button
              type="button"
              onClick={() => setOpen((value) => !value)}
              aria-expanded={open}
              aria-label={open ? t("nav.close") : t("nav.menu")}
              className="grid h-8 w-8 place-items-center rounded-lg border border-line bg-surface text-muted transition-colors hover:text-ink lg:hidden"
            >
              {open ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
            </button>
          </div>
        </nav>
      </div>

      {open ? (
        <div className="mx-auto w-full max-w-7xl px-3 sm:px-6 lg:hidden">
          <div className="mt-2 rounded-2xl border border-line bg-surface-strong p-2 shadow-2xl backdrop-blur-xl">
            {LINKS.map((link) => (
              <a
                key={link.href}
                href={link.href}
                onClick={() => setOpen(false)}
                className="block rounded-xl px-3 py-2.5 text-[14px] text-body transition-colors hover:bg-accent-soft hover:text-ink"
              >
                {t(link.key)}
              </a>
            ))}
            <div className="mt-1 flex items-center justify-between gap-2 border-t border-line px-1 pt-2">
              {langSwitch}
              <span className="font-mono text-[10px] text-faint">{t("footer.built")}</span>
            </div>
          </div>
        </div>
      ) : null}
    </header>
  );
}
