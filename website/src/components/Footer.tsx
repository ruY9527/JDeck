import { ArrowUp, Github } from "lucide-react";
import type { TFunction } from "../i18n/index.ts";
import { REPO_URL, RELEASES_URL } from "../lib/github.ts";

const CHANGELOG_URL = `${REPO_URL}/blob/master/CHANGELOG.md`;
const ISSUES_URL = `${REPO_URL}/issues`;
const README_ZH_URL = `${REPO_URL}/blob/master/README.md`;
const README_EN_URL = `${REPO_URL}/blob/master/README_EN.md`;
const LICENSE_URL = `${REPO_URL}/blob/master/LICENSE`;

export default function Footer({ t, version }: { t: TFunction; version: string }) {
  const year = new Date().getFullYear();

  const columns = [
    {
      title: t("footer.product"),
      links: [
        { label: t("nav.features"), href: "#features" },
        { label: t("nav.demo"), href: "#demo" },
        { label: t("nav.architecture"), href: "#architecture" },
        { label: t("nav.download"), href: "#download" },
      ],
    },
    {
      title: t("footer.resources"),
      links: [
        { label: t("footer.releases"), href: RELEASES_URL },
        { label: t("footer.changelog"), href: CHANGELOG_URL },
        { label: t("footer.issues"), href: ISSUES_URL },
        { label: t("footer.readmeEn"), href: README_EN_URL },
      ],
    },
    {
      title: t("footer.project"),
      links: [
        { label: "GitHub", href: REPO_URL },
        { label: t("footer.readme"), href: README_ZH_URL },
        { label: t("footer.license"), href: LICENSE_URL },
      ],
    },
  ];

  return (
    <footer className="relative mt-24 border-t border-line">
      <div className="mx-auto w-full max-w-7xl px-4 py-12 sm:px-6 lg:px-8">
        <div className="grid gap-8 md:grid-cols-[minmax(0,1.6fr)_repeat(3,minmax(0,1fr))]">
          <div>
            <a href="#top" className="inline-flex items-center gap-2">
              <span className="grid h-8 w-8 place-items-center rounded-[10px] border border-line bg-surface">
                <svg width="18" height="18" viewBox="0 0 64 64" aria-hidden="true" focusable="false">
                  <defs>
                    <linearGradient id="footer-mark" x1="0" y1="0" x2="1" y2="0">
                      <stop offset="0" stopColor="#818cf8" />
                      <stop offset="1" stopColor="#22d3ee" />
                    </linearGradient>
                  </defs>
                  <rect x="14" y="17" width="36" height="9" rx="4.5" fill="url(#footer-mark)" />
                  <rect x="18" y="29.5" width="32" height="8" rx="4" fill="url(#footer-mark)" opacity="0.8" />
                  <rect x="22" y="41" width="23" height="7" rx="3.5" fill="#f59e0b" opacity="0.92" />
                </svg>
              </span>
              <span className="text-[15px] font-semibold tracking-tight text-ink">
                JDeck<span className="text-aqua">.</span>
              </span>
              <span className="rounded-full border border-line bg-accent-soft px-2 py-0.5 font-mono text-[9.5px] leading-none text-accent">
                v{version}
              </span>
            </a>
            <p className="mt-3 max-w-xs text-[12px] leading-relaxed text-muted">{t("footer.slogan")}</p>
            <div className="mt-4 flex flex-wrap items-center gap-2">
              <span className="rounded-md border border-line bg-surface px-2 py-1 font-mono text-[9.5px] text-faint">
                MIT License
              </span>
              <span className="font-mono text-[9.5px] text-faint">{t("footer.built")}</span>
            </div>
          </div>

          {columns.map((column) => (
            <div key={column.title}>
              <div className="font-mono text-[9.5px] uppercase tracking-[0.18em] text-faint">{column.title}</div>
              <ul className="mt-3 space-y-1.5">
                {column.links.map((link) => (
                  <li key={link.label}>
                    <a
                      href={link.href}
                      target={link.href.startsWith("http") ? "_blank" : undefined}
                      rel={link.href.startsWith("http") ? "noreferrer" : undefined}
                      className="inline-flex items-center gap-1 text-[12px] text-muted transition-colors hover:text-ink"
                    >
                      {link.label}
                    </a>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>

        <div className="mt-10 flex flex-col items-center justify-between gap-3 border-t border-line pt-5 sm:flex-row">
          <span className="font-mono text-[10px] text-faint">{t("footer.rights", { year })}</span>
          <div className="flex items-center gap-3">
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 font-mono text-[10px] text-muted transition-colors hover:text-ink"
            >
              <Github className="h-3 w-3" aria-hidden="true" />
              ruY9527/JDeck
            </a>
            <a
              href="#top"
              className="inline-flex items-center gap-1 font-mono text-[10px] text-muted transition-colors hover:text-ink"
            >
              {t("footer.top")}
              <ArrowUp className="h-3 w-3" aria-hidden="true" />
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
