import { useCallback, useEffect, useRef, useState } from "react";
import { ArrowRight, Check, FolderGit2, Play, RotateCcw, Square, Terminal } from "lucide-react";
import type { MessageKey, TFunction } from "../i18n/index.ts";

type ShellId = "cmd" | "powershell" | "zsh";
type JdkId = "jdk25" | "jdk21" | "jdk17" | "jdk11" | "jdk8";
type ProjectId = "legacy-erp" | "cloud-api";
type LineKind = "cmd" | "out" | "meta" | "ok" | "warn";

interface ScriptLine {
  kind: LineKind;
  text: string;
}

interface TermLine extends ScriptLine {
  id: number;
}

interface Jdk {
  id: JdkId;
  major: number;
  vendor: string;
  arch: string;
  lts: boolean;
  display: string;
  version: [string, string, string];
}

interface Project {
  id: ProjectId;
  name: string;
  win: string;
  posix: string;
  jdk: JdkId;
  /** `null` means the binding lives in config.json → projects instead of a file. */
  file: string | null;
  buildFile: string;
  recommends: number;
}

const JDK_25: Jdk = {
  id: "jdk25",
  major: 25,
  vendor: "Temurin",
  arch: "x64",
  lts: false,
  display: "25",
  version: [
    'openjdk version "25" 2026-09-15',
    "OpenJDK Runtime Environment Temurin-25+36 (build 25+36)",
    "OpenJDK 64-Bit Server VM Temurin-25+36 (build 25+36, mixed mode, sharing)",
  ],
};

const JDK_21: Jdk = {
  id: "jdk21",
  major: 21,
  vendor: "Oracle",
  arch: "x64",
  lts: true,
  display: "21.0.5",
  version: [
    'openjdk version "21.0.5" 2026-10-21 LTS',
    "OpenJDK Runtime Environment Oracle-21.0.5+11 (build 21.0.5+11-LTS)",
    "OpenJDK 64-Bit Server VM Oracle-21.0.5+11 (build 21.0.5+11-LTS, mixed mode, sharing)",
  ],
};

const JDK_17: Jdk = {
  id: "jdk17",
  major: 17,
  vendor: "Corretto",
  arch: "x64",
  lts: true,
  display: "17.0.13",
  version: [
    'openjdk version "17.0.13" 2026-10-15 LTS',
    "OpenJDK Runtime Environment Corretto-17.0.13.11.1 (build 17.0.13+11-LTS)",
    "OpenJDK 64-Bit Server VM Corretto-17.0.13.11.1 (build 17.0.13+11-LTS, mixed mode, sharing)",
  ],
};

const JDK_11: Jdk = {
  id: "jdk11",
  major: 11,
  vendor: "Microsoft",
  arch: "x64",
  lts: true,
  display: "11.0.25",
  version: [
    'openjdk version "11.0.25" 2026-10-15 LTS',
    "OpenJDK Runtime Environment Microsoft-10573897 (build 11.0.25+9-LTS)",
    "OpenJDK 64-Bit Server VM Microsoft-10573897 (build 11.0.25+9-LTS, mixed mode, sharing)",
  ],
};

const JDK_8: Jdk = {
  id: "jdk8",
  major: 8,
  vendor: "Zulu",
  arch: "x64",
  lts: false,
  display: "1.8.0_432",
  version: [
    'openjdk version "1.8.0_432"',
    "OpenJDK Runtime Environment (Zulu 8.80.0.1-CA-win64) (build 1.8.0_432-b06)",
    "OpenJDK 64-Bit Server VM (Zulu 8.80.0.1-CA-win64) (build 1.8.0_432-b06, mixed mode)",
  ],
};

const JDKS: readonly Jdk[] = [JDK_25, JDK_21, JDK_17, JDK_11, JDK_8];

const JDK_MAP: Record<JdkId, Jdk> = {
  jdk25: JDK_25,
  jdk21: JDK_21,
  jdk17: JDK_17,
  jdk11: JDK_11,
  jdk8: JDK_8,
};

const ERP: Project = {
  id: "legacy-erp",
  name: "legacy-erp",
  win: "C:\\Users\\dev\\workspace\\legacy-erp",
  posix: "~/workspace/legacy-erp",
  jdk: "jdk8",
  file: ".java-version",
  buildFile: "pom.xml",
  recommends: 8,
};

