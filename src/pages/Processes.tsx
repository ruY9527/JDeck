import { useCallback, useEffect, useMemo, useState } from "react";
import { Activity, ChevronDown, ChevronUp, Clipboard, Copy, FileDown, FolderOpen, LoaderCircle, RefreshCw, Search, Square, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { t as translateStatic, useI18n } from "@/i18n";
import { api } from "@/lib/ipc";
import type { JvmProcess } from "@/lib/types";
import { useDeck } from "@/stores/deck";

interface DumpView { pid: number; text: string | null; loading: boolean; saved: string | null }
interface ConfirmView { process: JvmProcess }

export function Processes() {
  const { t } = useI18n();
  const { setError } = useDeck();
  const [processes, setProcesses] = useState<JvmProcess[]>([]);
  const [loading, setLoading] = useState(false);
  const [query, setQuery] = useState("");
  const [jdkFilter, setJdkFilter] = useState<string>("all");
  const [portsOnly, setPortsOnly] = useState(false);
  const [minMemMb, setMinMemMb] = useState(0);
  const [dumpHeadersOnly, setDumpHeadersOnly] = useState(false);
  const [sortByMem, setSortByMem] = useState(false);
  const [autoRefresh, setAutoRefresh] = useState(false);
  const [refreshIntervalMs, setRefreshIntervalMs] = useState(5_000);
  const [expanded, setExpanded] = useState<Set<number>>(new Set());
  const [copied, setCopied] = useState<number | null>(null);
  const [dump, setDump] = useState<DumpView | null>(null);
  const [dumpQuery, setDumpQuery] = useState("");
  const [confirm, setConfirm] = useState<ConfirmView | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // The timer lives inside this page; unmounting (leaving the page) clears it.
  const refresh = useCallback(async () => {
    setLoading(true);
    try { setProcesses(await api.listJvmProcesses()); }
    catch (error) { setError(translateStatic("processes.loadError", { error: String(error) })); }
    finally { setLoading(false); }
  }, [setError]);

  useEffect(() => { void refresh(); }, [refresh]);
  useEffect(() => {
    if (!autoRefresh) return;
    const timer = window.setInterval(() => { void refresh(); }, refreshIntervalMs);
    return () => window.clearInterval(timer);
  }, [autoRefresh, refreshIntervalMs, refresh]);

  const jdkOptions = useMemo(() => {
    const names = new Set<string>();
    for (const process of processes) {
      if (process.jdkName) names.add(process.jdkName);
    }
    return Array.from(names).sort();
  }, [processes]);

  const filtered = useMemo(() => {
    const needle = query.trim().toLowerCase();
    const list = processes.filter((process) => {
      if (jdkFilter !== "all" && process.jdkName !== jdkFilter) return false;
      if (portsOnly && !process.ports.length && !process.serverPort) return false;
      if (minMemMb > 0 && process.memoryBytes < minMemMb * 1024 * 1024) return false;
      if (!needle) return true;
      return [String(process.pid), process.displayName, process.commandLine, process.jdkName ?? "", ...process.ports.map(String)]
        .some((value) => value.toLowerCase().includes(needle));
    });
    return sortByMem ? [...list].sort((a, b) => b.memoryBytes - a.memoryBytes) : list;
  }, [processes, query, jdkFilter, portsOnly, minMemMb, sortByMem]);

  const totalMemoryMb = useMemo(
    () => Math.round(filtered.reduce((sum, item) => sum + item.memoryBytes, 0) / (1024 * 1024)),
    [filtered]
  );

  async function copy(text: string, key: number) {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(key);
      window.setTimeout(() => setCopied(null), 1_200);
    } catch (error) { setError(String(error)); }
  }

  async function openDump(process: JvmProcess) {
    setDump({ pid: process.pid, text: null, loading: true, saved: null });
    try {
      const text = await api.captureThreadDump(process.pid);
      setDump({ pid: process.pid, text, loading: false, saved: null });
    } catch (error) {
      setDump(null);
      setError(String(error));
    }
  }

  async function saveDump() {
    if (!dump?.text) return;
    try {
      const path = await api.saveThreadDump(dump.pid, dump.text);
      setDump({ ...dump, saved: path });
    } catch (error) { setError(String(error)); }
  }

  async function terminate(target: JvmProcess, force: boolean) {
    setConfirm(null);
    setNotice(null);
    try {
      await api.terminateJvmProcess(target.pid, force);
      setNotice(t("processes.terminate.done", { pid: target.pid }));
      await refresh();
    } catch (error) { setError(String(error)); }
  }

  function toggleExpanded(pid: number) {
    setExpanded((previous) => {
      const next = new Set(previous);
      if (next.has(pid)) next.delete(pid); else next.add(pid);
      return next;
    });
  }

  return <div>
    <header className="page-header">
      <div>
        <p className="eyebrow">{t("processes.eyebrow")}</p>
        <h1>{t("processes.title")}</h1>
        <p>{t("processes.subtitle")}</p>
      </div>
      <div className="flex items-center gap-2">
        <label className="flex items-center gap-2 text-xs text-muted-foreground">
          <input type="checkbox" checked={autoRefresh} onChange={(event) => setAutoRefresh(event.target.checked)} />
          {t("processes.autoRefresh")}
        </label>
        {autoRefresh && <select className="field h-8 py-0 text-xs" aria-label={t("processes.autoRefresh")} value={refreshIntervalMs} onChange={(e) => setRefreshIntervalMs(Number(e.target.value))}>
          <option value={5000}>5s</option>
          <option value={10000}>10s</option>
          <option value={30000}>30s</option>
        </select>}
        <Button variant="outline" onClick={() => void api.openDataDir("dumps")}><FolderOpen />{t("settings.dirs.dumps")}</Button>
        <Button variant="outline" disabled={!filtered.length} onClick={() => void copy(JSON.stringify(filtered, null, 2), -999999)}>{copied === -999999 ? <Clipboard /> : <Copy />}{copied === -999999 ? t("processes.copied") : t("processes.copyJson")}</Button>
        <Button variant="outline" disabled={loading} onClick={() => void refresh()}><RefreshCw className={loading ? "animate-spin" : ""} />{t("processes.refresh")}</Button>
      </div>
    </header>

    {notice && <div role="status" className="mb-5 flex items-center justify-between gap-2 rounded-xl border border-emerald-500/30 bg-emerald-500/5 px-4 py-3 text-sm text-emerald-700 dark:text-emerald-400"><span>{notice}</span><button aria-label={t("app.error.dismiss")} onClick={() => setNotice(null)}><X className="size-4" /></button></div>}

    <section className="panel mb-5">
      <div className="relative">
        <Search className="pointer-events-none absolute left-3 top-2.5 size-4 text-muted-foreground" />
        <input className="field field-search w-full" aria-label={t("processes.search.aria")} placeholder={t("processes.search.placeholder")} value={query} onChange={(event) => setQuery(event.target.value)} />
      </div>
      <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap gap-2">
          {jdkOptions.length > 0 && <>
            <button type="button" className={`badge cursor-pointer ${jdkFilter === "all" ? "bg-primary/15 text-primary" : ""}`} onClick={() => setJdkFilter("all")}>{t("processes.filterAll")}</button>
            {jdkOptions.map((name) => <button key={name} type="button" className={`badge cursor-pointer ${jdkFilter === name ? "bg-primary/15 text-primary" : ""}`} onClick={() => setJdkFilter(name)}>{name}</button>)}
          </>}
        </div>
        <div className="flex flex-wrap gap-2">
          <button type="button" className={`badge cursor-pointer ${portsOnly ? "bg-primary/15 text-primary" : ""}`} onClick={() => setPortsOnly((prev) => !prev)}>{t("processes.filterPortsOnly")}</button>
          <select className="field h-7 py-0 text-xs" aria-label={t("processes.minMem")} value={minMemMb} onChange={(e) => setMinMemMb(Number(e.target.value))}>
            <option value={0}>{t("processes.filterAll")}</option>
            <option value={256}>≥256 MB</option>
            <option value={512}>≥512 MB</option>
            <option value={1024}>≥1 GB</option>
          </select>
          <button type="button" className={`badge cursor-pointer ${sortByMem ? "bg-primary/15 text-primary" : ""}`} onClick={() => setSortByMem((prev) => !prev)}>{sortByMem ? t("processes.sortMemory") : t("processes.sortDefault")}</button>
        </div>
      </div>
      <p className="hint">{t("processes.summary", { count: filtered.length, mem: totalMemoryMb })}</p>
    </section>

    {loading && !processes.length && <LoaderCircle className="mx-auto my-10 animate-spin text-primary" />}
    {!loading && !filtered.length && <section className="panel text-sm text-muted-foreground">{t("processes.empty")}</section>}

    <div className="space-y-3">
      {filtered.map((process) => {
        const isExpanded = expanded.has(process.pid);
        return <article key={process.pid} className="panel">
          <div className="flex flex-wrap items-start gap-3">
            <Activity className="mt-0.5 size-5 shrink-0 text-primary" />
            <div className="min-w-0 flex-1">
              <div className="flex flex-wrap items-center gap-2">
                <h2 className="break-all">{process.displayName}</h2>
                <button type="button" className="badge cursor-pointer" onClick={() => void copy(String(process.pid), process.pid * 10 + 1)}>PID {process.pid}</button>
                {process.xmx && <span className="badge">-Xmx {process.xmx}</span>}
                {process.xms && <span className="badge">-Xms {process.xms}</span>}
                {process.serverPort && <button type="button" className="badge cursor-pointer text-primary" onClick={() => void copy(`http://localhost:${process.serverPort}`, process.pid * 100 + 7)}>:{process.serverPort}</button>}
                {process.profile && <span className="badge">{process.profile}</span>}
                {process.ports.map((port) => <button key={port} type="button" className="badge cursor-pointer text-primary" onClick={() => void copy(String(port), process.pid * 100000 + port)}>{t("processes.port", { port })}</button>)}
              </div>
              <p className="hint break-all">{process.executablePath}</p>
              <div className="mt-2 flex flex-wrap gap-2 text-[11px] text-muted-foreground">
                <span className="badge">{t("processes.memory", { mb: Math.floor(process.memoryBytes / (1024 * 1024)) })}</span>
                {process.jdkName && <span className="badge">{t("processes.jdk", { name: process.jdkName })}</span>}
                {process.xmx && <span className="badge">{t("processes.xmx", { value: process.xmx })}</span>}
                {process.profile && <span className="badge">{t("processes.profile", { value: process.profile })}</span>}
              </div>
              {isExpanded && <pre className="mt-3 max-h-64 overflow-auto whitespace-pre-wrap break-all rounded-lg bg-muted p-3 text-[11px] leading-5">{process.commandLine}</pre>}
            </div>
            <div className="flex shrink-0 flex-wrap justify-end gap-2">
              <Button size="sm" variant="ghost" aria-label={isExpanded ? t("processes.collapse") : t("processes.expand")} onClick={() => toggleExpanded(process.pid)}>
                {isExpanded ? <ChevronUp /> : <ChevronDown />}
              </Button>
              <Button size="sm" variant="outline" onClick={() => void copy(process.commandLine, process.pid)}>
                {copied === process.pid ? <Clipboard /> : <Copy />}{copied === process.pid ? t("processes.copied") : t("processes.copyCommand")}
              </Button>
              <Button size="sm" variant="outline" onClick={() => void copy(`jcmd ${process.pid} VM.flags`, -process.pid - 10000)}>
                {copied === -process.pid - 10000 ? <Clipboard /> : <Copy />}{t("processes.copyJcmd")}
              </Button>
              <Button size="sm" variant="outline" onClick={() => void openDump(process)}><FileDown />{t("processes.dump")}</Button>
              <Button size="sm" variant="outline" className="text-destructive" onClick={() => setConfirm({ process })}><Square />{t("processes.terminate")}</Button>
            </div>
          </div>
        </article>;
      })}
    </div>

    {dump && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6">
      <section role="dialog" aria-modal="true" className="panel flex max-h-[85vh] w-full max-w-3xl flex-col space-y-3 shadow-xl">
        <div className="flex items-center justify-between gap-3">
          <h2>{t("processes.dump.title", { pid: dump.pid })}</h2>
          <Button variant="ghost" size="icon" aria-label={t("common.cancel")} onClick={() => setDump(null)}><X /></Button>
        </div>
        {dump.loading ? <LoaderCircle className="mx-auto my-10 animate-spin text-primary" /> : (() => {
          const lines = (dump.text ?? "").split(/\r?\n/);
          const needle = dumpQuery.trim().toLowerCase();
          const shown = lines.filter((line) => {
            if (dumpHeadersOnly && !(line.startsWith("\"") || line.includes("java.lang.Thread.State"))) return false;
            return !needle || line.toLowerCase().includes(needle);
          });
          return <div className="flex min-h-0 flex-1 flex-col gap-2">
            <div className="flex flex-wrap items-center gap-2">
              <div className="relative min-w-44 flex-1">
                <Search className="pointer-events-none absolute left-3 top-2.5 size-4 text-muted-foreground" />
                <input className="field field-search w-full text-xs" aria-label={t("processes.dump.search")} placeholder={t("processes.dump.search")} value={dumpQuery} onChange={(e) => setDumpQuery(e.target.value)} />
              </div>
              {["DEADLOCK", "BLOCKED", "WAITING"].map((kw) => <button key={kw} type="button" className={`badge cursor-pointer ${dumpQuery.toUpperCase() === kw ? "bg-primary/15 text-primary" : ""}`} onClick={() => setDumpQuery(dumpQuery.toUpperCase() === kw ? "" : kw)}>{kw}</button>)}
              <button type="button" className={`badge cursor-pointer ${dumpHeadersOnly ? "bg-primary/15 text-primary" : ""}`} onClick={() => setDumpHeadersOnly((prev) => !prev)}>{t("processes.dump.headersOnly")}</button>
              <button type="button" className="badge cursor-pointer" onClick={() => void copy(shown.join("\n"), -dump.pid - 555)}>{t("processes.dump.copyMatches")}</button>
              {(needle || dumpHeadersOnly) && <span className="text-xs text-muted-foreground">{t("processes.dump.matches", { count: shown.length })}</span>}
            </div>
            <pre className="min-h-40 max-h-[50vh] overflow-auto whitespace-pre-wrap break-all rounded-lg bg-muted p-3 text-[11px] leading-5">{dump.text ? (shown.length ? shown.join("\n") : t("processes.dump.noMatch")) : t("processes.dump.empty")}</pre>
          </div>;
        })()}
        {dump.saved && <p className="hint break-all">{t("processes.dump.saved", { path: dump.saved })}</p>}
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => void api.openDataDir("dumps")}><FolderOpen />{t("settings.dirs.dumps")}</Button>
          <Button variant="outline" disabled={!dump.text} onClick={() => void copy(dump.text ?? "", -dump.pid)}><Copy />{t("processes.dump.copy")}</Button>
          <Button disabled={!dump.text} onClick={() => void saveDump()}><FileDown />{t("processes.dump.save")}</Button>
        </div>
      </section>
    </div>}

    {confirm && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6">
      <section role="alertdialog" aria-modal="true" className="panel max-w-md space-y-4 shadow-xl">
        <h2>{t("processes.terminate.title")}</h2>
        <p className="text-sm leading-6 text-muted-foreground">{t("processes.terminate.body", { pid: confirm.process.pid, name: confirm.process.displayName })}</p>
        <div className="flex justify-end gap-2">
          <Button variant="outline" autoFocus onClick={() => setConfirm(null)}>{t("common.cancel")}</Button>
          <Button variant="outline" onClick={() => void terminate(confirm.process, false)}>{t("processes.terminate.gentle")}</Button>
          <Button onClick={() => void terminate(confirm.process, true)}>{t("processes.terminate.force")}</Button>
        </div>
      </section>
    </div>}
  </div>;
}
