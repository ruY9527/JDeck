import { useEffect, useState } from "react";
import { Download, FileJson, FolderOpen, Languages, LoaderCircle, RefreshCw, Save, Sparkles, TerminalSquare, Upload } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type Language, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import { settingsFromConfig, type BackupSummary, type MirrorProbeResult, type Settings as SettingsValue, type SnapshotPreview, type UpdateCheckResult } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export function Settings() {
  const { config, busy, saveSettings, chooseDirectory, setupEnvironment, acceptConfig, openDownload, setPage } = useDeck();
  const { t } = useI18n();
  const [dirty, setDirty] = useState(false);
  const [saved, setSaved] = useState(false);
  const [draft, setDraft] = useState<SettingsValue | null>(() => config ? settingsFromConfig(config) : null);
  const [available, setAvailable] = useState<UpdateCheckResult | null>(null);
  const [checking, setChecking] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [snapshotJson, setSnapshotJson] = useState<string | null>(null);
  const [snapshotPreview, setSnapshotPreview] = useState<SnapshotPreview | null>(null);
  const [snapshotError, setSnapshotError] = useState<string | null>(null);
  const [snapshotNotice, setSnapshotNotice] = useState<string | null>(null);
  const [snapshotBusy, setSnapshotBusy] = useState(false);
  const [snapshotOptions, setSnapshotOptions] = useState({ applyMirrors: true, applyPreferences: true, activateMatching: true, applyMetadata: true });
  const [backupKindFilter, setBackupKindFilter] = useState<"all" | "env" | "maven" | "gradle">("all");
  const [backups, setBackups] = useState<BackupSummary | null>(null);
  const [backupBusy, setBackupBusy] = useState(false);
  const [confirmPrune, setConfirmPrune] = useState(false);
  const [backupKeep, setBackupKeep] = useState(10);
  const [prunePreview, setPrunePreview] = useState<[number, number] | null>(null);
  const [showBackupsList, setShowBackupsList] = useState(false);
  const [backupNotice, setBackupNotice] = useState<string | null>(null);
  const [proxyTesting, setProxyTesting] = useState(false);
  const [proxyResult, setProxyResult] = useState<MirrorProbeResult | null>(null);
  const [showPasteSnapshot, setShowPasteSnapshot] = useState(false);
  const [pasteText, setPasteText] = useState("");
  useEffect(() => { if (config && !dirty) setDraft(settingsFromConfig(config)); }, [config, dirty]);
  useEffect(() => { void api.listBackups().then(setBackups).catch(() => {}); }, []);
  const openPruneConfirm = async () => {
    setBackupBusy(true);
    try {
      setPrunePreview(await api.previewPruneBackups(backupKeep));
      setConfirmPrune(true);
    } catch (cause) { setSnapshotError(String(cause)); }
    finally { setBackupBusy(false); }
  };
  const pruneBackups = async () => {
    setConfirmPrune(false); setBackupBusy(true); setBackupNotice(null);
    try {
      const [removed, freed] = await api.pruneBackups(backupKeep);
      setBackups(await api.listBackups());
      setBackupNotice(t("settings.backups.pruned", { count: removed, mb: (freed / (1024 * 1024)).toFixed(2) }));
    } catch (cause) { setSnapshotError(String(cause)); }
    finally { setBackupBusy(false); }
  };
  const testProxy = async () => {
    if (!draft) return;
    setProxyTesting(true); setProxyResult(null);
    try { setProxyResult(await api.testProxy(draft.proxy.enabled, draft.proxy.url)); }
    catch (cause) { setProxyResult({ preset: "official", url: "", reachable: false, latency_ms: null, status_code: null, error: String(cause) }); }
    finally { setProxyTesting(false); }
  };
  const previewPastedSnapshot = async () => {
    if (!pasteText.trim()) return;
    setSnapshotBusy(true); setSnapshotError(null); setSnapshotNotice(null);
    try {
      setSnapshotJson(pasteText);
      setSnapshotPreview(await api.previewSnapshot(pasteText));
      setShowPasteSnapshot(false);
    } catch (cause) { setSnapshotError(t("snapshot.invalid", { error: String(cause) })); }
    finally { setSnapshotBusy(false); }
  };
  if (!draft) return <p className="text-muted-foreground">{t("settings.loading")}</p>;
  const update = (patch: Partial<SettingsValue>) => { setDirty(true); setSaved(false); setDraft({ ...draft, ...patch }); };
  const check = async () => {
    setChecking(true);
    setUpdateError(null);
    try {
      setAvailable(await api.checkForUpdates());
    } catch (cause) {
      setAvailable(null);
      setUpdateError(`${t("about.offline")} ${String(cause)}`);
    } finally {
      setChecking(false);
    }
  };
  const cancel = async () => {
    try { await api.cancelUpdateCheck(); } catch { /* nothing was running any more */ }
  };
  const openRelease = async (url: string) => {
    try {
      await api.openExternalUrl(url);
    } catch (cause) {
      setUpdateError(String(cause));
    }
  };
  const exportSnapshot = async () => {
    setSnapshotBusy(true); setSnapshotError(null); setSnapshotNotice(null);
    try { setSnapshotJson(JSON.stringify(await api.exportSnapshot(), null, 2)); setSnapshotPreview(null); }
    catch (cause) { setSnapshotError(String(cause)); }
    finally { setSnapshotBusy(false); }
  };
  const importSnapshot = async (file: File | undefined) => {
    if (!file) return;
    setSnapshotBusy(true); setSnapshotError(null); setSnapshotNotice(null);
    try {
      const text = await file.text();
      setSnapshotJson(text);
      setSnapshotPreview(await api.previewSnapshot(text));
    } catch (cause) { setSnapshotError(t("snapshot.invalid", { error: String(cause) })); }
    finally { setSnapshotBusy(false); }
  };
  const applySnapshot = async () => {
    if (!snapshotJson) return;
    setSnapshotBusy(true); setSnapshotError(null); setSnapshotNotice(null);
    try {
      const result = await api.applySnapshot(snapshotJson, snapshotOptions);
      acceptConfig(result.config);
      setSnapshotPreview(await api.previewSnapshot(snapshotJson));
      setSnapshotNotice(t("snapshot.applied", { count: result.applied.length, skipped: result.skipped.length }));
    } catch (cause) { setSnapshotError(String(cause)); }
    finally { setSnapshotBusy(false); }
  };
  const downloadSnapshot = () => {
    if (!snapshotJson) return;
    const url = URL.createObjectURL(new Blob([snapshotJson], { type: "application/json" }));
    const anchor = document.createElement("a");
    anchor.href = url; anchor.download = "jdeck-snapshot.json"; anchor.click();
    URL.revokeObjectURL(url);
  };
  const checks: { key: "sync_system_java_home" | "close_to_tray" | "launch_at_login"; title: MessageKey; detail: MessageKey }[] = [
    { key: "sync_system_java_home", title: "settings.desktop.syncJavaHome.title", detail: "settings.desktop.syncJavaHome.detail" },
    { key: "close_to_tray", title: "settings.desktop.closeToTray.title", detail: "settings.desktop.closeToTray.detail" },
    { key: "launch_at_login", title: "settings.desktop.launchAtLogin.title", detail: "settings.desktop.launchAtLogin.detail" },
  ];
  const themes: { value: SettingsValue["theme"]; label: MessageKey }[] = [
    { value: "system", label: "settings.appearance.themeSystem" },
    { value: "light", label: "settings.appearance.themeLight" },
    { value: "dark", label: "settings.appearance.themeDark" },
  ];
  const languages: { value: Language; label: MessageKey }[] = [
    { value: "system", label: "settings.language.system" },
    { value: "zh-CN", label: "settings.language.zhCN" },
    { value: "en-US", label: "settings.language.enUS" },
  ];
  return <div>
    <header className="page-header"><div><p className="eyebrow">{t("settings.eyebrow")}</p><h1>{t("settings.title")}</h1><p>{t("settings.subtitle")}</p></div></header>
    <form className="space-y-5" onSubmit={async (event) => { event.preventDefault(); if (await saveSettings(draft)) { setDirty(false); setSaved(true); } }}>
      <section className="panel space-y-4">
        <h2>{t("settings.storage.title")}</h2>
        <div className="flex gap-2">
          <input className="field flex-1" aria-label={t("settings.storage.aria")} value={draft.jdks_dir} onChange={(e) => update({ jdks_dir: e.target.value })} />
          <Button type="button" variant="outline" size="icon" aria-label={t("settings.storage.choose")} disabled={busy} onClick={async () => { const path = await chooseDirectory(); if (path) update({ jdks_dir: path }); }}><FolderOpen /></Button>
        </div>
        <p className="hint">{t("settings.storage.hint")}</p>
      </section>
      <section className="panel space-y-4">
        <h2>{t("settings.desktop.title")}</h2>
        {checks.map((check) => <label key={check.key} className="flex items-center justify-between gap-5">
          <span><span className="block text-sm font-medium">{t(check.title)}</span><span className="hint">{t(check.detail)}</span></span>
          <input type="checkbox" className="size-4 accent-[var(--primary)]" checked={draft[check.key]} onChange={(e) => update({ [check.key]: e.target.checked })} />
        </label>)}
        <Button type="button" variant="outline" disabled={busy || !config?.global_jdk_id} onClick={() => void setupEnvironment()}><TerminalSquare />{t("settings.desktop.initPath")}</Button>
      </section>
      <section className="panel space-y-4">
        <h2>{t("settings.proxy.title")}</h2>
        <label className="flex items-center gap-3 text-sm"><input type="checkbox" checked={draft.proxy.enabled} onChange={(e) => update({ proxy: { ...draft.proxy, enabled: e.target.checked } })} />{t("settings.proxy.enable")}</label>
        <div className="flex flex-wrap gap-2">
          <input className="field min-w-0 flex-1" aria-label={t("settings.proxy.aria")} placeholder={t("settings.proxy.placeholder")} value={draft.proxy.url} disabled={!draft.proxy.enabled} onChange={(e) => update({ proxy: { ...draft.proxy, url: e.target.value } })} />
          <Button type="button" variant="outline" disabled={proxyTesting} onClick={() => void testProxy()}>{proxyTesting ? <LoaderCircle className="animate-spin" /> : <RefreshCw />}{t("settings.proxy.test")}</Button>
        </div>
        {proxyResult && <p role="status" className={`text-xs ${proxyResult.reachable ? "text-emerald-600" : "text-destructive"}`}>
          {proxyResult.reachable ? t("settings.proxy.ok", { ms: proxyResult.latency_ms ?? 0, code: proxyResult.status_code ?? 200 }) : t("settings.proxy.fail", { error: proxyResult.error ?? "unreachable" })}
        </p>}
        <p className="hint">{t("settings.proxy.hint")}</p>
      </section>
      <section className="panel space-y-4">
        <h2>{t("settings.appearance.title")}</h2>
        <label className="flex items-center justify-between gap-4 text-sm"><span>{t("settings.appearance.theme")}</span>
          <select className="field" value={draft.theme} onChange={(e) => update({ theme: e.target.value as SettingsValue["theme"] })}>
            {themes.map((theme) => <option key={theme.value} value={theme.value}>{t(theme.label)}</option>)}
          </select>
        </label>
        <label className="flex items-center justify-between gap-4 text-sm"><span className="flex items-center gap-2"><Languages className="size-4 text-primary" />{t("settings.language.label")}</span>
          <select className="field" value={draft.language} onChange={(e) => update({ language: e.target.value as Language })}>
            {languages.map((language) => <option key={language.value} value={language.value}>{t(language.label)}</option>)}
          </select>
        </label>
        <p className="hint">{t("settings.language.hint")}</p>
      </section>
      <div className="flex items-center gap-4">
        <Button disabled={busy || !dirty} type="submit"><Save />{t("settings.save")}</Button>
        {saved && <span role="status" className="text-sm text-emerald-600">{t("settings.saved")}</span>}
      </div>
    </form>

    <section className="panel mt-5 space-y-4">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="flex items-center gap-2"><FileJson className="size-4 text-primary" />{t("snapshot.title")}</h2>
          <p className="hint">{t("snapshot.subtitle")}</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button type="button" variant="outline" disabled={snapshotBusy} onClick={() => void exportSnapshot()}><Download />{t("snapshot.export")}</Button>
          <Button type="button" variant="outline" disabled={snapshotBusy} onClick={() => setShowPasteSnapshot((prev) => !prev)}>{t("snapshot.paste")}</Button>
          <label className="inline-flex h-9 items-center gap-2 rounded-lg border border-border px-3 text-xs hover:bg-muted">
            <Upload className="size-4" />{t("snapshot.import")}
            <input type="file" accept="application/json,.json" className="hidden" onChange={(event) => { const file = event.target.files?.[0]; event.target.value = ""; void importSnapshot(file); }} />
          </label>
        </div>
      </div>
      {showPasteSnapshot && <div className="space-y-2 rounded-lg border border-border p-3">
        <textarea className="field min-h-28 w-full font-mono text-xs" placeholder={t("snapshot.pastePlaceholder")} value={pasteText} onChange={(e) => setPasteText(e.target.value)} />
        <div className="flex gap-2">
          <Button type="button" size="sm" disabled={snapshotBusy || !pasteText.trim()} onClick={() => void previewPastedSnapshot()}>{t("snapshot.previewPaste")}</Button>
          <Button type="button" size="sm" variant="ghost" onClick={() => setShowPasteSnapshot(false)}>{t("common.cancel")}</Button>
        </div>
      </div>}
      {snapshotError && <p role="alert" className="rounded-lg border border-destructive/30 bg-destructive/5 p-3 text-xs text-destructive">{snapshotError}</p>}
      {snapshotNotice && <p role="status" className="rounded-lg border border-emerald-500/30 bg-emerald-500/5 p-3 text-xs text-emerald-700 dark:text-emerald-400">{snapshotNotice}</p>}
      {snapshotJson && <div className="space-y-3">
        <div className="flex flex-wrap items-center gap-2">
          <Button type="button" size="sm" variant="outline" onClick={() => void navigator.clipboard.writeText(snapshotJson)}>{t("snapshot.copy")}</Button>
          <Button type="button" size="sm" variant="outline" onClick={downloadSnapshot}>{t("snapshot.download")}</Button>
        </div>
        <pre className="max-h-40 overflow-auto rounded-lg bg-muted p-3 text-[10px] leading-5">{snapshotJson}</pre>
        {snapshotPreview ? <>
          <div className="space-y-1">
            {snapshotPreview.items.map((item) => <div key={`${item.kind}:${item.key}`} className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border px-3 py-2 text-xs">
              <span className="text-foreground">{item.label} <span className="text-muted-foreground">{item.detail}</span></span>
              <span className="badge">{t(`snapshot.${item.status}` as MessageKey)}</span>
            </div>)}
          </div>
          {!!snapshotPreview.missing_jdks.length && <div className="flex flex-wrap items-center gap-3 rounded-lg border border-amber-500/30 bg-amber-500/5 p-3 text-xs">
            <span>{t("snapshot.missingHint", { count: snapshotPreview.missing_jdks.length })}</span>
            <Button type="button" size="sm" variant="outline" onClick={() => openDownload(snapshotPreview.download_majors[0] ?? 21)}>{t("snapshot.goDownload")}</Button>
          </div>}
          {!!snapshotPreview.missing_mavens.length && <div className="flex flex-wrap items-center gap-3 rounded-lg border border-amber-500/30 bg-amber-500/5 p-3 text-xs">
            <span>{t("snapshot.missingMavenHint", { count: snapshotPreview.missing_mavens.length })}</span>
            <Button type="button" size="sm" variant="outline" onClick={() => setPage("buildtools")}>{t("snapshot.goBuildTools")}</Button>
          </div>}
          {!!snapshotPreview.missing_gradles?.length && <div className="flex flex-wrap items-center gap-3 rounded-lg border border-amber-500/30 bg-amber-500/5 p-3 text-xs">
            <span>{t("snapshot.missingGradleHint", { count: snapshotPreview.missing_gradles.length })}</span>
            <Button type="button" size="sm" variant="outline" onClick={() => setPage("buildtools")}>{t("snapshot.goBuildTools")}</Button>
          </div>}
          <div className="flex flex-wrap gap-4 text-xs">
            <label className="flex items-center gap-2"><input type="checkbox" checked={snapshotOptions.applyMirrors} onChange={(e) => setSnapshotOptions({ ...snapshotOptions, applyMirrors: e.target.checked })} />{t("snapshot.applyMirrors")}</label>
            <label className="flex items-center gap-2"><input type="checkbox" checked={snapshotOptions.applyPreferences} onChange={(e) => setSnapshotOptions({ ...snapshotOptions, applyPreferences: e.target.checked })} />{t("snapshot.applyPreferences")}</label>
            <label className="flex items-center gap-2"><input type="checkbox" checked={snapshotOptions.activateMatching} onChange={(e) => setSnapshotOptions({ ...snapshotOptions, activateMatching: e.target.checked })} />{t("snapshot.activateMatching")}</label>
            <label className="flex items-center gap-2"><input type="checkbox" checked={snapshotOptions.applyMetadata} onChange={(e) => setSnapshotOptions({ ...snapshotOptions, applyMetadata: e.target.checked })} />{t("snapshot.applyMetadata")}</label>
          </div>
          <Button type="button" disabled={snapshotBusy} onClick={() => void applySnapshot()}>{t("snapshot.apply")}</Button>
        </> : <p className="hint">{t("snapshot.noPreview")}</p>}
      </div>}
    </section>

    <section className="panel mt-5 space-y-4">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="flex items-center gap-2"><FileJson className="size-4 text-primary" />{t("settings.dirs.title")}</h2>
          <p className="hint">{t("settings.dirs.hint")}</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button type="button" size="sm" variant="outline" onClick={() => void api.openDataDir("home")}>{t("settings.dirs.home")}</Button>
          <Button type="button" size="sm" variant="outline" onClick={() => void api.openDataDir("backups")}>{t("settings.dirs.backups")}</Button>
          <Button type="button" size="sm" variant="outline" onClick={() => void api.openDataDir("dumps")}>{t("settings.dirs.dumps")}</Button>
          <Button type="button" size="sm" variant="outline" onClick={() => void navigator.clipboard.writeText(`${backups?.directory ? backups.directory.replace(/[\\/]backups$/, "") : "~/.jdeck"}/config.json`)}>{t("settings.dirs.copyConfigPath")}</Button>
        </div>
      </div>
      {backups && <div className="space-y-3 border-t border-border pt-3 text-xs">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <span className="text-muted-foreground">{t("settings.backups.summary", { count: backups.count, mb: (backups.total_bytes / (1024 * 1024)).toFixed(2) })}</span>
          <div className="flex flex-wrap items-center gap-2">
            <Button type="button" size="sm" variant="ghost" disabled={!backups.entries.length} onClick={() => setShowBackupsList((prev) => !prev)}>{showBackupsList ? t("processes.collapse") : t("processes.expand")}</Button>
            <select className="field h-8 py-0 text-xs" aria-label={t("settings.backups.keepLabel")} value={backupKeep} onChange={(e) => setBackupKeep(Number(e.target.value))}>
              {[5, 10, 20, 50].map((n) => <option key={n} value={n}>{t("settings.backups.keepOption", { count: n })}</option>)}
            </select>
            <Button type="button" size="sm" variant="outline" disabled={backupBusy || backups.count <= backupKeep} onClick={() => void openPruneConfirm()}>{t("settings.backups.prune")}</Button>
          </div>
        </div>
        {showBackupsList && backups.entries.length > 0 && <div className="space-y-2 rounded-lg border border-border p-2">
          <div className="flex flex-wrap gap-1">
            {(["all", "env", "maven", "gradle"] as const).map((kind) => <button key={kind} type="button" className={`badge cursor-pointer ${backupKindFilter === kind ? "bg-primary/15 text-primary" : ""}`} onClick={() => setBackupKindFilter(kind)}>{kind === "all" ? t("processes.filterAll") : kind}</button>)}
          </div>
          <div className="max-h-40 space-y-1 overflow-auto">
            {backups.entries.filter((entry) => backupKindFilter === "all" || (entry.kind ?? "other") === backupKindFilter).map((entry) => <div key={entry.name} className="flex items-center justify-between gap-2 text-[11px] text-muted-foreground">
              <span className="truncate font-mono">{entry.name}</span>
              <span className="shrink-0">{entry.kind ? `${entry.kind} · ` : ""}{(entry.size_bytes / 1024).toFixed(1)} KB</span>
            </div>)}
          </div>
        </div>}
      </div>}
      {backupNotice && <p role="status" className="text-xs text-emerald-600">{backupNotice}</p>}
    </section>

    {confirmPrune && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6">
      <section role="alertdialog" aria-modal="true" className="panel max-w-md space-y-4 shadow-xl">
        <h2>{t("settings.backups.confirmTitle")}</h2>
        <p className="text-sm leading-6 text-muted-foreground">{t("settings.backups.confirmPreview", { count: prunePreview?.[0] ?? 0, mb: ((prunePreview?.[1] ?? 0) / (1024 * 1024)).toFixed(2) })}</p>
        <div className="flex justify-end gap-2">
          <Button variant="outline" autoFocus onClick={() => setConfirmPrune(false)}>{t("common.cancel")}</Button>
          <Button onClick={() => void pruneBackups()}>{t("common.confirm")}</Button>
        </div>
      </section>
    </div>}

    <section className="panel mt-5 space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2>{t("settings.disk.title")}</h2>
        <Button type="button" size="sm" variant="outline" onClick={() => setPage("buildtools")}>{t("snapshot.goBuildTools")}</Button>
      </div>
      {(() => {
        const jdkBytes = config?.jdks.reduce((sum, item) => sum + item.size_bytes, 0) ?? 0;
        const mvnBytes = config?.mavens.reduce((sum, item) => sum + item.size_bytes, 0) ?? 0;
        const grdBytes = config?.gradles.reduce((sum, item) => sum + item.size_bytes, 0) ?? 0;
        const bkpBytes = backups?.total_bytes ?? 0;
        const total = Math.max(jdkBytes + mvnBytes + grdBytes + bkpBytes, 1);
        const mb = (bytes: number) => (bytes / (1024 * 1024)).toFixed(1);
        return <div className="space-y-2 text-xs">
          <div className="flex h-2 w-full overflow-hidden rounded-full bg-muted">
            <div className="bg-primary" style={{ width: `${(jdkBytes / total) * 100}%` }} />
            <div className="bg-emerald-500" style={{ width: `${(mvnBytes / total) * 100}%` }} />
            <div className="bg-amber-500" style={{ width: `${(grdBytes / total) * 100}%` }} />
            <div className="bg-muted-foreground/50" style={{ width: `${(bkpBytes / total) * 100}%` }} />
          </div>
          <div className="flex flex-wrap gap-3 text-muted-foreground">
            <span>JDK: {mb(jdkBytes)} MB</span>
            <span>Maven: {mb(mvnBytes)} MB</span>
            <span>Gradle: {mb(grdBytes)} MB</span>
            <span>Backups: {mb(bkpBytes)} MB</span>
          </div>
        </div>;
      })()}
    </section>

    <section className="panel mt-5 space-y-4">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="flex items-center gap-2"><Sparkles className="size-4 text-primary" />{t("about.title")}</h2>
          <p className="mt-1 text-sm text-muted-foreground">{t("about.currentVersion", { version: available?.current_version ?? "2.6.0" })}</p>
        </div>
        <Button type="button" variant="outline" disabled={false} onClick={() => void (checking ? cancel() : check())}>
          {checking ? <LoaderCircle className="animate-spin" /> : <RefreshCw />}{checking ? t("about.cancel") : t("about.check")}
        </Button>
      </div>
      {updateError && <p role="alert" className="break-words rounded-lg border border-destructive/30 bg-destructive/5 p-3 text-xs text-destructive">{updateError}</p>}
      {available && !updateError && <div className="space-y-2 rounded-lg border border-border p-4 text-sm">
        <p className="font-medium text-foreground">{available.has_update ? t("about.available", { version: available.latest_version }) : t("about.upToDate")}</p>
        {available.has_update && <>
          {available.published_at && <p className="text-xs text-muted-foreground">{t("about.published", { date: available.published_at.slice(0, 10) })}</p>}
          {available.notes_summary && <div>
            <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">{t("about.notes")}</p>
            <p className="mt-1 whitespace-pre-wrap break-words text-xs leading-6 text-muted-foreground">{available.notes_summary}</p>
          </div>}
          <p className="break-all text-xs text-muted-foreground">{available.recommended_asset ? t("about.asset", { name: available.recommended_asset }) : t("about.noAsset")}</p>
          <Button type="button" size="sm" onClick={() => void openRelease(available.release_url)}>{t("about.open")}</Button>
        </>}
      </div>}
      <p className="hint">{t("about.disabledNote")}</p>
    </section>
  </div>;
}