const CLOUD: Project = {
  id: "cloud-api",
  name: "cloud-api",
  win: "C:\\Users\\dev\\workspace\\cloud-api",
  posix: "~/workspace/cloud-api",
  jdk: "jdk21",
  file: null,
  buildFile: "build.gradle.kts",
  recommends: 21,
};

const PROJECTS: readonly Project[] = [ERP, CLOUD];

const PROJECT_MAP: Record<ProjectId, Project> = {
  "legacy-erp": ERP,
  "cloud-api": CLOUD,
};

const SHELLS: readonly ShellId[] = ["cmd", "powershell", "zsh"];

const SHELL_KEYS: Record<ShellId, MessageKey> = {
  cmd: "demo.shell.cmd",
  powershell: "demo.shell.powershell",
  zsh: "demo.shell.zsh",
};

const TONE: Record<LineKind, string> = {
  cmd: "text-slate-100",
  out: "text-slate-300",
  meta: "italic text-slate-500",
  ok: "text-emerald-400",
  warn: "text-amber-400",
};

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

function cwdOf(project: Project | null, shell: ShellId): string {
  if (shell === "zsh") return project ? project.posix : "~";
  return project ? project.win : "C:\\Users\\dev";
}

function promptOf(project: Project | null, shell: ShellId): string {
  const cwd = cwdOf(project, shell);
  if (shell === "cmd") return `${cwd}>`;
  if (shell === "powershell") return `PS ${cwd}>`;
  return `dev@mac ${cwd} %`;
}

function sourceOf(project: Project | null, t: TFunction): string {
  if (!project) return t("demo.source.global");
  return project.file ? t("demo.source.file", { file: project.file }) : t("demo.source.config");
}

/** The three commands the plan asks for, plus the resolved source line. */
function versionScript(jdk: Jdk, project: Project | null, shell: ShellId, t: TFunction): ScriptLine[] {
  const winShim = "C:\\Users\\dev\\.jdeck\\shims\\java.exe";
  const winHome = "C:\\Users\\dev\\.jdeck\\current";
  return [
    { kind: "cmd", text: "java -version" },
    ...jdk.version.map((text): ScriptLine => ({ kind: "out", text })),
    { kind: "cmd", text: shell === "zsh" ? "which java" : "where java" },
    { kind: "out", text: shell === "zsh" ? "~/.jdeck/shims/java" : winShim },
    { kind: "cmd", text: shell === "cmd" ? "echo %JAVA_HOME%" : "echo $JAVA_HOME" },
    { kind: "out", text: shell === "zsh" ? "/Users/dev/.jdeck/current" : winHome },
    { kind: "meta", text: sourceOf(project, t) },
    { kind: "ok", text: t("demo.switched") },
  ];
}

