import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Command as CommandIcon } from "lucide-react";
import { translate, useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import { settingsFromConfig, type Page, type MirrorPreset } from "@/lib/types";
import { useDeck } from "@/stores/deck";

interface Command {
  id: string;
  label: string;
  group: string;
  keywords: string;
  run: () => void | Promise<void>;
}

interface Props {
  open: boolean;
  onOpen: () => void;
  onClose: () => void;
  onNavigate: (page: Page) => void;
}

const mirrorPresets: Exclude<MirrorPreset, "custom">[] = ["official", "aliyun", "tencent", "huawei"];

/** Zero-dependency, keyboard-first global command palette (Ctrl/Cmd+K). */
export function CommandPalette({ open, onOpen, onClose, onNavigate }: Props) {
  const { config, acceptConfig, setError, saveSettings } = useDeck();
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const listRef = useRef<HTMLDivElement | null>(null);
  const { locale } = useI18n();

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        if (open) onClose(); else onOpen();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onOpen, onClose]);

  const commands = useMemo<Command[]>(() => {
    const t = (key: MessageKey, params?: Record<string, string | number>) => translate(locale, key, params);
    const pages: { id: Page; key: MessageKey }[] = [
      { id: "installed", key: "app.nav.installed" },
      { id: "projects", key: "app.nav.projects" },
      { id: "download", key: "app.nav.download" },
      { id: "processes", key: "app.nav.processes" },
      { id: "buildtools", key: "app.nav.buildTools" },
      { id: "doctor", key: "app.nav.doctor" },
      { id: "settings", key: "app.nav.settings" },
    ];
    const result: Command[] = [];
    const activate = async (id: string) => acceptConfig(await api.activate(id));
    const activateMaven = async (id: string) => acceptConfig(await api.activateMaven(id));
    const activateGradle = async (id: string) => acceptConfig(await api.activateGradle(id));
    for (const jdk of config?.jdks ?? []) {
      result.push({
        id: `jdk:${jdk.id}`,
        label: t("palette.command.jdk", { version: jdk.version, name: jdk.alias ? `${jdk.name} (${jdk.alias})` : jdk.name }),
        group: t("palette.group.jdk"),
        keywords: `${jdk.id} ${jdk.vendor} ${jdk.major_version} ${jdk.alias ?? ""} ${jdk.note ?? ""}`,
        run: () => activate(jdk.id),
      });
    }
    for (const maven of config?.mavens ?? []) {
      result.push({
        id: `maven:${maven.id}`,
        label: t("palette.command.maven", { version: maven.alias ? `${maven.version} (${maven.alias})` : maven.version }),
        group: t("palette.group.maven"),
        keywords: `${maven.id} ${maven.name} ${maven.alias ?? ""} ${maven.note ?? ""}`,
        run: () => activateMaven(maven.id),
      });
    }
    for (const gradle of config?.gradles ?? []) {
      result.push({
        id: `gradle:${gradle.id}`,
        label: t("palette.command.gradle", { version: gradle.alias ? `${gradle.version} (${gradle.alias})` : gradle.version }),
        group: t("palette.group.gradle"),
        keywords: `${gradle.id} ${gradle.name} ${gradle.alias ?? ""} ${gradle.note ?? ""}`,
        run: () => activateGradle(gradle.id),
      });
    }
    for (const preset of mirrorPresets) {
      const name = t(`maven.preset.${preset}.name` as MessageKey);
      result.push({
        id: `maven-mirror:${preset}`,
        label: t("palette.command.mirror.maven", { name }),
        group: t("palette.group.mirror"),
        keywords: `maven mirror ${preset}`,
        run: async () => { await api.updateMavenSettings(preset, null); },
      });
      result.push({
        id: `gradle-mirror:${preset}`,
        label: t("palette.command.mirror.gradle", { name }),
        group: t("palette.group.mirror"),
        keywords: `gradle mirror ${preset}`,
        run: async () => { await api.applyGradleMirror(preset); },
      });
    }
    for (const page of pages) {
      result.push({
        id: `page:${page.id}`,
        label: t(page.key),
        group: t("palette.group.navigate"),
        keywords: page.id,
        run: () => onNavigate(page.id),
      });
    }
    for (const binding of config?.projects ?? []) {
      const name = binding.path.split(/[\\/]/).at(-1) ?? binding.path;
      result.push({
        id: `project:${binding.path}`,
        label: t("palette.command.project", { name }),
        group: t("palette.group.project"),
        keywords: `${binding.path} ${binding.tag ?? ""}`,
        run: () => api.openProjectDirectory(binding.path),
      });
    }
    result.push(
      {
        id: "action:rescan",
        label: t("palette.action.rescan"),
        group: t("palette.group.action"),
        keywords: "scan refresh jdk",
        run: async () => { await api.scan(); acceptConfig(await api.loadConfig()); },
      },
      {
        id: "action:theme",
        label: t("palette.action.theme"),
        group: t("palette.group.action"),
        keywords: "theme dark light",
        run: async () => {
          const isDark = document.documentElement.dataset.theme === "dark";
          if (config) await saveSettings({ ...settingsFromConfig(config), theme: isDark ? "light" : "dark" });
        },
      },
      {
        id: "action:language",
        label: t("palette.action.language"),
        group: t("palette.group.action"),
        keywords: "language i18n english chinese",
        run: async () => {
          if (config) await saveSettings({ ...settingsFromConfig(config), language: locale === "en-US" ? "zh-CN" : "en-US" });
        },
      },
      {
        id: "action:doctor",
        label: t("palette.action.doctor"),
        group: t("palette.group.action"),
        keywords: "doctor health check",
        run: async () => { await api.doctor(); onNavigate("doctor"); },
      },
      {
        id: "action:copy-gradle-home",
        label: t("installed.current.copyGradleHome"),
        group: t("palette.group.action"),
        keywords: "gradle java home property copy",
        run: async () => {
          const active = config?.jdks.find((jdk) => jdk.id === config.global_jdk_id);
          if (active) await navigator.clipboard.writeText(`org.gradle.java.home=${active.path.replace(/\\/g, "/")}`);
        },
      },
      {
        id: "action:copy-shell-export",
        label: t("installed.current.copyShellExport"),
        group: t("palette.group.action"),
        keywords: "export java home shell copy",
        run: async () => {
          const active = config?.jdks.find((jdk) => jdk.id === config.global_jdk_id);
          if (active) await navigator.clipboard.writeText(`export JAVA_HOME="${active.path}"`);
        },
      },
      {
        id: "action:copy-toolchains",
        label: t("installed.current.copyToolchains"),
        group: t("palette.group.action"),
        keywords: "maven toolchains xml copy",
        run: async () => {
          const entries = (config?.jdks ?? []).map((jdk) => `  <toolchain>\n    <type>jdk</type>\n    <provides>\n      <version>${jdk.major_version === 8 ? "1.8" : jdk.major_version}</version>\n      <vendor>${jdk.vendor}</vendor>\n    </provides>\n    <configuration>\n      <jdkHome>${jdk.path}</jdkHome>\n    </configuration>\n  </toolchain>`).join("\n");
          await navigator.clipboard.writeText(`<toolchains>\n${entries}\n</toolchains>`);
        },
      },
      {
        id: "action:copy-idea-misc",
        label: t("installed.current.copyIdeaMisc"),
        group: t("palette.group.action"),
        keywords: "intellij idea misc xml language level copy",
        run: async () => {
          const active = config?.jdks.find((jdk) => jdk.id === config.global_jdk_id);
          if (active) {
            const level = active.major_version === 8 ? "JDK_1_8" : `JDK_${active.major_version}`;
            await navigator.clipboard.writeText(`<component name="ProjectRootManager" version="2" languageLevel="${level}" project-jdk-name="${active.major_version}" project-jdk-type="JavaSDK" />`);
          }
        },
      },
      {
        id: "action:mirror-bench",
        label: t("mirror.bench.start"),
        group: t("palette.group.action"),
        keywords: "mirror benchmark latency speed maven gradle",
        run: () => onNavigate("buildtools"),
      },
      {
        id: "action:open-home",
        label: t("settings.dirs.home"),
        group: t("palette.group.action"),
        keywords: "jdeck home directory data folder open",
        run: async () => { await api.openDataDir("home"); },
      },
      {
        id: "action:open-dumps",
        label: t("settings.dirs.dumps"),
        group: t("palette.group.action"),
        keywords: "dumps thread dump folder open jvm",
        run: async () => { await api.openDataDir("dumps"); },
      },
      {
        id: "action:open-backups",
        label: t("settings.dirs.backups"),
        group: t("palette.group.action"),
        keywords: "backups folder open restore",
        run: async () => { await api.openDataDir("backups"); },
      },
      {
        id: "action:copy-status-cmd",
        label: t("palette.action.copyStatusCmd"),
        group: t("palette.group.action"),
        keywords: "status compact prompt cli copy",
        run: async () => { await navigator.clipboard.writeText("jdeck-cli status --compact"); },
      },
      {
        id: "action:copy-snapshot",
        label: t("snapshot.copy"),
        group: t("palette.group.action"),
        keywords: "snapshot export json copy sanitized",
        run: async () => {
          const snapshot = await api.exportSnapshot();
          await navigator.clipboard.writeText(JSON.stringify(snapshot, null, 2));
        },
      },
      {
        id: "action:copy-doctor-md",
        label: t("doctor.copyMarkdown"),
        group: t("palette.group.action"),
        keywords: "doctor report markdown copy issue",
        run: async () => {
          const report = await api.doctor();
          const md = [`# JDeck Doctor Report (score: ${report.score})`, "", ...report.checks.map((c) => `- [${c.status}] **${c.id}** (${c.title}): ${c.detail}`)].join("\n");
          await navigator.clipboard.writeText(md);
        },
      },
    );
    return result;
  }, [config, locale, acceptConfig, saveSettings, onNavigate]);

  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase().replace(/\s+/g, "");
    if (!needle) return commands;
    return commands.filter((command) => {
      const haystack = `${command.label} ${command.keywords}`.toLowerCase().replace(/\s+/g, "");
      let cursor = 0;
      for (const character of needle) {
        cursor = haystack.indexOf(character, cursor);
        if (cursor < 0) return false;
        cursor += 1;
      }
      return true;
    });
  }, [commands, query]);

  useEffect(() => {
    if (open) setQuery("");
    setSelected(0);
  }, [open]);
  useEffect(() => setSelected(0), [query]);
  useEffect(() => {
    if (!open) return;
    listRef.current?.querySelector<HTMLElement>(`[data-index="${selected}"]`)?.scrollIntoView({ block: "nearest" });
  }, [selected, open]);

  const execute = useCallback((command: Command | undefined) => {
    if (!command) return;
    onClose();
    void Promise.resolve(command.run()).catch((error) => setError(String(error)));
  }, [onClose, setError]);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") { event.preventDefault(); onClose(); }
      else if (event.key === "ArrowDown") { event.preventDefault(); setSelected((index) => filtered.length ? (index + 1) % filtered.length : 0); }
      else if (event.key === "ArrowUp") { event.preventDefault(); setSelected((index) => filtered.length ? (index - 1 + filtered.length) % filtered.length : 0); }
      else if (event.key === "Enter") { event.preventDefault(); execute(filtered[selected]); }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, filtered, selected, execute, onClose]);

  if (!open) return null;
  const t = (key: MessageKey) => translate(locale, key);
  return <div className="fixed inset-0 z-[60] flex items-start justify-center bg-black/40 p-8 pt-[12vh]" onMouseDown={onClose}>
    <section
      role="dialog"
      aria-modal="true"
      aria-label={t("palette.aria")}
      className="panel w-full max-w-xl overflow-hidden p-0 shadow-2xl"
      onMouseDown={(event) => event.stopPropagation()}
    >
      <div className="flex items-center gap-3 border-b border-border px-4 py-3">
        <CommandIcon className="size-4 shrink-0 text-primary" />
        <input
          autoFocus
          className="w-full bg-transparent text-sm outline-none placeholder:text-muted-foreground"
          aria-label={t("palette.aria")}
          placeholder={t("palette.placeholder")}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
      </div>
      <div ref={listRef} className="max-h-[52vh] overflow-y-auto p-2">
        {!filtered.length && <p className="px-3 py-8 text-center text-sm text-muted-foreground">{t("palette.empty")}</p>}
        {filtered.map((command, index) => (
          <button
            key={command.id}
            data-index={index}
            aria-selected={selected === index}
            onMouseEnter={() => setSelected(index)}
            onClick={() => execute(command)}
            className={`flex w-full items-center justify-between gap-3 rounded-lg px-3 py-2 text-left text-sm ${selected === index ? "bg-primary/10 text-primary" : "text-foreground hover:bg-muted"}`}
          >
            <span className="min-w-0 truncate">{command.label}</span>
            <span className="badge shrink-0">{command.group}</span>
          </button>
        ))}
      </div>
      <p className="border-t border-border px-4 py-2 text-[10px] text-muted-foreground">{t("palette.hint")}</p>
    </section>
  </div>;
}
