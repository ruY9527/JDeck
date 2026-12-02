import { useCallback, useEffect, useState } from "react";
import { AlertTriangle, CheckCircle2, CircleX, LoaderCircle, RefreshCw, RotateCcw, Wrench } from "lucide-react";
import { Button } from "@/components/ui/button";
import { api } from "@/lib/ipc";
import type { DoctorReport } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export function Doctor() {
  const { acceptConfig, setError, config } = useDeck();
  const [report,setReport] = useState<DoctorReport | null>(null); const [busy,setBusy] = useState(false); const [backup,setBackup] = useState(""); const [confirm,setConfirm] = useState(false);
  const refresh = useCallback(async () => { setBusy(true); try { setReport(await api.doctor()); } catch (error) { setError(String(error)); } finally { setBusy(false); } },[setError]);
  useEffect(() => { void refresh(); },[refresh,config?.revision]);
  async function fix(id: string) { setBusy(true); try { acceptConfig(await api.doctorFix(id)); setReport(await api.doctor()); } catch (error) { setError(String(error)); } finally { setBusy(false); } }
  async function restore() { setConfirm(false); setBusy(true); try { acceptConfig(await api.restoreEnvironment(backup)); setReport(await api.doctor()); } catch (error) { setError(String(error)); } finally { setBusy(false); } }
  return <div><header className="page-header"><div><p className="eyebrow">A HEALTHIER ENVIRONMENT</p><h1>环境体检</h1><p>检查 Java 路径、启动器与终端配置。</p></div><Button variant="outline" disabled={busy} onClick={() => void refresh()}><RefreshCw className={busy ? "animate-spin" : ""} />重新检测</Button></header>
    <section className="panel mb-5 flex items-center gap-5"><div className={`flex size-20 shrink-0 items-center justify-center rounded-full border-4 text-2xl font-bold ${!report ? "border-border text-muted-foreground" : report.score >= 90 ? "border-emerald-500/30 text-emerald-600" : "border-amber-500/30 text-amber-600"}`}>{report ? report.score : "—"}</div><div><h2>{report ? report.checks.every((check) => check.status === "passed") ? "环境状态良好" : "有项目需要处理" : "正在检查环境"}</h2><p className="hint mt-1">自动修复只修改用户配置，操作前保存备份。系统级路径冲突请按检测提示手动调整。</p></div></section>
    <div className="space-y-3">{report?.checks.map((check) => { const Icon = check.status === "passed" ? CheckCircle2 : check.status === "warning" ? AlertTriangle : CircleX; return <article key={check.id} className="panel"><div className="flex items-start gap-3"><Icon className={`mt-0.5 size-5 shrink-0 ${check.status === "passed" ? "text-emerald-600" : check.status === "warning" ? "text-amber-600" : "text-destructive"}`} /><div className="min-w-0 flex-1"><h2>{check.title}</h2><p className="mt-2 break-words text-xs leading-6 text-muted-foreground">{check.detail}</p></div>{check.can_fix && <Button size="sm" variant="outline" disabled={busy} onClick={() => void fix(check.id)}><Wrench />修复</Button>}</div></article>; })}</div>
    {!report && busy && <LoaderCircle className="mx-auto my-8 animate-spin text-primary" />}
    {!!report?.backups.length && <section className="panel mt-5 space-y-3"><h2>环境变更备份</h2><p className="hint">恢复所选操作之前的 PATH 与 JAVA_HOME。若环境已被其他程序或手动修改，将拒绝覆盖，保留新内容。</p><select className="field w-full text-xs" aria-label="选择环境备份" value={backup} onChange={(e) => setBackup(e.target.value)}><option value="">选择一个备份…</option>{report.backups.map((path) => <option key={path} value={path}>{path.split(/[\\/]/).at(-1)}</option>)}</select><Button variant="outline" disabled={!backup || busy} onClick={() => setConfirm(true)}><RotateCcw />恢复备份</Button></section>}
    {confirm && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6"><section role="alertdialog" aria-modal="true" aria-labelledby="restore-title" className="panel max-w-md space-y-4 shadow-xl"><h2 id="restore-title">恢复用户环境？</h2><p className="text-sm leading-6 text-muted-foreground">将恢复所选备份记录的用户 PATH 与 JAVA_HOME，并关闭 JAVA_HOME 自动同步。已安装的 JDK 会保留。新开的终端会使用恢复后的环境。</p><div className="flex justify-end gap-2"><Button variant="outline" autoFocus onClick={() => setConfirm(false)}>取消</Button><Button onClick={() => void restore()}>确认恢复</Button></div></section></div>}
  </div>;
}
