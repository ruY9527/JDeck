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
  const [busy, setBusy] = useState(false);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    let closed = false;
    const refresh = () => {
      void api.terminalStatus()
        .then((value) => { if (!closed) setStatus(value); })
        .catch((error: unknown) => { if (!closed) setError(String(error)); });
    };
    refresh();
    return () => { closed = true; };
  }, [config?.revision, setError]);

  if (!status || status.platform !== "windows") return null;
  const cmd = status.cmd;
  const conflicts = cmd?.machine_path_conflicts ?? [];
  const installed = !!cmd?.cmd_autorun_installed;
  const other = cmd?.cmd_autorun_other_profile ?? null;

  async function run(action: () => Promise<TerminalStatus>) {
    setBusy(true);
    try { setStatus(await action()); }
    catch (error) { setError(String(error)); }
    finally { setBusy(false); }
  }

  return <section className="panel mb-6 space-y-3" aria-label="终端接入">
    <h2 className="flex items-center gap-2"><TerminalSquare className="size-4 text-primary" />让普通 CMD 使用所选 JDK</h2>

    {conflicts.length > 0 && !installed && <>
      <div className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-sm leading-6 text-amber-700 dark:text-amber-300">
        <p className="flex items-center gap-2 font-medium"><TriangleAlert className="size-4" />检测到系统级 PATH（Machine PATH）抢先命中旧 Java</p>
        <p className="mt-1">以下目录位于所有用户 PATH 之前，会让新开的普通 CMD 始终命中旧 JDK：</p>
        <ul className="mt-1 list-inside list-disc break-all">{conflicts.map((path) => <li key={path}>{path}</li>)}</ul>
      </div>
      <Button disabled={busy || !config?.global_jdk_id} onClick={() => void run(() => api.installCmdAutorun(false))}>
        <Link2 />{busy ? "正在接入…" : "一键接入所有普通 CMD（免管理员）"}
      </Button>
    </>}

    {installed && <>
      <p className="flex items-center gap-2 text-sm text-emerald-700 dark:text-emerald-400"><CheckCircle2 className="size-4" />已接入所有新开的普通 CMD：执行 <code>where java</code> 与 <code>java -version</code> 会实时跟随 JDeck 切换，无需重开窗口。</p>
      <Button variant="outline" disabled={busy} onClick={() => void run(() => api.removeCmdAutorun())}><Link2 />{busy ? "正在卸载…" : "卸载普通 CMD 接入"}</Button>
    </>}

    {other && !installed && <>
      <p className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-sm text-amber-700 dark:text-amber-300"><TriangleAlert className="size-4 inline" /> CMD 接入指向了其他/旧的 JDeck 目录：<span className="break-all">{other}</span>。当前目录的命令不会生效。</p>
      <Button variant="outline" disabled={busy || !config?.global_jdk_id} onClick={() => void run(() => api.installCmdAutorun(true))}><Link2 />{busy ? "正在更新…" : "更新为当前 JDeck 目录"}</Button>
    </>}

    {!conflicts.length && !installed && !other && <>
      <p className="hint">系统级 PATH 未发现 Java 抢占项。若普通终端仍命中旧版本，可手动接入以便实时切换。</p>
      <Button variant="outline" disabled={busy || !config?.global_jdk_id} onClick={() => void run(() => api.installCmdAutorun(false))}><Link2 />手动接入普通 CMD（免管理员）</Button>
    </>}

    <p className="hint break-all">应用启动时继承的 Java：{status.inherited_java ?? "未找到"}。{status.inherited_path_ready ? "此 PATH 已包含 JDeck 启动器。" : "此 PATH 尚未优先使用 JDeck。"}</p>
    <div className="flex flex-wrap gap-2">
      <Button variant="outline" disabled={!config?.global_jdk_id || opening} onClick={async () => { setOpening(true); try { await api.openJavaTerminal(); } catch (error) { setError(String(error)); } finally { setOpening(false); } }}><TerminalSquare />{opening ? "正在打开…" : "打开 Java CMD"}</Button>
      {status.cmd_connect_command && <Button variant="outline" onClick={async () => { try { await navigator.clipboard.writeText(status.cmd_connect_command!); setCopied(true); } catch (error) { setError(String(error)); } }}><Copy />{copied ? "已复制接入命令" : "复制已有 CMD 接入命令"}</Button>}
    </div>
    {copied && <p role="status" className="hint">将命令粘贴到已有 CMD 执行一次，再运行 where java 检查首项是否为 JDeck shims。之后切换 JDK 无需重开该窗口。</p>}
  </section>;
}
