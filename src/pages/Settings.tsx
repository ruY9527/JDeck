import { useEffect, useState } from "react";
import { FolderOpen, Languages, LoaderCircle, RefreshCw, Save, Sparkles, TerminalSquare } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type Language, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import { settingsFromConfig, type Settings as SettingsValue, type UpdateCheckResult } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export function Settings() {
  const { config, busy, saveSettings, chooseDirectory, setupEnvironment } = useDeck();
  const { t } = useI18n();
  const [dirty, setDirty] = useState(false);
  const [saved, setSaved] = useState(false);
  const [draft, setDraft] = useState<SettingsValue | null>(() => config ? settingsFromConfig(config) : null);
  const [available, setAvailable] = useState<UpdateCheckResult | null>(null);
  const [checking, setChecking] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);
  useEffect(() => { if (config && !dirty) setDraft(settingsFromConfig(config)); }, [config, dirty]);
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
        <input className="field w-full" aria-label={t("settings.proxy.aria")} placeholder={t("settings.proxy.placeholder")} value={draft.proxy.url} disabled={!draft.proxy.enabled} onChange={(e) => update({ proxy: { ...draft.proxy, url: e.target.value } })} />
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
          <h2 className="flex items-center gap-2"><Sparkles className="size-4 text-primary" />{t("about.title")}</h2>
          <p className="mt-1 text-sm text-muted-foreground">{t("about.currentVersion", { version: available?.current_version ?? "0.3.0" })}</p>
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