export default function InteractiveDemo({ t }: { t: TFunction }) {
  const [shell, setShell] = useState<ShellId>("cmd");
  const [activeJdk, setActiveJdk] = useState<JdkId>("jdk21");
  const [project, setProject] = useState<ProjectId | null>(null);
  const [lines, setLines] = useState<TermLine[]>([]);
  const [auto, setAuto] = useState(false);

  const sessionRef = useRef(0);
  const lineIdRef = useRef(0);
  const bodyRef = useRef<HTMLDivElement | null>(null);
  const reducedRef = useRef(false);
  const autoRef = useRef(false);
  const stateRef = useRef({ activeJdk, project, shell });
  stateRef.current = { activeJdk, project, shell };

  useEffect(() => {
    const query = window.matchMedia("(prefers-reduced-motion: reduce)");
    reducedRef.current = query.matches;
    const onChange = () => {
      reducedRef.current = query.matches;
    };
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, []);

  const push = useCallback((line: ScriptLine) => {
    lineIdRef.current += 1;
    const id = lineIdRef.current;
    setLines((prev) => [...prev, { ...line, id }].slice(-90));
  }, []);

  /** Stream a script into the terminal, typing command lines character by character. */
  const run = useCallback(
    async (script: ScriptLine[], token: number, reset: boolean) => {
      if (reset) {
        lineIdRef.current = 0;
        setLines([]);
      }
      for (const line of script) {
        if (token !== sessionRef.current) return;
        if (line.kind === "cmd" && !reducedRef.current) {
          lineIdRef.current += 1;
          const id = lineIdRef.current;
          setLines((prev) => [...prev, { ...line, id, text: "" }].slice(-90));
          for (let index = 1; index <= line.text.length; index += 1) {
            await sleep(11);
            if (token !== sessionRef.current) return;
            const slice = line.text.slice(0, index);
            setLines((prev) => prev.map((item) => (item.id === id ? { ...item, text: slice } : item)));
          }
          await sleep(150);
        } else {
          await sleep(reducedRef.current ? 0 : 90);
          if (token !== sessionRef.current) return;
          push(line);
        }
      }
    },
    [push],
  );

  const replay = useCallback(() => {
    const token = ++sessionRef.current;
    const state = stateRef.current;
    const proj = state.project ? PROJECT_MAP[state.project] : null;
    const jdk = proj ? JDK_MAP[proj.jdk] : JDK_MAP[state.activeJdk];
    autoRef.current = false;
    setAuto(false);
    void run(versionScript(jdk, proj, state.shell, t), token, true);
  }, [run, t]);

  // Re-print the terminal on mount, on locale change and whenever the shell tab changes.
  useEffect(() => {
    replay();
  }, [replay, shell]);

  useEffect(() => {
    const el = bodyRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [lines]);

  useEffect(
    () => () => {
      sessionRef.current += 1;
    },
    [],
  );

  const stopAuto = useCallback(() => {
    autoRef.current = false;
    setAuto(false);
    sessionRef.current += 1;
  }, []);

  const enableJdk = useCallback(
    (id: JdkId) => {
      autoRef.current = false;
      setAuto(false);
      const token = ++sessionRef.current;
      const state = stateRef.current;
      setActiveJdk(id);
      const proj = state.project ? PROJECT_MAP[state.project] : null;
      if (proj) {
        const bound = JDK_MAP[proj.jdk];
        void run(
          [
            { kind: "cmd", text: "java -version" },
            ...bound.version.map((text): ScriptLine => ({ kind: "out", text })),
            { kind: "warn", text: t("demo.projectWins", { version: String(bound.major) }) },
            { kind: "meta", text: sourceOf(proj, t) },
          ],
          token,
          false,
        );
        return;
      }
      void run(versionScript(JDK_MAP[id], null, state.shell, t), token, false);
    },
    [run, t],
  );

  const enterProject = useCallback(
    (id: ProjectId) => {
      autoRef.current = false;
      setAuto(false);
      const token = ++sessionRef.current;
      const proj = PROJECT_MAP[id];
      const state = stateRef.current;
      setProject(id);
      void run(
        [
          { kind: "cmd", text: `cd ${state.shell === "zsh" ? proj.posix : proj.win}` },
          { kind: "meta", text: t("demo.enter", { name: proj.name }) },
          ...versionScript(JDK_MAP[proj.jdk], proj, state.shell, t),
        ],
        token,
        false,
      );
    },
    [run, t],
  );

  const leaveProject = useCallback(() => {
    autoRef.current = false;
    setAuto(false);
    const token = ++sessionRef.current;
    const state = stateRef.current;
    setProject(null);
    void run(
      [
        { kind: "cmd", text: state.shell === "cmd" ? "cd %USERPROFILE%" : "cd ~" },
        { kind: "meta", text: t("demo.leave") },
        ...versionScript(JDK_MAP[state.activeJdk], null, state.shell, t),
      ],
      token,
      false,
    );
  }, [run, t]);

  const resetDemo = useCallback(() => {
    autoRef.current = false;
    setAuto(false);
    const token = ++sessionRef.current;
    setActiveJdk("jdk21");
    setProject(null);
    void run(versionScript(JDK_21, null, stateRef.current.shell, t), token, true);
  }, [run, t]);

  const startAuto = useCallback(async () => {
    if (autoRef.current) {
      stopAuto();
      return;
    }
    const token = ++sessionRef.current;
    autoRef.current = true;
    setAuto(true);
    const sh = stateRef.current.shell;
    const alive = () => token === sessionRef.current;

    const enter = (proj: Project): ScriptLine[] => [
      { kind: "cmd", text: `cd ${sh === "zsh" ? proj.posix : proj.win}` },
      { kind: "meta", text: t("demo.enter", { name: proj.name }) },
      ...versionScript(JDK_MAP[proj.jdk], proj, sh, t),
    ];

    setActiveJdk("jdk21");
    setProject(null);
    await run(versionScript(JDK_21, null, sh, t), token, true);
    if (!alive()) return;
    await sleep(850);
    if (!alive()) return;

    setActiveJdk("jdk8");
    setProject("legacy-erp");
    await run(enter(ERP), token, true);
    if (!alive()) return;
    await sleep(1100);
    if (!alive()) return;

    setProject(null);
    await run(
      [
        { kind: "cmd", text: sh === "cmd" ? "cd %USERPROFILE%" : "cd ~" },
        { kind: "meta", text: t("demo.leave") },
        ...versionScript(JDK_21, null, sh, t),
      ],
      token,
      true,
    );
    if (!alive()) return;
    await sleep(950);
    if (!alive()) return;

    setActiveJdk("jdk25");
    setProject(null);
    await run(versionScript(JDK_25, null, sh, t), token, true);
    if (!alive()) return;

    autoRef.current = false;
    setAuto(false);
  }, [run, stopAuto, t]);

  const effectiveId: JdkId = project ? PROJECT_MAP[project].jdk : activeJdk;
  const activeProject = project ? PROJECT_MAP[project] : null;
  const prompt = promptOf(activeProject, shell);

  return (
    <section id="demo" className="relative mx-auto mt-8 w-full max-w-7xl px-4 sm:mt-12 sm:px-6 lg:px-8">
      <div data-reveal className="mx-auto max-w-3xl text-center">
        <span className="inline-flex items-center gap-2 rounded-full border border-line bg-surface px-3 py-1 font-mono text-[10px] uppercase tracking-[0.2em] text-accent">
          <Terminal className="h-3 w-3" aria-hidden="true" />
          {t("demo.eyebrow")}
        </span>
        <h2 className="mt-4 text-balance text-[clamp(1.6rem,3.8vw,2.6rem)] font-semibold leading-tight tracking-tight text-ink">
          {t("demo.title")}
        </h2>
        <p className="mx-auto mt-3 max-w-2xl text-pretty text-[14px] leading-relaxed text-muted sm:text-[15px]">
          {t("demo.subtitle")}
        </p>
      </div>

      <div
        data-reveal
        style={{ transitionDelay: "90ms" }}
        className="mt-8 rounded-[26px] border border-line bg-surface p-1.5 shadow-[0_60px_140px_-70px_rgba(2,6,23,0.95)] backdrop-blur-xl sm:p-2"
      >
        <div className="overflow-hidden rounded-[20px] border border-white/10 bg-[#070b15]">
          {/* 窗口标题栏 */}
          <div className="flex flex-wrap items-center gap-2 border-b border-white/10 bg-white/[0.03] px-3 py-2.5 sm:px-4">
            <div className="flex items-center gap-1.5" aria-hidden="true">
              <span className="h-2.5 w-2.5 rounded-full bg-[#ff5f57]" />
              <span className="h-2.5 w-2.5 rounded-full bg-[#febc2e]" />
              <span className="h-2.5 w-2.5 rounded-full bg-[#28c840]" />
            </div>
            <span className="ml-1 hidden truncate font-mono text-[11px] text-slate-500 sm:inline">
              {t("demo.window")}
            </span>
            <div className="ml-auto flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => void startAuto()}
                className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 font-mono text-[11px] transition-colors ${
                  auto
                    ? "border-amber-400/40 bg-amber-400/10 text-amber-300"
                    : "border-white/10 bg-white/[0.04] text-slate-300 hover:border-white/20 hover:text-white"
                }`}
              >
                {auto ? <Square className="h-3 w-3" /> : <Play className="h-3 w-3" />}
                <span>{auto ? t("demo.stop") : t("demo.auto")}</span>
              </button>
              <button
                type="button"
                onClick={resetDemo}
                aria-label={t("demo.reset")}
                title={t("demo.reset")}
                className="grid h-[30px] w-[30px] place-items-center rounded-lg border border-white/10 bg-white/[0.04] text-slate-400 transition-colors hover:text-white"
              >
                <RotateCcw className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>

          <div className="grid lg:grid-cols-[minmax(0,0.92fr)_minmax(0,1.08fr)]">
            {/* 左侧：模拟桌面端 */}
            <div className="border-b border-white/10 p-3 sm:p-4 lg:border-b-0 lg:border-r">
              <div className="flex items-center justify-between">
                <span className="font-mono text-[10px] uppercase tracking-[0.18em] text-slate-500">
                  {t("demo.installed")}
                </span>
                <span className="font-mono text-[10px] text-slate-600">{JDKS.length}</span>
              </div>

              <ul className="mt-2 space-y-1">
                {JDKS.map((jdk) => {
                  const isEffective = effectiveId === jdk.id;
                  return (
                    <li key={jdk.id}>
                      <button
                        type="button"
                        onClick={() => enableJdk(jdk.id)}
                        aria-pressed={activeJdk === jdk.id && !project}
                        className={`group flex w-full items-center gap-2.5 rounded-xl border px-2 py-1.5 text-left transition-all duration-300 ${
                          isEffective
                            ? "border-indigo-400/40 bg-indigo-400/10 shadow-[inset_0_1px_0_rgba(255,255,255,0.06)]"
                            : "border-transparent hover:border-white/10 hover:bg-white/[0.04]"
                        }`}
                      >
                        <span
                          className={`grid h-8 w-8 shrink-0 place-items-center rounded-lg font-mono text-[11px] transition-colors ${
                            isEffective
                              ? "bg-indigo-400/20 text-indigo-200"
                              : "bg-white/[0.04] text-slate-400 group-hover:text-slate-200"
                          }`}
                        >
                          {jdk.major}
                        </span>
                        <span className="min-w-0 flex-1">
                          <span className="flex items-center gap-1.5">
                            <span className="truncate text-[13px] font-medium text-slate-100">
                              Java {jdk.major}
                            </span>
                            <span className="shrink-0 text-[10.5px] text-slate-500">{jdk.vendor}</span>
                            {jdk.lts ? (
                              <span className="shrink-0 rounded border border-emerald-400/25 bg-emerald-400/10 px-1 py-px font-mono text-[9px] leading-tight text-emerald-300">
                                {t("demo.lts")}
                              </span>
                            ) : null}
                          </span>
                          <span className="mt-0.5 block truncate font-mono text-[10.5px] text-slate-500">
                            {jdk.display} · {jdk.arch}
                          </span>
                        </span>
                        {isEffective ? (
                          <span className="inline-flex shrink-0 items-center gap-1 rounded-md bg-indigo-400/15 px-1.5 py-1 font-mono text-[9.5px] text-indigo-200">
                            <Check className="h-2.5 w-2.5" aria-hidden="true" />
                            {t("demo.active")}
                          </span>
                        ) : (
                          <span className="shrink-0 rounded-md border border-white/10 px-1.5 py-1 font-mono text-[9.5px] text-slate-500 opacity-0 transition-opacity group-hover:opacity-100">
                            {t("demo.enable")}
                          </span>
                        )}
                      </button>
                    </li>
                  );
                })}
              </ul>

              <div className="mt-4 flex items-center justify-between">
                <span className="font-mono text-[10px] uppercase tracking-[0.18em] text-slate-500">
                  {t("demo.projects")}
                </span>
                <span className="font-mono text-[10px] text-slate-600">{PROJECTS.length}</span>
              </div>

              <div className="mt-2 space-y-1">
                {PROJECTS.map((item) => {
                  const bound = JDK_MAP[item.jdk];
                  const selected = project === item.id;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      onClick={() => enterProject(item.id)}
                      aria-pressed={selected}
                      className={`flex w-full items-center gap-2 rounded-xl border px-2 py-1.5 text-left transition-all duration-300 ${
                        selected
                          ? "border-cyan-400/35 bg-cyan-400/10"
                          : "border-transparent hover:border-white/10 hover:bg-white/[0.04]"
                      }`}
                    >
                      <FolderGit2
                        className={`h-3.5 w-3.5 shrink-0 ${selected ? "text-cyan-300" : "text-slate-500"}`}
                        aria-hidden="true"
                      />
                      <span className="min-w-0 flex-1">
                        <span className="block truncate text-[12.5px] text-slate-200">{item.name}</span>
                        <span className="block truncate font-mono text-[10px] text-slate-500">
                          {item.posix}
                        </span>
                      </span>
                      <span className="shrink-0 rounded-md border border-white/10 bg-white/[0.04] px-1.5 py-0.5 font-mono text-[9.5px] text-slate-400">
                        JDK {bound.major}
                      </span>
                    </button>
                  );
                })}
              </div>

              <div className="mt-2 flex items-center gap-1.5">
                <button
                  type="button"
                  onClick={leaveProject}
                  disabled={!project}
                  className="inline-flex items-center gap-1 rounded-lg border border-white/10 px-2 py-1 font-mono text-[10px] text-slate-400 transition-colors enabled:hover:border-white/20 enabled:hover:text-slate-200 disabled:cursor-not-allowed disabled:opacity-40"
                >
                  {t("demo.exit")}
                  <ArrowRight className="h-2.5 w-2.5" />
                </button>
                <span className="truncate font-mono text-[9.5px] text-slate-600">{t("demo.hint")}</span>
              </div>
            </div>

            {/* 右侧：实时终端 */}
            <div className="flex min-w-0 flex-col bg-[#05080f]">
              <div className="flex items-center gap-1 border-b border-white/10 px-2.5 py-2">
                {SHELLS.map((item) => (
                  <button
                    key={item}
                    type="button"
                    onClick={() => setShell(item)}
                    aria-pressed={shell === item}
                    className={`rounded-md px-2 py-1 font-mono text-[11px] transition-colors ${
                      shell === item
                        ? "bg-white/10 text-slate-100"
                        : "text-slate-500 hover:text-slate-300"
                    }`}
                  >
                    {t(SHELL_KEYS[item])}
                  </button>
                ))}
                <span className="ml-auto inline-flex items-center gap-1.5 font-mono text-[10px] text-slate-600">
                  <span className="live-dot" aria-hidden="true" />
                  {t("demo.terminal")}
                </span>
              </div>

              <div
                ref={bodyRef}
                className="term-scroll h-[286px] overflow-y-auto overflow-x-hidden px-3 py-3 sm:h-[330px] lg:h-[430px]"
              >
                {lines.map((line) => (
                  <div
                    key={line.id}
                    className="flex min-w-0 items-start gap-1.5 font-mono text-[11px] leading-[1.6] sm:text-[11.5px]"
                  >
                    {line.kind === "cmd" ? (
                      <>
                        <span
                          className="max-w-[48%] shrink-0 truncate text-emerald-400/80"
                          title={prompt}
                        >
                          {prompt}
                        </span>
                        <span className="min-w-0 break-words text-slate-100">{line.text}</span>
                      </>
                    ) : (
                      <span className={`min-w-0 break-words ${TONE[line.kind]}`}>{line.text}</span>
                    )}
                  </div>
                ))}

                <div className="mt-1 flex items-center gap-1.5 font-mono text-[11px] sm:text-[11.5px]">
                  <span className="max-w-[60%] shrink-0 truncate text-emerald-400/80" title={prompt}>
                    {prompt}
                  </span>
                  <span className="caret" aria-hidden="true" />
                </div>
              </div>

              <div className="flex items-center justify-between gap-2 border-t border-white/10 px-3 py-2 font-mono text-[10px] text-slate-600">
                <span className="inline-flex items-center gap-1.5">
                  <span className="text-slate-500">jdeck-shim</span>
                  <span className="rounded border border-white/10 px-1 py-px text-[9px]">
                    {effectiveId === "jdk8" ? "1.8" : JDK_MAP[effectiveId].display}
                  </span>
                </span>
                <span className="hidden truncate sm:inline">{t("demo.global")} · {JDK_MAP[activeJdk].major}</span>
              </div>
            </div>
          </div>
        </div>
      </div>

      <p className="mt-3 text-center text-[11px] leading-relaxed text-faint">{t("demo.footnote")}</p>
    </section>
  );
}
