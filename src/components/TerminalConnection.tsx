import { useEffect, useState } from "react";
import { CheckCircle2, Copy, Link2, TerminalSquare, TriangleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { api } from "@/lib/ipc";
import type { TerminalStatus } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export function TerminalConnection() {
  const { config, setError } = useDeck();
  const [status, setStatus] = useState<TerminalStatus | null>(null);
  const [opening, setOpening] = useState(false);
  const [busy, setBusy] = useState<"cmd" | "powershell" | null>(null);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    let closed = false;
    void api.terminalStatus()
      .then((value) => { if (!closed) setStatus(value); })
      .catch((error: unknown) => { if (!closed) setError(String(error)); });
    return () => { closed = true; };
  }, [config?.revision, setError]);

  if (!status || status.platform !== "windows") return null;
  const cmd = status.cmd;
  const powershell = status.powershell;
  const conflicts = cmd?.machine_path_conflicts ?? [];
  const installed = !!cmd?.cmd_autorun_installed;
  const other = cmd?.cmd_autorun_other_profile ?? null;
  const psOther = powershell.profiles.some((profile) => profile.other_profile);
  const psAny = powershell.profiles.some((profile) => profile.installed);

  async function run(kind: "cmd" | "powershell", action: () => Promise<TerminalStatus>) {
    setBusy(kind);
    try { setStatus(await action()); }
    catch (error) { setError(String(error)); }
    finally { setBusy(null); }
  }

  return <section className="panel mb-6 space-y-4" aria-label="终端接入">
    <div>
      <h2 className="flex items-center gap-2"><TerminalSquare className="size-4 text-primary" />让普通终端使用所选 JDK</h2>
      <p className="hint mt-1">CMD 与 PowerShell 分别接入，切换 JDK 后新命令会立即使用当前选择。</p>
    </div>

    <div className="grid gap-4 xl:grid-cols-2">
      <section className="rounded-lg border border-border p-4 space-y-3" aria-label="CMD 接入">
        <h3 className="font-semibold">CMD</h3>
        {conflicts.length > 0 && !installed && <>
          <div className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-sm leading-6 text-amber-700 dark:text-amber-300">
            <p className="flex items-center gap-2 font-medium"><TriangleAlert className="size-4" />系统级 PATH 抢先命中旧 Java</p>
            <ul className="mt-1 list-inside list-disc break-all">{conflicts.map((path) => <li key={path}>{path}</li>)}</ul>
          </div>
          <Button disabled={busy !== null || !config?.global_jdk_id} onClick={() => void run("cmd", () => api.installCmdAutorun(false))}>
            <Link2 />{busy === "cmd" ? "正在接入…" : "一键接入普通 CMD（免管理员）"}
          </Button>
        </>}
        {installed && <>
          <p className="flex items-start gap-2 text-sm text-emerald-700 dark:text-emerald-400"><CheckCircle2 className="mt-0.5 size-4 shrink-0" />已接入新开的普通 CMD，<code>where java</code> 首项为 JDeck shims。</p>
          <Button variant="outline" disabled={busy !== null} onClick={() => void run("cmd", () => api.removeCmdAutorun())}><Link2 />{busy === "cmd" ? "正在卸载…" : "卸载 CMD 接入"}</Button>
        </>}
        {other && !installed && <>
          <p className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-sm text-amber-700 dark:text-amber-300">CMD 接入指向旧目录：<span className="break-all">{other}</span></p>
          <Button variant="outline" disabled={busy !== null || !config?.global_jdk_id} onClick={() => void run("cmd", () => api.installCmdAutorun(true))}><Link2 />更新为当前 JDeck 目录</Button>
        </>}
        {!conflicts.length && !installed && !other && <>
          <p className="hint">未发现系统级 Java 抢占项，也可手动接入以便实时切换。</p>
          <Button variant="outline" disabled={busy !== null || !config?.global_jdk_id} onClick={() => void run("cmd", () => api.installCmdAutorun(false))}><Link2 />手动接入普通 CMD</Button>
        </>}
      </section>

      <section className="rounded-lg border border-border p-4 space-y-3" aria-label="PowerShell 接入">
        <h3 className="font-semibold">PowerShell 5.1 / 7+</h3>
        {powershell.error && <p role="alert" className="rounded-md border border-destructive/40 p-3 text-sm text-destructive">{powershell.error}</p>}
        <ul className="space-y-2 text-sm">
          {powershell.profiles.map((profile) => <li key={profile.path} className="rounded-md bg-muted/40 p-3">
            <div className="flex items-center justify-between gap-3">
              <span>{profile.edition}</span>
              <span className={`badge ${profile.installed ? "bg-emerald-500/15 text-emerald-600" : "text-muted-foreground"}`}>{profile.installed ? "已接入" : "未接入"}</span>
            </div>
            <p className="mt-1 break-all text-xs text-muted-foreground">{profile.path}</p>
            {profile.other_profile && <p className="mt-1 text-xs text-amber-600">当前指向：{profile.other_profile}</p>}
          </li>)}
        </ul>
        <p className="hint">只修改用户 Profile 中的 JDeck 托管块；写入前备份，卸载时保留块外后续编辑。</p>
        <div className="flex flex-wrap gap-2">
          {!powershell.installed && <Button disabled={busy !== null || !config?.global_jdk_id || !!powershell.error} onClick={() => void run("powershell", () => api.installPowerShellProfile(psOther))}>
            <Link2 />{busy === "powershell" ? "正在写入…" : psOther ? "更新到当前 JDeck" : "接入 PowerShell"}
          </Button>}
          {psAny && <Button variant="outline" disabled={busy !== null} onClick={() => void run("powershell", () => api.removePowerShellProfile())}><Link2 />{busy === "powershell" ? "正在卸载…" : "卸载 PowerShell 接入"}</Button>}
        </div>
      </section>
    </div>

    <p className="hint break-all">应用启动时继承的 Java：{status.inherited_java ?? "未找到"}。{status.inherited_path_ready ? "此 PATH 已包含 JDeck 启动器。" : "此 PATH 尚未优先使用 JDeck。"}</p>
    <div className="flex flex-wrap gap-2">
      <Button variant="outline" disabled={!config?.global_jdk_id || opening} onClick={async () => { setOpening(true); try { await api.openJavaTerminal(); } catch (error) { setError(String(error)); } finally { setOpening(false); } }}><TerminalSquare />{opening ? "正在打开…" : "打开 Java CMD"}</Button>
      {status.cmd_connect_command && <Button variant="outline" onClick={async () => { try { await navigator.clipboard.writeText(status.cmd_connect_command!); setCopied(true); } catch (error) { setError(String(error)); } }}><Copy />{copied ? "已复制接入命令" : "复制已有 CMD 接入命令"}</Button>}
    </div>
    {copied && <p role="status" className="hint">将命令粘贴到已有 CMD 执行一次，再运行 where java 检查首项是否为 JDeck shims。</p>}
  </section>;
}
