import { useCallback, useEffect, useState } from "react";
import { AlertTriangle, Check, CheckCircle2, CircleX, Copy, LoaderCircle, RefreshCw, RotateCcw, Wrench } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import type { DoctorReport } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export function Doctor() {
  const { acceptConfig, setError, config, setPage } = useDeck();
  const { t } = useI18n();
  const [report,setReport] = useState<DoctorReport | null>(null); const [busy,setBusy] = useState(false); const [backup,setBackup] = useState(""); const [confirm,setConfirm] = useState(false); const [copied,setCopied] = useState<"md" | "json" | null>(null); const [statusFilter,setStatusFilter] = useState<"all" | "issues" | "passed" | "fixable">("all"); const [fixSummary,setFixSummary] = useState<string | null>(null);
  const copyReport = async (format: "md" | "json") => {
    if (!report) return;
    const text = format === "json"
      ? JSON.stringify(report, null, 2)
      : [`# JDeck Doctor Report (score: ${report.score})`, "", ...report.checks.map((c) => `- [${c.status}] **${c.id}** (${c.title}): ${c.detail}`)].join("\n");
    try { await navigator.clipboard.writeText(text); setCopied(format); window.setTimeout(() => setCopied(null), 1600); }
    catch (error) { setError(String(error)); }
  };
  const refresh = useCallback(async () => { setBusy(true); try { setReport(await api.doctor()); } catch (error) { setError(String(error)); } finally { setBusy(false); } },[setError]);
  useEffect(() => { void refresh(); },[refresh,config?.revision]);
  async function fix(id: string) { setBusy(true); setFixSummary(null); try { acceptConfig(await api.doctorFix(id)); setReport(await api.doctor()); } catch (error) { setError(String(error)); } finally { setBusy(false); } }
  async function fixAll() {
    if (!report) return;
    const fixable = report.checks.filter((check) => check.can_fix && check.status !== "passed");
    if (!fixable.length) return;
    const before = report.score;
    setBusy(true); setFixSummary(null);
    let fixed = 0;
    try {
      for (const item of fixable) {
        try { acceptConfig(await api.doctorFix(item.id)); fixed += 1; }
        catch (error) { setError(String(error)); }
      }
      const next = await api.doctor();
      setReport(next);
      setFixSummary(t("doctor.fixAll.done", { count: fixed, before, after: next.score }));
    } catch (error) { setError(String(error)); }
    finally { setBusy(false); }
  }
  async function restore() { setConfirm(false); setBusy(true); try { acceptConfig(await api.restoreEnvironment(backup)); setReport(await api.doctor()); } catch (error) { setError(String(error)); } finally { setBusy(false); } }
  return <div>
    <header className="page-header">
      <div><p className="eyebrow">{t("doctor.eyebrow")}</p><h1>{t("doctor.title")}</h1><p>{t("doctor.subtitle")}</p></div>
      <div className="flex flex-wrap gap-2">
        <Button variant="outline" disabled={!report} onClick={() => void copyReport("md")}>{copied === "md" ? <Check /> : <Copy />}{t("doctor.copyMarkdown")}</Button>
        <Button variant="outline" disabled={!report} onClick={() => void copyReport("json")}>{copied === "json" ? <Check /> : <Copy />}{t("doctor.copyJson")}</Button>
        <Button variant="outline" disabled={!report} onClick={() => void navigator.clipboard.writeText("jdeck-cli doctor --summary\njdeck-cli doctor --fix --yes\njdeck-cli status --disk")}><Copy />{t("doctor.copyCliFixes")}</Button>
        {!!report?.checks.some((c) => c.can_fix && c.status !== "passed") && <Button variant="outline" disabled={busy} onClick={() => void fixAll()}><Wrench />{t("doctor.fixAll")}</Button>}
        <Button variant="outline" disabled={busy} onClick={() => void refresh()}><RefreshCw className={busy ? "animate-spin" : ""} />{t("doctor.refresh")}</Button>
      </div>
    </header>
    {fixSummary && <p role="status" className="mb-4 rounded-xl border border-emerald-500/30 bg-emerald-500/5 px-4 py-2 text-xs text-emerald-700 dark:text-emerald-400">{fixSummary}</p>}
    <section className="panel mb-5 flex items-center gap-5">
      <div className={`flex size-20 shrink-0 items-center justify-center rounded-full border-4 text-2xl font-bold ${!report ? "border-border text-muted-foreground" : report.score >= 90 ? "border-emerald-500/30 text-emerald-600" : "border-amber-500/30 text-amber-600"}`}>{report ? report.score : "—"}</div>
      <div className="min-w-0 flex-1">
        <h2>{report ? report.checks.every((check) => check.status === "passed") ? t("doctor.state.healthy") : t("doctor.state.attention") : t("doctor.state.checking")}</h2>
        <p className="hint mt-1">{t("doctor.hint")}</p>
        {report && (() => {
          const passed = report.checks.filter((c) => c.status === "passed").length;
          const warning = report.checks.filter((c) => c.status === "warning").length;
          const error = report.checks.filter((c) => c.status === "error").length;
          const total = Math.max(report.checks.length, 1);
          return <div className="mt-3 space-y-2">
            <div className="flex flex-wrap gap-2 text-xs">
              <button type="button" className={`badge cursor-pointer ${statusFilter === "all" ? "bg-primary/15 text-primary" : ""}`} onClick={() => setStatusFilter("all")}>{t("processes.filterAll")}</button>
              <button type="button" className={`badge cursor-pointer text-emerald-600 ${statusFilter === "passed" ? "bg-emerald-500/15" : ""}`} onClick={() => setStatusFilter("passed")}>{t("doctor.summary.passed", { count: passed })}</button>
              <button type="button" className={`badge cursor-pointer text-amber-600 ${statusFilter === "issues" ? "bg-amber-500/15" : ""}`} onClick={() => setStatusFilter("issues")}>{t("doctor.summary.warning", { count: warning })}</button>
              <button type="button" className={`badge cursor-pointer text-destructive ${statusFilter === "issues" ? "bg-destructive/15" : ""}`} onClick={() => setStatusFilter("issues")}>{t("doctor.summary.error", { count: error })}</button>
              <button type="button" className={`badge cursor-pointer ${statusFilter === "fixable" ? "bg-primary/15 text-primary" : ""}`} onClick={() => setStatusFilter("fixable")}>{t("doctor.filter.fixable")}</button>
            </div>
            <div className="flex h-2 w-full overflow-hidden rounded-full bg-muted">
              <div className="bg-emerald-500" style={{ width: `${(passed / total) * 100}%` }} />
              <div className="bg-amber-500" style={{ width: `${(warning / total) * 100}%` }} />
              <div className="bg-destructive" style={{ width: `${(error / total) * 100}%` }} />
            </div>
          </div>;
        })()}
      </div>
    </section>
    <div className="space-y-3">{report?.checks.filter((check) => statusFilter === "all" ? true : statusFilter === "passed" ? check.status === "passed" : statusFilter === "fixable" ? (check.can_fix && check.status !== "passed") : check.status !== "passed").map((check) => {
      const Icon = check.status === "passed" ? CheckCircle2 : check.status === "warning" ? AlertTriangle : CircleX;
      return <article key={check.id} className="panel">
        <div className="flex items-start gap-3">
          <Icon className={`mt-0.5 size-5 shrink-0 ${check.status === "passed" ? "text-emerald-600" : check.status === "warning" ? "text-amber-600" : "text-destructive"}`} />
          <div className="min-w-0 flex-1"><h2>{check.title_key ? t(check.title_key as MessageKey, check.params) : check.title}</h2><p className="mt-2 break-words text-xs leading-6 text-muted-foreground">{check.detail_key ? t(check.detail_key as MessageKey, check.params) : check.detail}</p></div>
          {check.can_fix && <Button size="sm" variant="outline" disabled={busy} onClick={() => void fix(check.id)}><Wrench />{t("doctor.fix")}</Button>}
          {!check.can_fix && check.status !== "passed" && (() => {
            const target = check.id.includes("project") ? "projects" : (check.id.includes("maven") || check.id.includes("gradle")) ? "buildtools" : "settings";
            return <Button size="sm" variant="ghost" onClick={() => setPage(target)}>{t("doctor.openPage")}</Button>;
          })()}
        </div>
      </article>;
    })}</div>
    {!report && busy && <LoaderCircle className="mx-auto my-8 animate-spin text-primary" />}
    {!!report?.backups.length && <section className="panel mt-5 space-y-3">
      <h2>{t("doctor.backup.title")}</h2>
      <p className="hint">{t("doctor.backup.hint")}</p>
      <select className="field w-full text-xs" aria-label={t("doctor.backup.aria")} value={backup} onChange={(e) => setBackup(e.target.value)}>
        <option value="">{t("doctor.backup.placeholder")}</option>
        {report.backups.map((path) => <option key={path} value={path}>{path.split(/[\\/]/).at(-1)}</option>)}
      </select>
      <Button variant="outline" disabled={!backup || busy} onClick={() => setConfirm(true)}><RotateCcw />{t("doctor.backup.restore")}</Button>
    </section>}
    {confirm && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6">
      <section role="alertdialog" aria-modal="true" aria-labelledby="restore-title" className="panel max-w-md space-y-4 shadow-xl">
        <h2 id="restore-title">{t("doctor.confirm.title")}</h2>
        <p className="text-sm leading-6 text-muted-foreground">{t("doctor.confirm.body")}</p>
        <div className="flex justify-end gap-2">
          <Button variant="outline" autoFocus onClick={() => setConfirm(false)}>{t("common.cancel")}</Button>
          <Button onClick={() => void restore()}>{t("doctor.confirm.submit")}</Button>
        </div>
      </section>
    </div>}
  </div>;
}
