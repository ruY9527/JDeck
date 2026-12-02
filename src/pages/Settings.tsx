import { useEffect, useState } from "react";
import { FolderOpen, Save, TerminalSquare } from "lucide-react";
import { Button } from "@/components/ui/button";
import { settingsFromConfig, type Settings as SettingsValue } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export function Settings() {
  const { config, busy, saveSettings, chooseDirectory, setupEnvironment } = useDeck();
  const [dirty, setDirty] = useState(false);
  const [saved, setSaved] = useState(false);
  const [draft, setDraft] = useState<SettingsValue | null>(() => config ? settingsFromConfig(config) : null);
  useEffect(() => { if (config && !dirty) setDraft(settingsFromConfig(config)); }, [config, dirty]);
  if (!draft) return <p className="text-muted-foreground">正在读取设置…</p>;
  const update = (patch: Partial<SettingsValue>) => { setDirty(true); setSaved(false); setDraft({ ...draft, ...patch }); };
  const checks: { key: "sync_system_java_home" | "close_to_tray" | "launch_at_login"; title: string; detail: string }[] = [
    { key: "sync_system_java_home", title: "写入用户级 JAVA_HOME", detail: "指向 JDeck current。关闭后停止写入；已有变更可通过环境备份回退。" },
    { key: "close_to_tray", title: "关闭窗口时保留托盘", detail: "继续在托盘或菜单栏快速切换 Java 版本。" },
    { key: "launch_at_login", title: "登录时启动 JDeck", detail: "登录系统后在后台启动，默认隐藏主窗口。" },
  ];
  return <div>
    <header className="page-header"><div><p className="eyebrow">MAKE IT YOURS</p><h1>设置</h1><p>本地环境、网络与桌面偏好。</p></div></header>
    <form className="space-y-5" onSubmit={async (event) => { event.preventDefault(); if (await saveSettings(draft)) { setDirty(false); setSaved(true); } }}>
      <section className="panel space-y-4"><h2>JDK 存储目录</h2><div className="flex gap-2"><input className="field flex-1" aria-label="JDK 存储目录" value={draft.jdks_dir} onChange={(e) => update({ jdks_dir: e.target.value })} /><Button type="button" variant="outline" size="icon" aria-label="选择存储目录" disabled={busy} onClick={async () => { const path = await chooseDirectory(); if (path) update({ jdks_dir: path }); }}><FolderOpen /></Button></div><p className="hint">用于后续安装。更改目录不会移动已有 JDK。</p></section>
      <section className="panel space-y-4"><h2>终端与桌面</h2>{checks.map((check) => <label key={check.key} className="flex items-center justify-between gap-5"><span><span className="block text-sm font-medium">{check.title}</span><span className="hint">{check.detail}</span></span><input type="checkbox" className="size-4 accent-[var(--primary)]" checked={draft[check.key]} onChange={(e) => update({ [check.key]: e.target.checked })} /></label>)}<Button type="button" variant="outline" disabled={busy || !config?.global_jdk_id} onClick={() => void setupEnvironment()}><TerminalSquare />初始化终端 PATH</Button></section>
      <section className="panel space-y-4"><h2>网络代理</h2><label className="flex items-center gap-3 text-sm"><input type="checkbox" checked={draft.proxy.enabled} onChange={(e) => update({ proxy: { ...draft.proxy, enabled: e.target.checked } })} />启用 HTTP / SOCKS5 代理</label><input className="field w-full" aria-label="代理地址" placeholder="http://127.0.0.1:7897" value={draft.proxy.url} disabled={!draft.proxy.enabled} onChange={(e) => update({ proxy: { ...draft.proxy, url: e.target.value } })} /><p className="hint">仅用于在线 JDK 商店和下载。</p></section>
      <section className="panel"><label className="flex items-center justify-between gap-4 text-sm"><span>外观主题</span><select className="field" value={draft.theme} onChange={(e) => update({ theme: e.target.value as SettingsValue["theme"] })}><option value="system">跟随系统</option><option value="light">浅色</option><option value="dark">深色</option></select></label></section>
      <div className="flex items-center gap-4"><Button disabled={busy || !dirty} type="submit"><Save />保存设置</Button>{saved && <span role="status" className="text-sm text-emerald-600">设置已保存</span>}</div>
    </form>
  </div>;
}
