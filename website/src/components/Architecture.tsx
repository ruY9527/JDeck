import { useState } from "react";
import { Boxes, Check, ChevronRight, Cpu, Layers, Monitor, Terminal } from "lucide-react";
import type { TFunction } from "../i18n/index.ts";
import SectionHeading from "./SectionHeading.tsx";

export default function Architecture({ t }: { t: TFunction }) {
  const [active, setActive] = useState(0);

  const levels = [
    {
      n: 1,
      name: t("arch.level1.name"),
      short: t("arch.level1.short"),
      rule: t("arch.level1.rule"),
      use: t("arch.level1.use"),
      code: "JDECK_JAVA_VERSION=17 java -version",
      result: "Java 17",
    },
    {
      n: 2,
      name: t("arch.level2.name"),
      short: t("arch.level2.short"),
      rule: t("arch.level2.rule"),
      use: t("arch.level2.use"),
      code: "~/workspace/legacy-erp/.java-version → 8",
      result: "Java 8",
    },
    {
      n: 3,
      name: t("arch.level3.name"),
      short: t("arch.level3.short"),
      rule: t("arch.level3.rule"),
      use: t("arch.level3.use"),
      code: 'projects[].path = "C:\\work\\cloud-api" → 21',
      result: "Java 21",
    },
    {
      n: 4,
      name: t("arch.level4.name"),
      short: t("arch.level4.short"),
      rule: t("arch.level4.rule"),
      use: t("arch.level4.use"),
      code: 'global_jdk_id: "jdk-21-oracle"',
      result: "Java 21",
    },
  ];

  const current = levels[active];

  const consumers = [
    { icon: <Monitor className="h-3.5 w-3.5" />, name: t("arch.workspace.gui"), desc: t("arch.workspace.gui.desc"), metric: "React 19" },
    { icon: <Terminal className="h-3.5 w-3.5" />, name: t("arch.workspace.shim"), desc: t("arch.workspace.shim.desc"), metric: "397 KiB" },
    { icon: <Boxes className="h-3.5 w-3.5" />, name: t("arch.workspace.cli"), desc: t("arch.workspace.cli.desc"), metric: "std only" },
  ];

  const guarantees = [t("arch.hard.1"), t("arch.hard.2"), t("arch.hard.3"), t("arch.hard.4")];

  return (
    <section id="architecture" className="relative mx-auto mt-24 w-full max-w-7xl px-4 sm:mt-28 sm:px-6 lg:px-8">
      <SectionHeading eyebrow={t("arch.eyebrow")} title={t("arch.title")} subtitle={t("arch.subtitle")} />

      <div className="mt-10 grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.05fr)]">
        {/* 交互式优先级列表 */}
        <div data-reveal className="rounded-2xl border border-line bg-surface p-3 backdrop-blur-md sm:p-4">
          <div className="flex items-center justify-between px-1">
            <span className="font-mono text-[10px] uppercase tracking-[0.18em] text-faint">{t("arch.priority")}</span>
            <span className="font-mono text-[10px] text-faint">1 → 4</span>
          </div>

          <div className="mt-2 space-y-1">
            {levels.map((level, index) => {
              const selected = active === index;
              return (
                <button
                  key={level.n}
                  type="button"
                  onClick={() => setActive(index)}
                  onMouseEnter={() => setActive(index)}
                  aria-pressed={selected}
                  className={`group flex w-full items-center gap-3 rounded-xl border px-3 py-2.5 text-left transition-all duration-300 ${
                    selected
                      ? "border-accent/40 bg-accent-soft"
                      : "border-transparent hover:border-line hover:bg-canvas"
                  }`}
                >
                  <span
                    className={`grid h-6 w-6 shrink-0 place-items-center rounded-md font-mono text-[10.5px] transition-colors ${
                      selected ? "bg-accent/20 text-accent" : "bg-line text-faint group-hover:text-body"
                    }`}
                  >
                    {level.n}
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className={`block truncate font-mono text-[11.5px] ${selected ? "text-accent" : "text-body"}`}>
                      {level.name}
                    </span>
                    <span className="mt-0.5 block truncate text-[11.5px] text-faint">{level.short}</span>
                  </span>
                  <ChevronRight
                    className={`h-3.5 w-3.5 shrink-0 transition-transform ${selected ? "translate-x-0.5 text-accent" : "text-faint"}`}
                    aria-hidden="true"
                  />
                </button>
              );
            })}
          </div>

          <p className="mt-3 px-1 text-[11px] leading-relaxed text-faint">{t("arch.priority.hint")}</p>
        </div>

        {/* 选中级别详情 */}
        <div data-reveal style={{ transitionDelay: "80ms" }} className="flex flex-col rounded-2xl border border-line bg-surface p-4 backdrop-blur-md sm:p-5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="font-mono text-[10px] uppercase tracking-[0.18em] text-faint">
              {t("arch.priority")}
            </span>
            <span className="rounded-md border border-accent/40 bg-accent-soft px-2 py-0.5 font-mono text-[10px] text-accent">
              {t("arch.hit")} · {current.result}
            </span>
          </div>

          <pre className="mt-3 overflow-x-auto rounded-xl border border-line bg-canvas px-3 py-2.5 font-mono text-[10.5px] leading-relaxed text-body">
            <code>{current.code}</code>
          </pre>

          <h3 className="mt-4 font-mono text-[13px] font-medium text-ink">{current.name}</h3>
          <p className="mt-1.5 text-[12.5px] leading-relaxed text-muted">{current.rule}</p>

          <div className="mt-3 rounded-lg border border-line bg-canvas px-3 py-2.5">
            <div className="font-mono text-[9.5px] uppercase tracking-[0.16em] text-faint">use case</div>
            <p className="mt-1 text-[12px] leading-relaxed text-muted">{current.use}</p>
          </div>
        </div>
      </div>

      {/* Workspace 架构 */}
      <div data-reveal className="mt-4 rounded-2xl border border-line bg-surface p-4 backdrop-blur-md sm:p-5">
        <div className="flex flex-wrap items-end justify-between gap-2">
          <h3 className="text-[15px] font-semibold tracking-tight text-ink">{t("arch.workspace.title")}</h3>
          <p className="max-w-xl text-[11.5px] leading-relaxed text-faint">{t("arch.workspace.desc")}</p>
        </div>

        <div className="mt-4 grid gap-4 md:grid-cols-[minmax(0,230px)_minmax(0,1fr)] md:gap-8">
          <div className="rounded-xl border border-accent/30 bg-accent-soft p-4">
            <div className="flex items-center gap-2">
              <span className="grid h-7 w-7 place-items-center rounded-lg bg-accent/20 text-accent">
                <Cpu className="h-3.5 w-3.5" aria-hidden="true" />
              </span>
              <span className="font-mono text-[12.5px] font-medium text-ink">{t("arch.workspace.core")}</span>
            </div>
            <p className="mt-2 text-[11px] leading-relaxed text-muted">{t("arch.workspace.core.desc")}</p>
            <div className="mt-3 flex flex-wrap gap-1">
              {["fs", "lock", "sha256", "net"].map((tag) => (
                <span
                  key={tag}
                  className="rounded border border-accent/25 bg-canvas/60 px-1.5 py-0.5 font-mono text-[9px] text-accent"
                >
                  {tag}
                </span>
              ))}
            </div>
          </div>

          <div className="relative space-y-2 md:pl-8">
            <span
              aria-hidden="true"
              className="absolute bottom-6 left-0 top-6 hidden w-px bg-gradient-to-b from-accent/70 via-accent/30 to-transparent md:block"
            />
            {consumers.map((item) => (
              <div
                key={item.name}
                className="relative flex items-center gap-2.5 rounded-xl border border-line bg-canvas px-3 py-2.5"
              >
                <span
                  aria-hidden="true"
                  className="absolute -left-8 top-1/2 hidden h-px w-8 bg-accent/35 md:block"
                />
                <span className="grid h-6 w-6 shrink-0 place-items-center rounded-md border border-line bg-surface text-muted">
                  {item.icon}
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-mono text-[11.5px] text-ink">{item.name}</span>
                  <span className="block truncate text-[10.5px] text-faint">{item.desc}</span>
                </span>
                <span className="shrink-0 rounded border border-line px-1.5 py-0.5 font-mono text-[9px] text-faint">
                  {item.metric}
                </span>
              </div>
            ))}
          </div>
        </div>

        <div className="mt-4 border-t border-line pt-3">
          <div className="flex items-center gap-1.5 font-mono text-[9.5px] uppercase tracking-[0.16em] text-faint">
            <Layers className="h-3 w-3" aria-hidden="true" />
            {t("arch.hard")}
          </div>
          <ul className="mt-2 grid gap-1.5 sm:grid-cols-2">
            {guarantees.map((item) => (
              <li key={item} className="flex items-start gap-1.5 text-[11.5px] leading-relaxed text-muted">
                <Check className="mt-0.5 h-3 w-3 shrink-0 text-ok" aria-hidden="true" />
                <span>{item}</span>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </section>
  );
}
