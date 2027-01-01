import { useEffect, useMemo, useState } from "react";
import { AlertTriangle, Check, ChevronDown, ChevronUp, Coffee, Copy, FolderInput, FolderOpen, HardDrive, LoaderCircle, Pencil, Play, RefreshCw, Search, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { TerminalConnection } from "@/components/TerminalConnection";
import { useI18n } from "@/i18n";
import { api } from "@/lib/ipc";
import type { Jdk } from "@/lib/types";
import { useDeck } from "@/stores/deck";

type ExportKind = "vscode" | "gradle" | "sh" | "pwsh" | "cmd" | "toolchains" | "idea";

export function Installed() {
  const { config, busy, warnings, refresh, importJdk, chooseDirectory, activate, removeJdk, openDirectory, verifyJava, acceptConfig, setError } = useDeck();
  const { t } = useI18n();
  const [path, setPath] = useState("");
  const [copied, setCopied] = useState(false);
  const [exportOpen, setExportOpen] = useState(false);
  const [exportKind, setExportKind] = useState<ExportKind>("vscode");
  const [copiedExport, setCopiedExport] = useState(false);
  const [verification, setVerification] = useState("");
  const [deleting, setDeleting] = useState<Jdk | null>(null);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draftAlias, setDraftAlias] = useState("");
  const [draftNote, setDraftNote] = useState("");
  const [metaBusy, setMetaBusy] = useState(false);
  const [jdkQuery, setJdkQuery] = useState("");
  const [vendorFilter, setVendorFilter] = useState("all");
  const [sourceFilter, setSourceFilter] = useState<"all" | "managed" | "imported">("all");
  const [ltsOnly, setLtsOnly] = useState(false);
  const [copiedUseId, setCopiedUseId] = useState<string | null>(null);
  const [sortBy, setSortBy] = useState<"default" | "version" | "size" | "alias">("default");
  const jdks = config?.jdks ?? [];
  const active = jdks.find((jdk) => jdk.id === config?.global_jdk_id);
  const vendors = useMemo(() => Array.from(new Set(jdks.map((jdk) => jdk.vendor))).sort(), [jdks]);
  const totalSizeMb = useMemo(() => (jdks.reduce((sum, jdk) => sum + jdk.size_bytes, 0) / (1024 * 1024)).toFixed(0), [jdks]);
  const ltsCount = useMemo(() => jdks.filter((jdk) => [8, 11, 17, 21, 25].includes(jdk.major_version)).length, [jdks]);
  const filteredJdks = useMemo(() => {
    const needle = jdkQuery.trim().toLowerCase();
    const list = jdks.filter((jdk) => {
      if (vendorFilter !== "all" && jdk.vendor !== vendorFilter) return false;
      if (sourceFilter !== "all" && jdk.source !== sourceFilter) return false;
      if (ltsOnly && ![8, 11, 17, 21, 25].includes(jdk.major_version)) return false;
      if (!needle) return true;
      return [jdk.name, jdk.version, jdk.vendor, jdk.arch, jdk.id, jdk.alias ?? "", jdk.note ?? ""]
        .some((value) => value.toLowerCase().includes(needle));
    });
    if (sortBy === "version") return [...list].sort((a, b) => b.version.localeCompare(a.version, undefined, { numeric: true }));
    if (sortBy === "size") return [...list].sort((a, b) => b.size_bytes - a.size_bytes);
    if (sortBy === "alias") return [...list].sort((a, b) => (a.alias ?? "zzz").localeCompare(b.alias ?? "zzz"));
    return list;
  }, [jdks, jdkQuery, vendorFilter, sourceFilter, ltsOnly, sortBy]);
  const copyUseCmd = async (jdk: Jdk) => {
    try {
      await navigator.clipboard.writeText(`jdeck-cli use ${jdk.alias ?? jdk.id}`);
      setCopiedUseId(jdk.id);
      window.setTimeout(() => setCopiedUseId(null), 1500);
    } catch (error) { setError(String(error)); }
  };
  useEffect(() => { setVerification(""); setCopied(false); setCopiedExport(false); }, [active?.id]);

  const beginEditMeta = (jdk: Jdk) => {
    setEditingId(jdk.id);
    setDraftAlias(jdk.alias ?? "");
    setDraftNote(jdk.note ?? "");
  };
  const saveMeta = async (id: string) => {
    setMetaBusy(true);
    try {
      acceptConfig(await api.updateJdkMeta(id, draftAlias.trim() || null, draftNote.trim() || null));
      setEditingId(null);
    } catch (error) { setError(String(error)); }
    finally { setMetaBusy(false); }
  };

  const exportSnippet = useMemo(() => {
    if (!active) return "";
    switch (exportKind) {
      case "vscode": {
        const runtimes = jdks.map((jdk) => ({
          name: jdk.major_version === 8 ? "JavaSE-1.8" : `JavaSE-${jdk.major_version}`,
          path: jdk.path,
          default: jdk.id === active.id,
        }));
        return JSON.stringify({ "java.configuration.runtimes": runtimes }, null, 2);
      }
      case "gradle":
        return `org.gradle.java.home=${active.path.replace(/\\/g, "/")}`;
      case "sh":
        return `export JAVA_HOME="${active.path}"`;
      case "pwsh":
        return `$env:JAVA_HOME = '${active.path}'`;
      case "cmd":
        return `set "JAVA_HOME=${active.path}"`;
      case "toolchains": {
        const entries = jdks.map((jdk) => `  <toolchain>\n    <type>jdk</type>\n    <provides>\n      <version>${jdk.major_version === 8 ? "1.8" : jdk.major_version}</version>\n      <vendor>${jdk.vendor}</vendor>\n    </provides>\n    <configuration>\n      <jdkHome>${jdk.path}</jdkHome>\n    </configuration>\n  </toolchain>`).join("\n");
        return `<toolchains>\n${entries}\n</toolchains>`;
      }
      case "idea": {
        const level = active.major_version === 8 ? "JDK_1_8" : `JDK_${active.major_version}`;
        return `<component name="ProjectRootManager" version="2" languageLevel="${level}" project-jdk-name="${active.major_version}" project-jdk-type="JavaSDK" />`;
      }
    }
  }, [active, exportKind, jdks]);

  const copy = async () => { if (!active) return; try { await navigator.clipboard.writeText(active.path); setCopied(true); window.setTimeout(() => setCopied(false), 1800); } catch (error) { setError(String(error)); } };
  const copySnippet = async () => { if (!exportSnippet) return; try { await navigator.clipboard.writeText(exportSnippet); setCopiedExport(true); window.setTimeout(() => setCopiedExport(false), 1800); } catch (error) { setError(String(error)); } };

  const exportTabs: { id: ExportKind; label: string }[] = [
    { id: "vscode", label: "VS Code" },
    { id: "gradle", label: "Gradle" },
    { id: "sh", label: "sh / zsh" },
    { id: "pwsh", label: "PowerShell" },
    { id: "cmd", label: "CMD" },
    { id: "toolchains", label: "toolchains.xml" },
    { id: "idea", label: "IDEA misc.xml" },
  ];

  return <div>
    {config?.current_link_warning && <div role="status" className="mb-5 flex gap-3 rounded-xl border border-amber-500/30 bg-amber-500/10 p-4 text-sm"><AlertTriangle className="mt-0.5 size-4 shrink-0 text-amber-600" /><p className="leading-6">{t("installed.current.warning")}</p></div>}
    <header className="page-header">
      <div><p className="eyebrow">{t("installed.eyebrow")}</p><h1>{t("installed.title")}</h1><p>{t("installed.subtitle")}</p></div>
      <Button variant="outline" onClick={() => void refresh()} disabled={busy}>{busy ? <LoaderCircle className="animate-spin" /> : <RefreshCw />}{t("installed.rescan")}</Button>
    </header>
    <section className="mb-6 rounded-2xl border border-primary/20 bg-primary/5 p-6" aria-label={t("installed.current.aria")}>
      <div className="mb-4 flex items-center justify-between">
        <span className="eyebrow text-primary">GLOBAL ENVIRONMENT</span>
        <span className="badge">{active ? t("installed.current.badgeSelected") : t("installed.current.badgePending")}</span>
      </div>
      <div className="flex items-center gap-4">
        <Coffee className="size-10 text-primary" />
        <div className="min-w-0 flex-1">
          <h2 className="text-3xl font-semibold tracking-tight">{active ? t("installed.current.selectedTitle", { version: active.version }) : t("installed.current.pendingTitle")}</h2>
          <p className="mt-1 text-sm text-muted-foreground">{active ? t("installed.current.selectedHint", { vendor: active.vendor, arch: active.arch }) : t("installed.current.pendingHint")}</p>
        </div>
      </div>
      {active && <>
        <p className="mt-4 break-all font-mono text-xs text-muted-foreground">{active.path}</p>
        <div className="mt-4 flex flex-wrap gap-2">
          <Button variant="outline" size="sm" onClick={() => void copy()}>{copied ? <Check /> : <Copy />}{copied ? t("installed.current.copied") : t("installed.current.copy")}</Button>
          <Button variant="outline" size="sm" disabled={busy} onClick={async () => { const result = await verifyJava(); if (result) setVerification(result); }}><Play />{t("installed.current.verify")}</Button>
          <Button variant="outline" size="sm" onClick={() => setExportOpen((prev) => !prev)}>
            {exportOpen ? <ChevronUp /> : <ChevronDown />}{t("installed.current.exportToggle")}
          </Button>
        </div>
        {exportOpen && <div className="mt-4 space-y-3 rounded-xl border border-border bg-background/80 p-4">
          <div className="flex flex-wrap gap-2">
            {exportTabs.map((tab) => <button key={tab.id} type="button" className={`badge cursor-pointer ${exportKind === tab.id ? "bg-primary/15 text-primary" : ""}`} onClick={() => { setExportKind(tab.id); setCopiedExport(false); }}>{tab.label}</button>)}
          </div>
          <pre className="max-h-48 overflow-auto rounded-lg bg-muted p-3 text-[11px] leading-5">{exportSnippet}</pre>
          <Button variant="outline" size="sm" onClick={() => void copySnippet()}>{copiedExport ? <Check /> : <Copy />}{copiedExport ? t("installed.current.copied") : t("installed.current.copySnippet")}</Button>
        </div>}
      </>}
      {verification && <pre className="mt-4 overflow-x-auto rounded-lg bg-background p-3 text-xs">{verification}</pre>}
    </section>
    <TerminalConnection />
    <section className="panel mb-6">
      <h2 className="mb-3 flex items-center gap-2"><FolderInput className="size-4 text-primary" />{t("installed.import.title")}</h2>
      <form className="flex gap-2" onSubmit={async (event) => { event.preventDefault(); if (path.trim() && await importJdk(path.trim())) setPath(""); }}>
        <input className="field min-w-0 flex-1" aria-label={t("installed.import.aria")} placeholder={t("installed.import.placeholder")} value={path} onChange={(e) => setPath(e.target.value)} disabled={busy} />
        <Button type="button" variant="outline" size="icon" aria-label={t("installed.import.choose")} disabled={busy} onClick={async () => { const result = await chooseDirectory(); if (result) setPath(result); }}><FolderOpen /></Button>
        <Button type="submit" disabled={busy || !path.trim()}>{t("installed.import.submit")}</Button>
      </form>
    </section>
    <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
      <h2 className="text-sm font-semibold">{t("installed.list.title")}</h2>
      <span className="text-xs text-muted-foreground">{t("installed.list.summary", { count: jdks.length, lts: ltsCount, mb: totalSizeMb })}</span>
    </div>
    {jdks.length > 0 && <div className="panel mb-3 space-y-3">
      <div className="flex flex-wrap gap-2">
        <div className="relative min-w-44 flex-1">
          <Search className="pointer-events-none absolute left-3 top-2.5 size-4 text-muted-foreground" />
          <input className="field field-search w-full" aria-label={t("installed.search.aria")} placeholder={t("installed.search.placeholder")} value={jdkQuery} onChange={(e) => setJdkQuery(e.target.value)} />
        </div>
        <select className="field text-xs" aria-label={t("sort.label")} value={sortBy} onChange={(e) => setSortBy(e.target.value as typeof sortBy)}>
          <option value="default">{t("sort.default")}</option>
          <option value="version">{t("sort.versionDesc")}</option>
          <option value="size">{t("sort.sizeDesc")}</option>
          <option value="alias">{t("sort.alias")}</option>
        </select>
      </div>
      <div className="flex flex-wrap gap-2">
        {(["all", "managed", "imported"] as const).map((src) => <button key={src} type="button" className={`badge cursor-pointer ${sourceFilter === src ? "bg-primary/15 text-primary" : ""}`} onClick={() => setSourceFilter(src)}>{src === "all" ? t("processes.filterAll") : src === "managed" ? t("installed.source.managed") : t("installed.source.imported")}</button>)}
        <button type="button" className={`badge cursor-pointer ${ltsOnly ? "bg-primary/15 text-primary" : ""}`} onClick={() => setLtsOnly((prev) => !prev)}>{t("installed.filter.ltsOnly")}</button>
      </div>
      {vendors.length > 1 && <div className="flex flex-wrap gap-2">
        <button type="button" className={`badge cursor-pointer ${vendorFilter === "all" ? "bg-primary/15 text-primary" : ""}`} onClick={() => setVendorFilter("all")}>{t("processes.filterAll")}</button>
        {vendors.map((vendor) => <button key={vendor} type="button" className={`badge cursor-pointer ${vendorFilter === vendor ? "bg-primary/15 text-primary" : ""}`} onClick={() => setVendorFilter(vendor)}>{vendor}</button>)}
      </div>}
    </div>}
    <div className="space-y-3">
      {filteredJdks.map((jdk) => {
        const source = jdk.source === "managed" ? t("installed.source.managed") : t("installed.source.imported");
        const refs = (config?.projects ?? []).filter((p) => p.jdk_id === jdk.id);
        return <article key={jdk.id} className="panel">
          <div className="flex items-start gap-3">
            <div className="rounded-xl bg-muted p-3 text-primary"><Coffee className="size-5" /></div>
            <div className="min-w-0 flex-1">
              <div className="flex flex-wrap items-center gap-2">
                <h3 className="font-semibold">Java {jdk.version}</h3>
                {jdk.alias && <span className="badge bg-primary/15 text-primary">{jdk.alias}</span>}
                {refs.length > 0 && <span className="badge" title={refs.map((p) => p.path).join("\n")}>{t("refs.projects", { count: refs.length })}</span>}
                <span className="badge">{jdk.arch}</span>
                <span className="badge">{source}</span>
              </div>
              <p className="mt-1 text-sm text-muted-foreground">{jdk.vendor}{jdk.note ? ` · ${jdk.note}` : ""}</p>
              <p className="mt-2 break-all font-mono text-xs text-muted-foreground">{jdk.path}</p>
              {editingId === jdk.id && <form className="mt-3 flex flex-wrap gap-2" onSubmit={(event) => { event.preventDefault(); void saveMeta(jdk.id); }}>
                <input className="field w-36 text-xs" placeholder={t("installed.meta.aliasPlaceholder")} aria-label={t("installed.meta.aliasPlaceholder")} value={draftAlias} onChange={(e) => setDraftAlias(e.target.value)} disabled={metaBusy} />
                <input className="field min-w-44 flex-1 text-xs" placeholder={t("installed.meta.notePlaceholder")} aria-label={t("installed.meta.notePlaceholder")} value={draftNote} onChange={(e) => setDraftNote(e.target.value)} disabled={metaBusy} />
                <Button type="submit" size="sm" disabled={metaBusy}>{t("installed.meta.save")}</Button>
                <Button type="button" size="sm" variant="ghost" disabled={metaBusy} onClick={() => setEditingId(null)}>{t("common.cancel")}</Button>
              </form>}
            </div>
          </div>
          <div className="mt-4 flex items-center justify-end gap-2">
            <Button variant="ghost" size="sm" disabled={busy} onClick={() => void copyUseCmd(jdk)}>{copiedUseId === jdk.id ? <Check /> : <Copy />}{t("common.copyUse")}</Button>
            <Button variant="ghost" size="sm" disabled={busy || metaBusy} onClick={() => beginEditMeta(jdk)}><Pencil />{t("installed.meta.edit")}</Button>
            <Button variant="ghost" size="sm" disabled={busy} onClick={() => void openDirectory(jdk.id)}><FolderOpen />{t("installed.action.directory")}</Button>
            <Button variant="ghost" size="icon" aria-label={jdk.source === "managed" ? t("installed.action.delete", { name: jdk.name }) : t("installed.action.removeRecord", { name: jdk.name })} disabled={busy || jdk.id === active?.id} onClick={() => setDeleting(jdk)}><Trash2 /></Button>
            <Button size="sm" disabled={busy || jdk.id === active?.id} onClick={() => void activate(jdk.id)}>{jdk.id === active?.id ? <><Check />{t("installed.action.inUse")}</> : t("installed.action.enable")}</Button>
          </div>
        </article>;
      })}
      {!jdks.length && <div className="rounded-xl border border-dashed border-border p-10 text-center"><HardDrive className="mx-auto mb-3 size-8 text-muted-foreground" /><p className="text-sm text-muted-foreground">{busy ? t("installed.list.scanning") : t("installed.list.empty")}</p></div>}
      {jdks.length > 0 && !filteredJdks.length && <div className="rounded-xl border border-dashed border-border p-8 text-center">
        <p className="text-sm text-muted-foreground">{t("installed.search.empty")}</p>
        <Button className="mt-3" size="sm" variant="outline" onClick={() => { setJdkQuery(""); setVendorFilter("all"); setSourceFilter("all"); setLtsOnly(false); }}>{t("installed.search.clear")}</Button>
      </div>}
    </div>
    {warnings.length > 0 && <details className="panel mt-5 text-sm text-muted-foreground"><summary className="cursor-pointer">{t("installed.warnings.summary", { count: warnings.length })}</summary><ul className="mt-3 list-inside list-disc space-y-2">{warnings.map((warning, index) => <li key={index} className="break-words">{warning}</li>)}</ul></details>}
    {deleting && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-8" onClick={() => setDeleting(null)}>
      <div role="alertdialog" aria-modal="true" aria-labelledby="delete-title" className="panel max-w-md" onClick={(e) => e.stopPropagation()} onKeyDown={(e) => { if (e.key === "Escape") setDeleting(null); }}>
        <h2 id="delete-title">{deleting.source === "managed" ? t("installed.delete.titleManaged") : t("installed.delete.titleRecord")}</h2>
        <p className="my-4 text-sm text-muted-foreground">{deleting.source === "managed" ? t("installed.delete.bodyManaged", { name: deleting.name }) : t("installed.delete.bodyRecord", { name: deleting.name })}</p>
        <div className="flex justify-end gap-2">
          <Button variant="outline" autoFocus onClick={() => setDeleting(null)}>{t("common.cancel")}</Button>
          <Button disabled={busy} onClick={async () => { if (await removeJdk(deleting.id)) setDeleting(null); }}>{t("common.confirm")}</Button>
        </div>
      </div>
    </div>}
  </div>;
}
