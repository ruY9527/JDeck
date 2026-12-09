import { useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { AlertCircle, Boxes, Coffee, Download as DownloadIcon, FolderKanban, Stethoscope, Layers3, Moon, Settings2, Sun, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Installed } from "@/pages/Installed";
import { Settings } from "@/pages/Settings";
import { Download } from "@/pages/Download";
import { Projects } from "@/pages/Projects";
import Maven from "@/pages/Maven";
import { Doctor } from "@/pages/Doctor";
import { settingsFromConfig, type Config, type Page, type DownloadProgress } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export default function App() {
  const { config, page, error, busy, setPage, setError, refresh, acceptConfig, acceptProgress, saveSettings } = useDeck();
  const [resolvedTheme, setResolvedTheme] = useState<"light" | "dark">(() => window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");
  useEffect(() => {
    let closed = false;
    let subscriptions: UnlistenFn[] = [];
    if (isTauri()) {
      void Promise.allSettled([
        listen<Config>("config-changed", (event) => acceptConfig(event.payload)),
        listen<string>("operation-error", (event) => setError(event.payload)),
        listen<Page>("navigate", (event) => setPage(event.payload)),
        listen<DownloadProgress>("download-progress", (event) => acceptProgress(event.payload)),
      ]).then((results) => {
        const listeners = results.flatMap((result) => result.status === "fulfilled" ? [result.value] : []);
        if (closed) { listeners.forEach((dispose) => dispose()); return; }
        subscriptions = listeners;
        for (const result of results) if (result.status === "rejected") setError(String(result.reason));
        void refresh();
      });
    } else {
      void refresh();
    }
    return () => { closed = true; subscriptions.forEach((dispose) => dispose()); };
  }, [acceptConfig, acceptProgress, refresh, setError, setPage]);
  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const theme = config?.theme === "system" || !config ? (media.matches ? "dark" : "light") : config.theme;
      document.documentElement.dataset.theme = theme;
      setResolvedTheme(theme);
    };
    apply(); media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [config?.theme]);
  const navigation = [{ id: "installed" as const, label: "已安装", icon: Coffee }, { id: "projects" as const, label: "项目环境", icon: FolderKanban }, { id: "download" as const, label: "下载中心", icon: DownloadIcon }, { id: "maven" as const, label: "Maven 管家", icon: Boxes }, { id: "doctor" as const, label: "环境体检", icon: Stethoscope }, { id: "settings" as const, label: "设置", icon: Settings2 }];
  return <div className="flex h-dvh min-h-[540px] bg-background text-foreground"><aside className="flex w-44 shrink-0 flex-col border-r border-border bg-card/60 p-4"><div className="mb-9 mt-2 flex items-center gap-2.5 px-1"><div className="rounded-xl bg-primary p-2 text-primary-foreground"><Layers3 className="size-5" /></div><span className="text-xl font-bold tracking-tight">JDeck<span className="text-primary">.</span></span></div><nav aria-label="主导航" className="space-y-1">{navigation.map(({ id, label, icon: Icon }) => <button key={id} aria-current={page === id ? "page" : undefined} onClick={() => setPage(id)} className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2.5 text-sm transition-colors ${page === id ? "bg-primary/10 font-medium text-primary" : "text-muted-foreground hover:bg-muted"}`}><Icon className="size-4" />{label}</button>)}</nav><div className="mt-auto border-t border-border pt-4"><div className="mb-3 flex items-center justify-between"><span className="badge">v0.2.0</span><Button variant="ghost" size="icon" aria-label="切换明暗主题" disabled={busy || !config} onClick={() => { if (config) void saveSettings({ ...settingsFromConfig(config), theme: resolvedTheme === "dark" ? "light" : "dark" }); }}>{resolvedTheme === "dark" ? <Sun /> : <Moon />}</Button></div><p className="text-[10px] leading-5 text-muted-foreground">Java environments.<br />Beautifully managed.</p></div></aside><main className="min-w-0 flex-1 overflow-y-auto p-7">{error && <div role="alert" className="mb-5 flex items-start gap-2 rounded-xl border border-destructive/30 bg-destructive/5 p-4 text-sm text-destructive"><AlertCircle className="mt-0.5 size-4 shrink-0" /><span className="min-w-0 flex-1 break-words">{error}</span><button aria-label="关闭提示" onClick={() => setError(null)}><X className="size-4" /></button></div>}{page === "installed" ? <Installed /> : page === "projects" ? <Projects /> : page === "download" ? <Download /> : page === "maven" ? <Maven /> : page === "doctor" ? <Doctor /> : <Settings />}</main></div>;
}
