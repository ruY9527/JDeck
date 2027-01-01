import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { ArchiveRestore, Check, Cloud, Database, Download, Gauge, Plus, RefreshCw, ShieldCheck, Trash2, TriangleAlert, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { MirrorBenchmark } from "@/components/MirrorBenchmark";
import { api } from "@/lib/ipc";
import type { GradleBackup, GradleCacheDir, GradleCatalogEntry, GradleInstall, GradleProgress, GradleStatus, MirrorPreset } from "@/lib/types";
import { useDeck } from "@/stores/deck";

const presets: { id: Exclude<MirrorPreset, "custom">; name: MessageKey; description: MessageKey }[] = [
  { id: "official", name: "maven.preset.official.name", description: "gradle.preset.official.description" },
  { id: "aliyun", name: "maven.preset.aliyun.name", description: "gradle.preset.aliyun.description" },
  { id: "tencent", name: "maven.preset.tencent.name", description: "gradle.preset.tencent.description" },
  { id: "huawei", name: "maven.preset.huawei.name", description: "gradle.preset.huawei.description" },
];

function formatSize(bytes: number | null, unknown: string): string {
  if (bytes === null) return unknown;
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KiB", "MiB", "GiB", "TiB"];
  let value = bytes / 1024;
  let unit = units[0];
  for (let index = 1; index < units.length && value >= 1024; index += 1) {
    value /= 1024;
    unit = units[index];
  }
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${unit}`;
}

/** Gradle half of the Build tools page. */
export function GradlePanel() {
  const { t } = useI18n();
  const { acceptConfig, config } = useDeck();
  const [status, setStatus] = useState<GradleStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [gradles, setGradles] = useState<GradleInstall[]>([]);
  const [active, setActive] = useState<GradleInstall | null>(null);
  const [catalog, setCatalog] = useState<GradleCatalogEntry[]>([]);
  const [cacheDirs, setCacheDirs] = useState<GradleCacheDir[]>([]);
  const [installing, setInstalling] = useState<GradleProgress | null>(null);
  const [showInstall, setShowInstall] = useState(false);
  const [useMirror, setUseMirror] = useState(false);
  const [editingMetaId, setEditingMetaId] = useState<string | null>(null);
  const [draftAlias, setDraftAlias] = useState("");
  const [draftNote, setDraftNote] = useState("");
  const [toolQuery, setToolQuery] = useState("");
  const [toolSort, setToolSort] = useState<"default" | "version" | "size">("default");
  const visibleGradles = gradles
    .filter((install) => {
      const needle = toolQuery.trim().toLowerCase();
      if (!needle) return true;
      return [install.name, install.version, install.id, install.alias ?? "", install.note ?? "", install.path].some((v) => v.toLowerCase().includes(needle));
    })
    .sort((a, b) => toolSort === "version" ? b.version.localeCompare(a.version, undefined, { numeric: true }) : toolSort === "size" ? b.size_bytes - a.size_bytes : 0);
  const saveGradleMeta = async (id: string) => {
    setPending(`meta:${id}`); setError(null);
    try {
      acceptConfig(await api.updateGradleMeta(id, draftAlias.trim() || null, draftNote.trim() || null));
      setEditingMetaId(null);
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [next, installed, current, versions, caches] = await Promise.all([
        api.gradleStatus(), api.listGradles(), api.activeGradle(), api.gradleCatalog(), api.listGradleCacheDirs(),
      ]);
      setStatus(next);
      setGradles(installed);
      setActive(current);
      setCatalog(versions);
      setCacheDirs(caches);
    } catch (cause) {
      setError(String(cause));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void refresh(); }, [refresh, config?.revision]);
  useEffect(() => {
    let closed = false;
    let dispose: (() => void) | undefined;
    void listen<GradleProgress>("gradle-install-progress", (event) => {
      if (!closed) setInstalling(event.payload);
    }).then((fn) => { if (closed) fn(); else dispose = fn; });
    return () => { closed = true; dispose?.(); };
  }, []);

  const browseGradle = async () => {
    if (pending) return;
    setPending("gradle-import");
    try {
      const selected = await api.chooseDirectory();
      if (selected) {
        acceptConfig(await api.importGradle(selected));
        setNotice(t("gradleVersions.notice.importDone"));
        await refresh();
      }
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const switchGradle = async (install: GradleInstall) => {
    if (pending) return;
    setPending(`gradle-use:${install.id}`);
    try {
      acceptConfig(await api.activateGradle(install.id));
      setNotice(t("gradleVersions.notice.activated", { version: install.version }));
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const removeInstall = async (install: GradleInstall) => {
    if (pending || !window.confirm(t("gradleVersions.remove.confirm", { version: install.version }))) return;
    setPending(`gradle-remove:${install.id}`);
    try {
      acceptConfig(await api.removeGradle(install.id));
      setNotice(t("gradleVersions.notice.removed", { version: install.version }));
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const installVersion = async (version: string) => {
    if (pending || !window.confirm(t("gradleVersions.install.confirm", { version }))) return;
    setPending(`gradle-install:${version}`);
    setInstalling({ stage: "metadata", bytes: 0, total: null, speed: 0 });
    try {
      acceptConfig(await api.installGradle(version, useMirror));
      setNotice(t("gradleVersions.notice.installed", { version }));
      setShowInstall(false);
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setInstalling(null); setPending(null); }
  };

  const cleanCache = async (dir: GradleCacheDir) => {
    const size = formatSize(dir.size_bytes, t("common.unknown"));
    if (pending || !window.confirm(t("gradle.caches.confirm", { name: dir.name, size }))) return;
    setPending(`cache:${dir.name}`);
    setError(null);
    setNotice(null);
    try {
      const removed = await api.cleanGradleCacheDir(dir.name);
      setNotice(t("gradle.caches.cleaned", { name: dir.name, size: formatSize(removed, t("common.unknown")) }));
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const apply = async (preset: Exclude<MirrorPreset, "custom">, name: MessageKey) => {
    if (pending) return;
    setPending(`preset:${preset}`);
    setError(null);
    setNotice(null);
    try {
      setStatus(await api.applyGradleMirror(preset));
      setNotice(t("gradle.notice.switched", { name: t(name) }));
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const restore = async (backup: GradleBackup) => {
    if (pending || !window.confirm(t("gradle.backup.confirm"))) return;
    setPending(`restore:${backup.id}`);
    setError(null);
    setNotice(null);
    try {
      setStatus(await api.restoreGradleBackup(backup.id));
      setNotice(t("gradle.notice.restored"));
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const disabled = pending !== null;

  return (
    <div className="space-y-6">
      <div className="flex items-start justify-between gap-4">
        <div>
          <p className="eyebrow">{t("gradle.eyebrow")}</p>
          <h2 className="mt-2 text-2xl font-semibold tracking-tight text-foreground">{t("gradle.title")}</h2>
          <p className="mt-2 text-sm text-muted-foreground">{t("gradle.subtitle")}</p>
        </div>
        <Button variant="outline" onClick={() => void refresh()} disabled={loading || disabled}>
          <RefreshCw className={loading ? "animate-spin" : ""} />{t("common.refresh")}
        </Button>
      </div>

      {error && <div className="rounded-xl border border-destructive/30 bg-destructive/5 px-4 py-3 text-sm text-destructive" role="alert">{error}</div>}
      {notice && <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/5 px-4 py-3 text-sm text-emerald-700 dark:text-emerald-400" role="status">{notice}</div>}
      {loading && !status && <section className="panel p-8 text-center text-sm text-muted-foreground">{t("gradle.loading")}</section>}

      <section className="panel p-5">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h3 className="flex items-center gap-2 font-medium text-foreground"><Download size={17} />{t("gradleVersions.title")}</h3>
            <p className="mt-1 text-xs text-muted-foreground">{t("gradleVersions.subtitle")}</p>
            <p className="mt-1 text-xs text-muted-foreground">{t("gradleVersions.active")}：{active ? `Gradle ${active.version}` : t("gradleVersions.activeNone")}</p>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" onClick={() => void browseGradle()} disabled={disabled}><Plus size={16} />{t("gradleVersions.import")}</Button>
            <Button onClick={() => setShowInstall((visible) => !visible)} disabled={disabled}>{showInstall ? <X size={16} /> : <Download size={16} />}{t("gradleVersions.install")}</Button>
          </div>
        </div>

        {installing && <p className="mt-3 rounded-lg bg-muted px-3 py-2 text-xs" role="status">{t("gradleVersions.progress", { stage: installing.stage, bytes: installing.bytes, total: installing.total ?? "?" })}</p>}
        {installing && pending?.startsWith("gradle-install:") && <Button variant="ghost" className="mt-2" onClick={() => void api.cancelGradleInstall()}>{t("gradleVersions.install.cancel")}</Button>}

        {showInstall && <div className="mt-4 space-y-2 rounded-xl border border-border p-4">
          <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">{t("gradleVersions.install.panel")}</p>
          <label className="flex items-center gap-2 text-xs text-muted-foreground">
            <input type="checkbox" checked={useMirror} onChange={(event) => setUseMirror(event.target.checked)} />
            {t("gradleVersions.install.mirror")}
          </label>
          {catalog.map((entry) => <div key={entry.version} className="flex items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
            <span className="text-sm text-foreground">Gradle {entry.version}</span>
            <Button size="sm" variant="outline" disabled={disabled || gradles.some((item) => item.version === entry.version)} onClick={() => void installVersion(entry.version)}>{t("gradleVersions.install")}</Button>
          </div>)}
        </div>}

        <div className="mt-4 space-y-2">
          {gradles.length > 0 && <div className="flex flex-wrap gap-2">
            <input className="field min-w-40 flex-1 text-xs" placeholder={t("tools.search.placeholder")} value={toolQuery} onChange={(e) => setToolQuery(e.target.value)} />
            <select className="field text-xs" aria-label={t("sort.label")} value={toolSort} onChange={(e) => setToolSort(e.target.value as typeof toolSort)}>
              <option value="default">{t("sort.default")}</option>
              <option value="version">{t("sort.versionDesc")}</option>
              <option value="size">{t("sort.sizeDesc")}</option>
            </select>
            {toolQuery && <Button type="button" size="sm" variant="ghost" onClick={() => setToolQuery("")}>{t("installed.search.clear")}</Button>}
          </div>}
          {gradles.length === 0 && <p className="text-sm text-muted-foreground">{t("gradleVersions.empty")}</p>}
          {visibleGradles.map((install) => <div key={install.id} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
            <div className="min-w-0">
              <p className="flex flex-wrap items-center gap-2 text-sm font-medium text-foreground">{install.name}
                {install.alias && <span className="badge bg-primary/15 text-primary">{install.alias}</span>}
                {active?.id === install.id && <span className="badge text-primary">{t("gradleVersions.inUse")}</span>}
                {(() => { const refs = (config?.projects ?? []).filter((p) => p.gradle_id === install.id); return refs.length > 0 ? <span className="badge" title={refs.map((p) => p.path).join("\n")}>{t("refs.projects", { count: refs.length })}</span> : null; })()}
                <span className="badge">{t(`gradleVersions.source.${install.source}` as MessageKey)}</span>
              </p>
              <p className="mt-1 break-all text-xs text-muted-foreground">{install.path} · {formatSize(install.size_bytes, t("common.unknown"))}{install.note ? ` · ${install.note}` : ""}</p>
              {editingMetaId === install.id && <form className="mt-2 flex flex-wrap gap-2" onSubmit={(e) => { e.preventDefault(); void saveGradleMeta(install.id); }}>
                <input className="field w-32 text-xs" placeholder={t("installed.meta.aliasPlaceholder")} value={draftAlias} onChange={(e) => setDraftAlias(e.target.value)} disabled={disabled} />
                <input className="field min-w-40 flex-1 text-xs" placeholder={t("installed.meta.notePlaceholder")} value={draftNote} onChange={(e) => setDraftNote(e.target.value)} disabled={disabled} />
                <Button type="submit" size="sm" disabled={disabled}>{t("installed.meta.save")}</Button>
                <Button type="button" size="sm" variant="ghost" disabled={disabled} onClick={() => setEditingMetaId(null)}>{t("common.cancel")}</Button>
              </form>}
            </div>
            <div className="flex gap-2">
              {active?.id !== install.id && <Button size="sm" variant="outline" disabled={disabled} onClick={() => void switchGradle(install)}>{t("gradleVersions.activate")}</Button>}
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void navigator.clipboard.writeText(`jdeck-cli gradle use ${install.alias ?? install.id}`)}>{t("common.copyUse")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void navigator.clipboard.writeText(install.path)}>{t("common.copyHome")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => { setEditingMetaId(install.id); setDraftAlias(install.alias ?? ""); setDraftNote(install.note ?? ""); }}>{t("installed.meta.edit")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void api.openGradleDirectory(install.id)}>{t("gradleVersions.open")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void removeInstall(install)}>{t("gradleVersions.remove")}</Button>
            </div>
          </div>)}
        </div>
      </section>

      {status && <>
        {status.preset === "custom" && <div className="flex gap-3 rounded-xl border border-amber-500/40 bg-amber-500/10 p-4 text-sm leading-6 text-amber-700 dark:text-amber-300">
          <TriangleAlert className="mt-0.5 size-4 shrink-0" />
          <span>{status.script_owned ? t("gradle.script.edited") : t("gradle.script.unmanaged")}</span>
        </div>}

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><Gauge size={17} />{t("gradle.home.title")}</h3>
          <p className="mt-2 break-all font-mono text-xs text-muted-foreground">{status.gradle_home}</p>
          <p className="mt-1 text-xs text-muted-foreground">{status.home_source === "environment" ? t("gradle.home.sourceEnv") : t("gradle.home.sourceDefault")}</p>
          <div className="mt-4 border-t border-border pt-3">
            <p className="flex flex-wrap items-center gap-2 text-sm text-foreground">
              {t("gradle.script.title")}
              <span className="badge">{status.script_exists ? t("gradle.script.exists") : t("gradle.script.absent")}</span>
              {status.script_exists && <span className={`badge ${status.script_owned ? "bg-emerald-500/15 text-emerald-600" : "text-destructive"}`}>{status.script_owned ? t("gradle.script.managed") : t("gradle.script.unmanaged")}</span>}
            </p>
            <p className="mt-1 break-all font-mono text-xs text-muted-foreground">{status.init_script}</p>
          </div>
        </section>

        <section className="panel p-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <h3 className="flex items-center gap-2 font-medium text-foreground"><Cloud size={17} />{t("gradle.preset.title")}</h3>
            {status.preset === "custom" && <span className="badge">{t("gradle.customBadge")}</span>}
          </div>
          <div className="mt-4 grid gap-3 md:grid-cols-2">
            {presets.map((preset) => <button
              key={preset.id}
              className={`rounded-xl border p-4 text-left transition ${status.preset === preset.id ? "border-primary bg-primary/5" : "border-border hover:border-muted-foreground"}`}
              onClick={() => void apply(preset.id, preset.name)}
              disabled={disabled || status.preset === "custom"}
              aria-pressed={status.preset === preset.id}
            >
              <span className="flex items-center justify-between font-medium text-foreground">{t(preset.name)}{status.preset === preset.id && <Check size={16} />}</span>
              <span className="mt-2 block break-all text-xs leading-5 text-muted-foreground">{t(preset.description)}</span>
            </button>)}
          </div>
          <MirrorBenchmark disabled={disabled || status.preset === "custom"} onSelect={(preset) => {
            const match = presets.find((item) => item.id === preset);
            if (match) void apply(preset, match.name);
          }} />
          <div className="mt-4 space-y-2">
            <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">{t("gradle.preset.current")}</p>
            {status.repositories.length === 0
              ? <p className="text-sm text-muted-foreground">{t("maven.mirror.empty")}</p>
              : <div className="rounded-lg bg-muted px-3 py-2 text-xs"><p className="break-all text-muted-foreground">{t("gradle.repositories", { value: status.repositories.join(" · ") })}</p></div>}
          </div>
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><Database size={17} />{t("gradle.caches.title")}</h3>
          <p className="mt-2 break-all font-mono text-xs text-muted-foreground">{status.caches_dir}</p>
          <p className="mt-2 text-sm text-foreground">{status.caches_size === null ? t("gradle.caches.missing") : t("gradle.caches.size", { size: formatSize(status.caches_size, t("common.unknown")) })}</p>
          {status.caches_error && <p className="mt-2 text-xs text-amber-700">{status.caches_error}</p>}
          {cacheDirs.length > 0 && <div className="mt-3 space-y-2">
            {cacheDirs.map((dir) => <div key={dir.name} className="flex items-center justify-between gap-3 rounded-lg border border-border px-3 py-2 text-xs">
              <span className="font-mono text-foreground">{dir.name}</span>
              <div className="flex items-center gap-3">
                <span className="text-muted-foreground">{formatSize(dir.size_bytes, t("common.unknown"))}</span>
                <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void cleanCache(dir)}><Trash2 size={14} />{t("gradle.caches.clean")}</Button>
              </div>
            </div>)}
          </div>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ShieldCheck size={17} />{t("gradle.cli.title")}</h3>
          {status.gradle_path
            ? <div className="mt-3 text-sm text-foreground"><p>{status.gradle_version ?? t("common.unknown")}</p><p className="mt-1 break-all text-xs text-muted-foreground">{status.gradle_path}</p></div>
            : <p className="mt-3 text-sm text-muted-foreground">{t("gradle.cli.missing")}</p>}
          {status.gradle_error && <p className="mt-2 text-xs text-amber-700">{status.gradle_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ArchiveRestore size={17} />{t("gradle.backup.title")}</h3>
          <p className="mt-1 text-xs text-muted-foreground">{t("gradle.backup.hint")}</p>
          <div className="mt-4 space-y-2">
            {status.backups.length === 0 ? <p className="text-sm text-muted-foreground">{t("gradle.backup.empty")}</p> : status.backups.map((backup) => (
              <div key={backup.id} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
                <div><p className="font-mono text-xs text-foreground">gradle-init-{backup.id}</p><p className="mt-1 text-xs text-muted-foreground">{backup.original_exists ? t("gradle.backup.restorable") : t("gradle.backup.absent")}</p></div>
                <Button variant="outline" onClick={() => void restore(backup)} disabled={disabled}>{t("gradle.backup.restore")}</Button>
              </div>
            ))}
          </div>
        </section>
      </>}
    </div>
  );
}
