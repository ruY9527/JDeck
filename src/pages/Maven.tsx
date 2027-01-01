import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { ArchiveRestore, Check, Cloud, Database, Download, FolderOpen, Plus, RefreshCw, ShieldCheck, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { MirrorBenchmark } from "@/components/MirrorBenchmark";
import { api } from "@/lib/ipc";
import type { MavenBackup, MavenCatalogEntry, MavenInstall, MavenProgress, MavenStaleReport, MavenStatus, MirrorPreset } from "@/lib/types";
import { useDeck } from "@/stores/deck";

const presets: { id: Exclude<MirrorPreset, "custom">; name: MessageKey; description: MessageKey }[] = [
  { id: "official", name: "maven.preset.official.name", description: "maven.preset.official.description" },
  { id: "aliyun", name: "maven.preset.aliyun.name", description: "maven.preset.aliyun.description" },
  { id: "tencent", name: "maven.preset.tencent.name", description: "maven.preset.tencent.description" },
  { id: "huawei", name: "maven.preset.huawei.name", description: "maven.preset.huawei.description" },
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

/** Maven half of the Build tools page. */
export function MavenPanel() {
  const { t } = useI18n();
  const { acceptConfig, config } = useDeck();
  const [status, setStatus] = useState<MavenStatus | null>(null);
  const [backups, setBackups] = useState<MavenBackup[]>([]);
  const [repository, setRepository] = useState("");
  const [loading, setLoading] = useState(true);
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [mavens, setMavens] = useState<MavenInstall[]>([]);
  const [active, setActive] = useState<MavenInstall | null>(null);
  const [catalog, setCatalog] = useState<MavenCatalogEntry[]>([]);
  const [installing, setInstalling] = useState<MavenProgress | null>(null);
  const [showInstall, setShowInstall] = useState(false);
  const [useMirror, setUseMirror] = useState(false);
  const [stale, setStale] = useState<MavenStaleReport | null>(null);
  const [editingMetaId, setEditingMetaId] = useState<string | null>(null);
  const [draftAlias, setDraftAlias] = useState("");
  const [draftNote, setDraftNote] = useState("");
  const [toolQuery, setToolQuery] = useState("");
  const [toolSort, setToolSort] = useState<"default" | "version" | "size">("default");
  const visibleMavens = mavens
    .filter((install) => {
      const needle = toolQuery.trim().toLowerCase();
      if (!needle) return true;
      return [install.name, install.version, install.id, install.alias ?? "", install.note ?? "", install.path].some((v) => v.toLowerCase().includes(needle));
    })
    .sort((a, b) => toolSort === "version" ? b.version.localeCompare(a.version, undefined, { numeric: true }) : toolSort === "size" ? b.size_bytes - a.size_bytes : 0);
  const saveMavenMeta = async (id: string) => {
    setPending(`meta:${id}`); setError(null);
    try {
      acceptConfig(await api.updateMavenMeta(id, draftAlias.trim() || null, draftNote.trim() || null));
      setEditingMetaId(null);
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [next, saved, installed, current, versions] = await Promise.all([
        api.mavenStatus(), api.listMavenBackups(), api.listMavens(), api.activeMaven(), api.mavenCatalog(),
      ]);
      setStatus(next);
      setRepository(next.local_repository_text);
      setBackups(saved);
      setMavens(installed);
      setActive(current);
      setCatalog(versions);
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
    void listen<MavenProgress>("maven-install-progress", (event) => {
      if (!closed) setInstalling(event.payload);
    }).then((fn) => { if (closed) fn(); else dispose = fn; });
    return () => { closed = true; dispose?.(); };
  }, []);

  const update = async (key: string, preset: MirrorPreset | null, localRepository: string | null, message: string) => {
    if (pending) return;
    setPending(key);
    setError(null);
    setNotice(null);
    try {
      const next = await api.updateMavenSettings(preset, localRepository);
      setStatus(next);
      if (localRepository !== null) setRepository(next.local_repository_text);
      setBackups(await api.listMavenBackups());
      setNotice(message);
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const restore = async (backup: MavenBackup) => {
    if (pending || !window.confirm(t("maven.backup.confirm"))) return;
    setPending(`restore:${backup.id}`);
    setError(null);
    setNotice(null);
    try {
      const next = await api.restoreMavenBackup(backup.id);
      setStatus(next);
      setRepository(next.local_repository_text);
      setBackups(await api.listMavenBackups());
      setNotice(t("maven.notice.restored"));
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const browseRepository = async () => {
    try {
      const selected = await api.chooseDirectory();
      if (selected) setRepository(selected);
    } catch (cause) {
      setError(String(cause));
    }
  };

  const browseMaven = async () => {
    if (pending) return;
    setPending("maven-import");
    try {
      const selected = await api.chooseDirectory();
      if (selected) {
        acceptConfig(await api.importMaven(selected));
        setNotice(t("mavenVersions.notice.importDone"));
        await refresh();
      }
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const switchMaven = async (install: MavenInstall) => {
    if (pending) return;
    setPending(`maven-use:${install.id}`);
    try {
      acceptConfig(await api.activateMaven(install.id));
      setNotice(t("mavenVersions.notice.activated", { version: install.version }));
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const remove = async (install: MavenInstall) => {
    if (pending || !window.confirm(t("mavenVersions.remove.confirm", { version: install.version }))) return;
    setPending(`maven-remove:${install.id}`);
    try {
      acceptConfig(await api.removeMaven(install.id));
      setNotice(t("mavenVersions.notice.removed", { version: install.version }));
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const installVersion = async (version: string) => {
    if (pending || !window.confirm(t("mavenVersions.install.confirm", { version }))) return;
    setPending(`maven-install:${version}`);
    setInstalling({ stage: "metadata", bytes: 0, total: null, speed: 0 });
    try {
      acceptConfig(await api.installMaven(version, useMirror));
      setNotice(t("mavenVersions.notice.installed", { version }));
      setShowInstall(false);
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setInstalling(null); setPending(null); }
  };

  const scanStale = async () => {
    if (pending) return;
    setPending("stale-scan");
    setError(null);
    setNotice(null);
    try {
      setStale(await api.scanMavenStaleFiles());
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const cleanStale = async () => {
    if (pending || !stale || stale.file_count === 0) return;
    if (!window.confirm(t("maven.stale.confirm", { count: stale.file_count }))) return;
    setPending("stale-clean");
    setError(null);
    setNotice(null);
    try {
      const cleaned = await api.cleanMavenStaleFiles();
      setNotice(t("maven.stale.cleaned", { count: cleaned.file_count, size: formatSize(cleaned.total_bytes, t("common.unknown")) }));
      setStale(null);
      await refresh();
    } catch (cause) { setError(String(cause)); }
    finally { setPending(null); }
  };

  const disabled = pending !== null;

  return (
    <div className="space-y-6">
      <div className="flex items-start justify-between gap-4">
        <div>
          <p className="eyebrow">{t("maven.eyebrow")}</p>
          <h2 className="mt-2 text-2xl font-semibold tracking-tight text-foreground">{t("maven.title")}</h2>
          <p className="mt-2 text-sm text-muted-foreground">{t("maven.subtitle")}</p>
        </div>
        <Button variant="outline" onClick={() => void refresh()} disabled={loading || disabled}>
          <RefreshCw className={loading ? "animate-spin" : ""} />{t("common.refresh")}
        </Button>
      </div>

      {error && <div className="rounded-xl border border-destructive/30 bg-destructive/5 px-4 py-3 text-sm text-destructive" role="alert">{error}</div>}
      {notice && <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/5 px-4 py-3 text-sm text-emerald-700 dark:text-emerald-400" role="status">{notice}</div>}
      {loading && !status && <section className="panel p-8 text-center text-sm text-muted-foreground">{t("maven.loading")}</section>}

      <section className="panel p-5">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h3 className="flex items-center gap-2 font-medium text-foreground"><Download size={17} />{t("mavenVersions.title")}</h3>
            <p className="mt-1 text-xs text-muted-foreground">{t("mavenVersions.subtitle")}</p>
            <p className="mt-1 text-xs text-muted-foreground">{t("mavenVersions.active")}：{active ? `Apache Maven ${active.version}` : t("mavenVersions.activeNone")}</p>
          </div>
          <div className="flex flex-wrap gap-2">
            <Button variant="outline" onClick={() => void browseMaven()} disabled={disabled}><Plus size={16} />{t("mavenVersions.import")}</Button>
            <Button onClick={() => setShowInstall((visible) => !visible)} disabled={disabled}>{showInstall ? <X size={16} /> : <Download size={16} />}{t("mavenVersions.install")}</Button>
          </div>
        </div>

        {installing && <p className="mt-3 rounded-lg bg-muted px-3 py-2 text-xs" role="status">{t("mavenVersions.progress", { stage: installing.stage, bytes: installing.bytes, total: installing.total ?? "?" })}</p>}
        {installing && pending?.startsWith("maven-install:") && <Button variant="ghost" className="mt-2" onClick={() => void api.cancelMavenInstall()}>{t("mavenVersions.install.cancel")}</Button>}

        {showInstall && <div className="mt-4 space-y-2 rounded-xl border border-border p-4">
          <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">{t("mavenVersions.install.panel")}</p>
          <label className="flex items-center gap-2 text-xs text-muted-foreground">
            <input type="checkbox" checked={useMirror} onChange={(event) => setUseMirror(event.target.checked)} />
            {t("mavenVersions.install.mirror")}
          </label>
          {catalog.map((entry) => <div key={entry.version} className="flex items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
            <span className="text-sm text-foreground">Apache Maven {entry.version}</span>
            <Button size="sm" variant="outline" disabled={disabled || mavens.some((install) => install.version === entry.version)} onClick={() => void installVersion(entry.version)}>{t("mavenVersions.install")}</Button>
          </div>)}
        </div>}

        <div className="mt-4 space-y-2">
          {mavens.length > 0 && <div className="flex flex-wrap gap-2">
            <input className="field min-w-40 flex-1 text-xs" placeholder={t("tools.search.placeholder")} value={toolQuery} onChange={(e) => setToolQuery(e.target.value)} />
            <select className="field text-xs" aria-label={t("sort.label")} value={toolSort} onChange={(e) => setToolSort(e.target.value as typeof toolSort)}>
              <option value="default">{t("sort.default")}</option>
              <option value="version">{t("sort.versionDesc")}</option>
              <option value="size">{t("sort.sizeDesc")}</option>
            </select>
            {toolQuery && <Button type="button" size="sm" variant="ghost" onClick={() => setToolQuery("")}>{t("installed.search.clear")}</Button>}
          </div>}
          {mavens.length === 0 && <p className="text-sm text-muted-foreground">{t("mavenVersions.empty")}</p>}
          {visibleMavens.map((install) => <div key={install.id} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
            <div className="min-w-0">
              <p className="flex flex-wrap items-center gap-2 text-sm font-medium text-foreground">{install.name}
                {install.alias && <span className="badge bg-primary/15 text-primary">{install.alias}</span>}
                {active?.id === install.id && <span className="badge text-primary">{t("mavenVersions.inUse")}</span>}
                {(() => { const refs = (config?.projects ?? []).filter((p) => p.maven_id === install.id); return refs.length > 0 ? <span className="badge" title={refs.map((p) => p.path).join("\n")}>{t("refs.projects", { count: refs.length })}</span> : null; })()}
                <span className="badge">{t(`mavenVersions.source.${install.source}` as MessageKey)}</span>
              </p>
              <p className="mt-1 break-all text-xs text-muted-foreground">{install.path} · {formatSize(install.size_bytes, t("common.unknown"))}{install.note ? ` · ${install.note}` : ""}</p>
              {editingMetaId === install.id && <form className="mt-2 flex flex-wrap gap-2" onSubmit={(e) => { e.preventDefault(); void saveMavenMeta(install.id); }}>
                <input className="field w-32 text-xs" placeholder={t("installed.meta.aliasPlaceholder")} value={draftAlias} onChange={(e) => setDraftAlias(e.target.value)} disabled={disabled} />
                <input className="field min-w-40 flex-1 text-xs" placeholder={t("installed.meta.notePlaceholder")} value={draftNote} onChange={(e) => setDraftNote(e.target.value)} disabled={disabled} />
                <Button type="submit" size="sm" disabled={disabled}>{t("installed.meta.save")}</Button>
                <Button type="button" size="sm" variant="ghost" disabled={disabled} onClick={() => setEditingMetaId(null)}>{t("common.cancel")}</Button>
              </form>}
            </div>
            <div className="flex gap-2">
              {active?.id !== install.id && <Button size="sm" variant="outline" disabled={disabled} onClick={() => void switchMaven(install)}>{t("mavenVersions.activate")}</Button>}
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void navigator.clipboard.writeText(`jdeck-cli maven use ${install.alias ?? install.id}`)}>{t("common.copyUse")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void navigator.clipboard.writeText(install.path)}>{t("common.copyHome")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => { setEditingMetaId(install.id); setDraftAlias(install.alias ?? ""); setDraftNote(install.note ?? ""); }}>{t("installed.meta.edit")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void api.openMavenDirectory(install.id)}>{t("mavenVersions.open")}</Button>
              <Button size="sm" variant="ghost" disabled={disabled} onClick={() => void remove(install)}>{t("mavenVersions.remove")}</Button>
            </div>
          </div>)}
        </div>
      </section>

      {status && <>
        <section className="panel p-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div>
              <h3 className="flex items-center gap-2 font-medium text-foreground"><Cloud size={17} />{t("maven.mirror.title")}</h3>
              <p className="mt-1 text-xs text-muted-foreground">{status.settings_exists ? t("maven.mirror.exists") : t("maven.mirror.absent")} · {status.settings_path}</p>
            </div>
            {status.preset === "custom" && <span className="badge">{t("maven.mirror.customBadge")}</span>}
          </div>
          <div className="mt-4 grid gap-3 md:grid-cols-2">
            {presets.map((preset) => <button
              key={preset.id}
              className={`rounded-xl border p-4 text-left transition ${status.preset === preset.id ? "border-primary bg-primary/5" : "border-border hover:border-muted-foreground"}`}
              onClick={() => void update(`mirror:${preset.id}`, preset.id, null, t("maven.notice.switched", { name: t(preset.name) }))}
              disabled={disabled}
              aria-pressed={status.preset === preset.id}
            >
              <span className="flex items-center justify-between font-medium text-foreground">{t(preset.name)}{status.preset === preset.id && <Check size={16} />}</span>
              <span className="mt-2 block break-all text-xs leading-5 text-muted-foreground">{t(preset.description)}</span>
            </button>)}
          </div>
          <MirrorBenchmark disabled={disabled} onSelect={(preset) => {
            const match = presets.find((item) => item.id === preset);
            if (match) void update(`mirror:${preset}`, preset, null, t("maven.notice.switched", { name: t(match.name) }));
          }} />
          <div className="mt-4 space-y-2">
            <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">{t("maven.mirror.current")}</p>
            {status.mirrors.length === 0 ? <p className="text-sm text-muted-foreground">{t("maven.mirror.empty")}</p> : status.mirrors.map((mirror, index) => (
              <div key={`${mirror.id}:${index}`} className="rounded-lg bg-muted px-3 py-2 text-xs">
                <span className="font-medium text-foreground">{mirror.name || mirror.id}</span>
                {mirror.managed && <span className="ml-2 text-emerald-700">{t("maven.mirror.managed")}</span>}
                <span className="ml-2 text-muted-foreground">{t("maven.mirror.mirrorOf", { value: mirror.mirror_of || t("maven.mirror.mirrorOfEmpty") })}</span>
                <p className="mt-1 break-all text-muted-foreground">{mirror.url || t("maven.mirror.noUrl")}</p>
              </div>
            ))}
          </div>
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><Database size={17} />{t("maven.repository.title")}</h3>
          <div className="mt-4 flex flex-col gap-2 sm:flex-row">
            <label className="sr-only" htmlFor="maven-repository">{t("maven.repository.aria")}</label>
            <input id="maven-repository" className="field flex-1" value={repository} onChange={(event) => setRepository(event.target.value)} disabled={disabled} />
            <Button variant="outline" onClick={() => void browseRepository()} disabled={disabled}><FolderOpen size={16} />{t("maven.repository.choose")}</Button>
            <Button onClick={() => void update("repository", null, repository, t("maven.notice.repository"))} disabled={disabled || !repository.trim()}>{t("maven.repository.save")}</Button>
          </div>
          <p className="mt-3 text-sm text-foreground">{t("maven.repository.actual", { path: status.local_repository })}</p>
          <p className="mt-1 text-sm text-foreground">{t("maven.repository.size", { size: formatSize(status.local_repository_size, t("common.unknown")) })}</p>
          {status.local_repository_error && <p className="mt-2 text-xs text-amber-700">{status.local_repository_error}</p>}
          <div className="mt-3 flex flex-wrap items-center gap-2">
            <Button size="sm" variant="outline" onClick={() => void scanStale()} disabled={disabled}>{t("maven.stale.scan")}</Button>
            {stale && stale.file_count > 0 && <Button size="sm" variant="outline" onClick={() => void cleanStale()} disabled={disabled}>{t("maven.stale.clean", { count: stale.file_count })}</Button>}
          </div>
          {stale && <p className="mt-2 text-xs text-muted-foreground">
            {stale.file_count > 0
              ? t("maven.stale.summary", { count: stale.file_count, size: formatSize(stale.total_bytes, t("common.unknown")) })
              : t("maven.stale.empty")}
          </p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ShieldCheck size={17} />{t("maven.cli.title")}</h3>
          {status.mvn_path ? <div className="mt-3 text-sm text-foreground"><p>{status.mvn_version}</p><p className="mt-1 break-all text-xs text-muted-foreground">{status.mvn_path}</p></div> : <p className="mt-3 text-sm text-amber-700">{status.mvn_error}</p>}
          {status.mvn_path && status.mvn_error && <p className="mt-2 text-xs text-amber-700">{status.mvn_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ArchiveRestore size={17} />{t("maven.backup.title")}</h3>
          <p className="mt-1 text-xs text-muted-foreground">{t("maven.backup.hint")}</p>
          <div className="mt-4 space-y-2">
            {backups.length === 0 ? <p className="text-sm text-muted-foreground">{t("maven.backup.empty")}</p> : backups.map((backup) => (
              <div key={backup.id} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
                <div><p className="font-mono text-xs text-foreground">maven-settings-{backup.id}</p><p className="mt-1 text-xs text-muted-foreground">{backup.original_exists ? t("maven.backup.restorable") : t("maven.backup.absent")}</p></div>
                <Button variant="outline" onClick={() => void restore(backup)} disabled={disabled}>{t("maven.backup.restore")}</Button>
              </div>
            ))}
          </div>
        </section>
      </>}
    </div>
  );
}
