import { useCallback, useEffect, useState } from "react";
import { Check, Download, FolderOpen, FolderPlus, Link2, RefreshCw, Search, TerminalSquare, Unlink, WandSparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import type { Config, ProjectInspection, ProjectListItem } from "@/lib/types";
import { useDeck } from "@/stores/deck";

const buildLabels: Record<ProjectInspection["build_system"], MessageKey> = {
  maven: "projects.build.maven",
  gradle: "projects.build.gradle",
  unknown: "projects.build.unknown",
};

function matchingJdk(config: Config | null, major: number | null) {
  if (!config || major === null) return undefined;
  return config.jdks.filter((jdk) => jdk.major_version === major)
    .sort((a, b) => b.version.localeCompare(a.version, undefined, { numeric: true }))[0];
}

function statusKey(item: ProjectListItem): MessageKey {
  if (item.recommendation_status === "missing_jdk") return "projects.status.missingJdk";
  if (item.recommendation_status === "mismatch") return "projects.status.mismatch";
  if (item.recommendation_status === "matched") return "projects.status.matched";
  return item.directory_exists ? "projects.status.noRecommendation" : "projects.status.missingDirectory";
}

export function Projects() {
  const { config, busy, acceptConfig, openDownload } = useDeck();
  const { t } = useI18n();
  const [items, setItems] = useState<ProjectListItem[]>([]);
  const [draft, setDraft] = useState<ProjectInspection | null>(null);
  const [draftJdk, setDraftJdk] = useState("");
  const [writeVersionFile, setWriteVersionFile] = useState(false);
  const [removeVersionFile, setRemoveVersionFile] = useState(false);
  const [loading, setLoading] = useState(true);
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [statusFilter, setStatusFilter] = useState<"all" | "matched" | "mismatch" | "missing_jdk">("all");
  const [buildFilter, setBuildFilter] = useState<"all" | "maven" | "gradle" | "unknown">("all");
  const [tagFilter, setTagFilter] = useState<string>("all");
  const [editingTagPath, setEditingTagPath] = useState<string | null>(null);
  const [tagDraft, setTagDraft] = useState("");
  const [copiedPath, setCopiedPath] = useState<string | null>(null);
  const [showDrift, setShowDrift] = useState(false);
  const [confirmBatchAlign, setConfirmBatchAlign] = useState(false);
  const [batchNotice, setBatchNotice] = useState<string | null>(null);
  const [sortBy, setSortBy] = useState<"default" | "name" | "status" | "major" | "tag">("default");
  const [batchTag, setBatchTag] = useState("");
  const [showBatchTag, setShowBatchTag] = useState(false);
  const [unbinding, setUnbinding] = useState<ProjectListItem | null>(null);
  const [exportPreview, setExportPreview] = useState<{ item: ProjectListItem; json: string } | null>(null);
  const disabled = busy || pending !== null;

  const refresh = useCallback(async () => {
    setLoading(true);
    try { setItems(await api.listProjects()); setError(null); }
    catch (reason) { setError(String(reason)); }
    finally { setLoading(false); }
  }, []);
  useEffect(() => { void refresh(); }, [refresh]);

  async function finish(config: Config) {
    acceptConfig(config);
    await refresh();
  }
  async function addProject() {
    if (disabled) return;
    setPending("choose"); setError(null);
    try {
      const path = await api.chooseDirectory();
      if (!path) return;
      const inspection = await api.inspectProject(path);
      const recommended = matchingJdk(config, inspection.recommended_major);
      setDraft(inspection);
      setDraftJdk(recommended?.id ?? config?.global_jdk_id ?? config?.jdks[0]?.id ?? "");
      setWriteVersionFile(false);
    } catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  async function bind(path: string, jdkId: string, writeFile = false) {
    if (!jdkId || disabled) return;
    setPending(path); setError(null);
    try { await finish(await api.bindProject(path, jdkId, writeFile)); setDraft(null); }
    catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  async function bindMaven(path: string, mavenId: string) {
    if (disabled) return;
    setPending(path); setError(null);
    try { await finish(await api.bindProjectMaven(path, mavenId || null)); }
    catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  async function bindGradle(path: string, gradleId: string) {
    if (disabled) return;
    setPending(path); setError(null);
    try { await finish(await api.bindProjectGradle(path, gradleId || null)); }
    catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  async function bindTag(path: string, tag: string) {
    if (disabled) return;
    setPending(path); setError(null);
    try { await finish(await api.bindProjectTag(path, tag.trim() || null)); setEditingTagPath(null); }
    catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  async function unbind(path: string) {
    if (disabled) return;
    setPending(path); setError(null);
    try { await finish(await api.unbindProject(path, removeVersionFile)); }
    catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  async function openDirectory(path: string) {
    setError(null);
    try { await api.openProjectDirectory(path); }
    catch (reason) { setError(String(reason)); }
  }
  function openExportPreview(item: ProjectListItem) {
    const javaVersion = item.bound_jdk ? String(item.bound_jdk.major_version) : null;
    const mavenVersion = item.binding.maven_id ? (config?.mavens.find((m) => m.id === item.binding.maven_id)?.version ?? null) : null;
    const gradleVersion = item.binding.gradle_id ? (config?.gradles.find((g) => g.id === item.binding.gradle_id)?.version ?? null) : null;
    const payload: Record<string, string> = {};
    if (javaVersion) payload.java_version = javaVersion;
    if (mavenVersion) payload.maven_version = mavenVersion;
    if (gradleVersion) payload.gradle_version = gradleVersion;
    setExportPreview({ item, json: JSON.stringify(payload, null, 2) });
  }
  async function exportJdeckJson(item: ProjectListItem, force = false) {
    if (disabled) return;
    setExportPreview(null);
    setPending(item.binding.path); setError(null);
    const javaVersion = item.bound_jdk ? String(item.bound_jdk.major_version) : null;
    const mavenVersion = item.binding.maven_id ? (config?.mavens.find((m) => m.id === item.binding.maven_id)?.version ?? null) : null;
    const gradleVersion = item.binding.gradle_id ? (config?.gradles.find((g) => g.id === item.binding.gradle_id)?.version ?? null) : null;
    try {
      await api.writeProjectJdeckJson(item.binding.path, javaVersion, mavenVersion, gradleVersion, force);
      await refresh();
    } catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  async function applyBatchTag(tag: string) {
    if (disabled || !filteredItems.length) return;
    setPending("batch-tag"); setError(null); setBatchNotice(null);
    try {
      let latest = config;
      for (const item of filteredItems) {
        if (item.directory_exists) {
          latest = await api.bindProjectTag(item.binding.path, tag.trim() || null);
        }
      }
      if (latest) acceptConfig(latest);
      await refresh();
      setShowBatchTag(false);
      setBatchTag("");
      setBatchNotice(t("projects.batchTag.done", { count: filteredItems.length }));
    } catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }

  const tags = Array.from(new Set(items.map((item) => item.binding.tag).filter((value): value is string => !!value))).sort();
  const alignableItems = items
    .map((item) => {
      if (item.recommendation_status !== "mismatch" || !item.directory_exists) return null;
      const target = matchingJdk(config, item.inspection?.recommended_major ?? null);
      return target ? { item, target } : null;
    })
    .filter((entry): entry is { item: ProjectListItem; target: NonNullable<ReturnType<typeof matchingJdk>> } => entry !== null);
  async function runBatchAlign() {
    setConfirmBatchAlign(false);
    setPending("batch-align"); setError(null); setBatchNotice(null);
    let done = 0;
    try {
      let latest = config;
      for (const { item, target } of alignableItems) {
        latest = await api.bindProject(item.binding.path, target.id, false);
        done += 1;
      }
      if (latest) acceptConfig(latest);
      await refresh();
      setBatchNotice(t("projects.batchAlign.done", { count: done }));
    } catch (reason) { setError(String(reason)); }
    finally { setPending(null); }
  }
  const matchedCount = items.filter((item) => item.recommendation_status === "matched").length;
  const mismatchCount = items.filter((item) => item.recommendation_status === "mismatch").length;
  const missingJdkCount = items.filter((item) => item.recommendation_status === "missing_jdk").length;
  const driftItems = items.filter((item) => {
    if (!item.directory_exists || item.recommendation_status === "mismatch" || item.recommendation_status === "missing_jdk") return true;
    const dm = item.inspection?.declared_maven;
    const dg = item.inspection?.declared_gradle;
    if (dm && item.binding.maven_id && config?.mavens.find((m) => m.id === item.binding.maven_id)?.version !== dm) return true;
    if (dg && item.binding.gradle_id && config?.gradles.find((g) => g.id === item.binding.gradle_id)?.version !== dg) return true;
    return false;
  });
  async function copyCliCommand(path: string) {
    try {
      await navigator.clipboard.writeText(`cd "${path}" && jdeck-cli current`);
      setCopiedPath(path);
      window.setTimeout(() => setCopiedPath(null), 1500);
    } catch (reason) { setError(String(reason)); }
  }
  const filteredItems = items.filter((item) => {
    if (statusFilter !== "all" && item.recommendation_status !== statusFilter) return false;
    if (buildFilter !== "all" && (item.inspection?.build_system ?? "unknown") !== buildFilter) return false;
    if (tagFilter === "__untagged__" && item.binding.tag) return false;
    if (tagFilter !== "all" && tagFilter !== "__untagged__" && item.binding.tag !== tagFilter) return false;
    const needle = query.trim().toLowerCase();
    if (!needle) return true;
    const name = item.inspection?.name ?? item.binding.path.split(/[\\/]/).at(-1) ?? item.binding.path;
    return name.toLowerCase().includes(needle) || item.binding.path.toLowerCase().includes(needle) || (item.binding.tag ?? "").toLowerCase().includes(needle);
  }).sort((a, b) => {
    if (sortBy === "name") {
      const na = a.inspection?.name ?? a.binding.path;
      const nb = b.inspection?.name ?? b.binding.path;
      return na.localeCompare(nb);
    }
    if (sortBy === "status") {
      const rank = (item: ProjectListItem) => !item.directory_exists ? 0 : item.recommendation_status === "missing_jdk" ? 1 : item.recommendation_status === "mismatch" ? 2 : item.recommendation_status === "matched" ? 3 : 4;
      return rank(a) - rank(b);
    }
    if (sortBy === "major") return (b.inspection?.recommended_major ?? 0) - (a.inspection?.recommended_major ?? 0);
    if (sortBy === "tag") return (a.binding.tag ?? "zzz").localeCompare(b.binding.tag ?? "zzz");
    return 0;
  });
  const draftRecommended = matchingJdk(config, draft?.recommended_major ?? null);
  return <div>
    <header className="page-header">
      <div><p className="eyebrow">{t("projects.eyebrow")}</p><h1>{t("projects.title")}</h1><p>{t("projects.subtitle")}</p></div>
      <div className="flex flex-wrap gap-2">
        {alignableItems.length > 0 && <Button variant="outline" disabled={disabled} onClick={() => setConfirmBatchAlign(true)}><WandSparkles />{t("projects.batchAlign.button", { count: alignableItems.length })}</Button>}
        <Button variant="outline" size="icon" aria-label={t("projects.refresh")} disabled={disabled || loading} onClick={() => void refresh()}><RefreshCw className={loading ? "animate-spin" : ""} /></Button>
        <Button disabled={disabled} onClick={() => void addProject()}><FolderPlus />{t("projects.add")}</Button>
      </div>
    </header>
    {batchNotice && <p role="status" className="mb-4 rounded-xl border border-emerald-500/30 bg-emerald-500/5 px-4 py-2 text-xs text-emerald-700 dark:text-emerald-400">{batchNotice}</p>}
    {confirmBatchAlign && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6">
      <section role="alertdialog" aria-modal="true" className="panel max-w-lg space-y-4 shadow-xl">
        <h2>{t("projects.batchAlign.title")}</h2>
        <div className="max-h-48 space-y-1 overflow-auto text-xs">
          {alignableItems.map(({ item, target }) => <div key={item.binding.path} className="flex items-center justify-between gap-2 rounded border border-border px-2 py-1.5">
            <span className="truncate font-mono">{item.inspection?.name ?? item.binding.path}</span>
            <span className="shrink-0 text-muted-foreground">{item.bound_jdk?.version ?? "?"} → {target.version}</span>
          </div>)}
        </div>
        <div className="flex justify-end gap-2">
          <Button variant="outline" autoFocus onClick={() => setConfirmBatchAlign(false)}>{t("common.cancel")}</Button>
          <Button onClick={() => void runBatchAlign()}>{t("common.confirm")}</Button>
        </div>
      </section>
    </div>}
    {error && <div role="alert" className="panel mb-4 border-destructive/30"><p className="break-words text-sm text-destructive">{error}</p><Button className="mt-3" variant="outline" disabled={loading} onClick={() => void refresh()}>{t("common.retry")}</Button></div>}
    {draft && <section className="panel mb-5 space-y-4" aria-label={t("projects.alert.aria")}>
      <div><p className="eyebrow">{t("projects.new.eyebrow")}</p><h2 className="mt-1 break-all">{draft.name}</h2><p className="mt-1 break-all text-xs text-muted-foreground">{draft.path}</p></div>
      <div className="flex flex-wrap items-center gap-2 text-xs">
        <span className="badge">{t(buildLabels[draft.build_system])}</span>
        {draft.recommended_major !== null ? <span>{t("projects.new.recommended", { major: draft.recommended_major, source: draft.recommendation_source ?? t("common.unknown") })}</span> : <span className="text-muted-foreground">{t("projects.new.noRecommendation")}</span>}
      </div>
      {draft.recommended_major !== null && !draftRecommended && <div className="rounded-lg border border-border bg-muted/40 p-3 text-sm">
        <p>{t("projects.new.missingJdk", { major: draft.recommended_major })}</p>
        <Button className="mt-3" variant="outline" onClick={() => openDownload(draft.recommended_major!)}><Download />{t("projects.new.goDownload")}</Button>
      </div>}
      <div className="flex flex-col gap-3 sm:flex-row sm:items-end">
        <label className="min-w-0 flex-1 text-xs text-muted-foreground">{t("projects.new.bindLabel")}
          <select aria-label={t("projects.new.jdkAria")} className="field mt-1 w-full" value={draftJdk} disabled={disabled || !config?.jdks.length} onChange={(event) => setDraftJdk(event.target.value)}>
            {!config?.jdks.length && <option value="">{t("projects.new.noJdk")}</option>}
            {config?.jdks.map((jdk) => <option key={jdk.id} value={jdk.id}>{jdk.version} · {jdk.vendor} · {jdk.path}</option>)}
          </select>
        </label>
        <Button disabled={disabled || !draftJdk} onClick={() => void bind(draft.path, draftJdk, writeVersionFile)}><Link2 />{pending === draft.path ? t("projects.new.binding") : t("projects.new.bind")}</Button>
      </div>
      <label className="flex items-start gap-2 text-xs text-muted-foreground">
        <input type="checkbox" checked={writeVersionFile} disabled={disabled || !!draft.existing_version_file} onChange={(event) => setWriteVersionFile(event.target.checked)} />
        <span>{t("projects.new.writeVersionFile")}{draft.existing_version_file && ` · ${t("projects.new.hasVersionFile")}`}</span>
      </label>
    </section>}
    <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
      <h2 className="text-sm font-medium">{t("projects.list.title")} <span className="text-muted-foreground">{filteredItems.length}</span></h2>
      <label className="flex items-center gap-2 text-xs text-muted-foreground"><input type="checkbox" checked={removeVersionFile} onChange={(event) => setRemoveVersionFile(event.target.checked)} />{t("projects.list.clearVersionFile")}</label>
    </div>
    {items.length > 0 && <div className="panel mb-3 space-y-3">
      <div className="flex flex-wrap gap-2">
        <div className="relative min-w-44 flex-1">
          <Search className="pointer-events-none absolute left-3 top-2.5 size-4 text-muted-foreground" />
          <input className="field field-search w-full" aria-label={t("projects.search.aria")} placeholder={t("projects.search.placeholder")} value={query} onChange={(event) => setQuery(event.target.value)} />
        </div>
        <select className="field text-xs" aria-label={t("sort.label")} value={sortBy} onChange={(e) => setSortBy(e.target.value as typeof sortBy)}>
          <option value="default">{t("sort.default")}</option>
          <option value="name">{t("sort.name")}</option>
          <option value="status">{t("sort.status")}</option>
          <option value="major">{t("sort.major")}</option>
          <option value="tag">{t("sort.tag")}</option>
        </select>
        <Button type="button" size="sm" variant="outline" disabled={disabled || !filteredItems.length} onClick={() => setShowBatchTag((prev) => !prev)}>{t("projects.batchTag.button")}</Button>
      </div>
      {showBatchTag && <form className="flex flex-wrap items-center gap-2 rounded-lg border border-border p-2" onSubmit={(e) => { e.preventDefault(); void applyBatchTag(batchTag); }}>
        <input className="field min-w-40 flex-1 text-xs" placeholder={t("projects.tag.placeholder")} value={batchTag} onChange={(e) => setBatchTag(e.target.value)} disabled={disabled} />
        <Button type="submit" size="sm" disabled={disabled}>{t("projects.batchTag.apply", { count: filteredItems.length })}</Button>
        <Button type="button" size="sm" variant="ghost" onClick={() => setShowBatchTag(false)}>{t("common.cancel")}</Button>
      </form>}
      <div className="flex flex-wrap items-center gap-2">
        {(["all", "matched", "mismatch", "missing_jdk"] as const).map((key) => <button key={key} type="button" className={`badge cursor-pointer ${statusFilter === key ? "bg-primary/15 text-primary" : ""}`} onClick={() => setStatusFilter(key)}>{t(key === "all" ? "processes.filterAll" : key === "matched" ? "projects.status.matched" : key === "mismatch" ? "projects.status.mismatch" : "projects.status.missingJdk")}</button>)}
        <span className="ml-auto flex items-center gap-2 text-xs text-muted-foreground">
          {t("projects.summary", { matched: matchedCount, mismatch: mismatchCount, missing: missingJdkCount })}
          <button type="button" className={`badge cursor-pointer ${driftItems.length ? "text-amber-600" : "text-emerald-600"}`} onClick={() => setShowDrift((prev) => !prev)}>
            {driftItems.length ? t("projects.drift.count", { count: driftItems.length }) : t("projects.drift.clean")}
          </button>
        </span>
      </div>
      {showDrift && driftItems.length > 0 && <div className="space-y-1 rounded-lg border border-amber-500/30 bg-amber-500/5 p-3 text-xs">
        {driftItems.map((item) => <div key={item.binding.path} className="flex flex-wrap items-center justify-between gap-2">
          <span className="font-mono break-all">{item.binding.path}</span>
          <span className="badge text-amber-600">{t(statusKey(item))}</span>
        </div>)}
      </div>}
      <div className="flex flex-wrap items-center gap-2">
        {(["all", "maven", "gradle", "unknown"] as const).map((b) => <button key={b} type="button" className={`badge cursor-pointer ${buildFilter === b ? "bg-primary/15 text-primary" : ""}`} onClick={() => setBuildFilter(b)}>{b === "all" ? t("processes.filterAll") : t(buildLabels[b])}</button>)}
        <button type="button" className={`badge cursor-pointer ${tagFilter === "__untagged__" ? "bg-primary/15 text-primary" : ""}`} onClick={() => setTagFilter(tagFilter === "__untagged__" ? "all" : "__untagged__")}>{t("projects.tag.untagged")}</button>
        {(query || statusFilter !== "all" || buildFilter !== "all" || tagFilter !== "all") && <Button type="button" size="sm" variant="ghost" onClick={() => { setQuery(""); setStatusFilter("all"); setBuildFilter("all"); setTagFilter("all"); }}>{t("installed.search.clear")}</Button>}
        <Button type="button" size="sm" variant="ghost" onClick={() => void navigator.clipboard.writeText(["| Project | Build | JDK | Tag |", "| --- | --- | --- | --- |", ...filteredItems.map((i) => `| ${i.inspection?.name ?? i.binding.path} | ${i.inspection?.build_system ?? "unknown"} | ${i.bound_jdk?.version ?? i.binding.jdk_id} | ${i.binding.tag ?? "-"} |`)].join("\n"))}>{t("projects.copyMatrix")}</Button>
      </div>
      {tags.length > 0 && <div className="flex flex-wrap items-center gap-2">
        <button type="button" className={`badge cursor-pointer ${tagFilter === "all" ? "bg-primary/15 text-primary" : ""}`} onClick={() => setTagFilter("all")}>{t("projects.tag.all")}</button>
        {tags.map((tag) => <button key={tag} type="button" className={`badge cursor-pointer ${tagFilter === tag ? "bg-primary/15 text-primary" : ""}`} onClick={() => setTagFilter(tag)}>#{tag}</button>)}
      </div>}
    </div>}
    {loading && <p role="status" className="panel text-sm text-muted-foreground">{t("projects.list.loading")}</p>}
    {!loading && items.length === 0 && !draft && <div className="panel py-12 text-center">
      <FolderPlus className="mx-auto size-7 text-muted-foreground" />
      <h2 className="mt-4">{t("projects.list.emptyTitle")}</h2>
      <p className="hint mx-auto mt-2 max-w-md">{t("projects.list.emptyHint")}</p>
      <Button className="mt-5" disabled={disabled} onClick={() => void addProject()}>{t("projects.list.choose")}</Button>
    </div>}
    <div className="space-y-3">{filteredItems.map((item) => {
      const recommended = item.inspection?.recommended_major ?? null;
      const recommendedJdk = matchingJdk(config, recommended);
      const name = item.inspection?.name ?? item.binding.path.split(/[\\/]/).at(-1) ?? item.binding.path;
      const versionFile = item.inspection?.existing_version_file ? ` · ${t("projects.card.versionFile", { file: item.inspection.existing_version_file })}` : "";
      return <article className="panel" key={item.binding.path}>
        <div className="flex flex-col gap-4 xl:flex-row xl:items-start xl:justify-between">
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="break-all">{name}</h2>
              <span className="badge">{item.inspection ? t(buildLabels[item.inspection.build_system]) : t("projects.card.unavailable")}</span>
              {item.inspection?.wrapper_hint && <span className="badge">{t("projects.card.wrapper", { hint: item.inspection.wrapper_hint })}</span>}
              {item.inspection?.declared_maven && <span className={`badge ${item.binding.maven_id && config?.mavens.find((m) => m.id === item.binding.maven_id)?.version !== item.inspection.declared_maven ? "text-amber-600" : ""}`}>{t("projects.card.declaredMaven", { version: item.inspection.declared_maven })}</span>}
              {item.inspection?.declared_gradle && <span className={`badge ${item.binding.gradle_id && config?.gradles.find((g) => g.id === item.binding.gradle_id)?.version !== item.inspection.declared_gradle ? "text-amber-600" : ""}`}>{t("projects.card.declaredGradle", { version: item.inspection.declared_gradle })}</span>}
              <span className={`badge ${item.recommendation_status === "mismatch" || item.recommendation_status === "missing_jdk" || !item.directory_exists ? "text-destructive" : ""}`}>{t(statusKey(item))}</span>
              {item.binding.tag ? (
                <button type="button" className="badge cursor-pointer bg-primary/10 text-primary" onClick={() => { setEditingTagPath(item.binding.path); setTagDraft(item.binding.tag ?? ""); }}>#{item.binding.tag}</button>
              ) : (
                <button type="button" className="badge cursor-pointer text-muted-foreground" onClick={() => { setEditingTagPath(item.binding.path); setTagDraft(""); }}>{t("projects.tag.add")}</button>
              )}
            </div>
            {editingTagPath === item.binding.path && <form className="mt-2 flex flex-wrap items-center gap-2" onSubmit={(event) => { event.preventDefault(); void bindTag(item.binding.path, tagDraft); }}>
              <input className="field w-40 text-xs" placeholder={t("projects.tag.placeholder")} aria-label={t("projects.tag.placeholder")} value={tagDraft} onChange={(e) => setTagDraft(e.target.value)} disabled={disabled} />
              <Button type="submit" size="sm" variant="outline" disabled={disabled}>{t("installed.meta.save")}</Button>
              <Button type="button" size="sm" variant="ghost" disabled={disabled} onClick={() => setEditingTagPath(null)}>{t("common.cancel")}</Button>
            </form>}
            <p className="mt-2 break-all text-xs text-muted-foreground">{item.binding.path}</p>
            <p className="mt-2 text-xs text-muted-foreground">{recommended !== null ? t("projects.card.recommended", { major: recommended, source: item.inspection?.recommendation_source ?? t("common.unknown") }) : t("projects.card.noBuildVersion")}{versionFile}</p>
          </div>
          <div className="flex shrink-0 gap-1">
            <Button variant="ghost" size="icon" aria-label={t("projects.card.copyCmd")} onClick={() => void copyCliCommand(item.binding.path)}>{copiedPath === item.binding.path ? <Check /> : <TerminalSquare />}</Button>
            <Button variant="ghost" size="icon" aria-label={t("projects.card.openAria", { path: item.binding.path })} disabled={!item.directory_exists} onClick={() => void openDirectory(item.binding.path)}><FolderOpen /></Button>
          </div>
        </div>
        {recommended !== null && !recommendedJdk && <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border bg-muted/40 p-3 text-xs">
          <span>{t("projects.card.missingRecommended", { major: recommended })}</span>
          <Button size="sm" variant="outline" onClick={() => openDownload(recommended)}><Download />{t("projects.card.downloadMajor", { major: recommended })}</Button>
        </div>}
        {(() => {
          const wm = item.inspection?.wrapper_maven_version ?? null;
          const wg = item.inspection?.wrapper_gradle_version ?? null;
          const dm = item.inspection?.declared_maven ?? null;
          const dg = item.inspection?.declared_gradle ?? null;
          const matchWM = wm ? config?.mavens.find((m) => m.version === wm) : undefined;
          const matchWG = wg ? config?.gradles.find((g) => g.version === wg) : undefined;
          const matchDM = dm ? config?.mavens.find((m) => m.version === dm || m.id === dm) : undefined;
          const matchDG = dg ? config?.gradles.find((g) => g.version === dg || g.id === dg) : undefined;
          const needWM = wm && (!matchWM || item.binding.maven_id !== matchWM.id);
          const needWG = wg && (!matchWG || item.binding.gradle_id !== matchWG.id);
          const needDM = matchDM && item.binding.maven_id !== matchDM.id;
          const needDG = matchDG && item.binding.gradle_id !== matchDG.id;
          if (!needWM && !needWG && !needDM && !needDG) return null;
          return <div className="mt-3 flex flex-wrap items-center gap-2 rounded-lg border border-border bg-muted/40 p-3 text-xs">
            {needWM && (matchWM
              ? <Button size="sm" variant="outline" disabled={disabled} onClick={() => void bindMaven(item.binding.path, matchWM.id)}><WandSparkles />{t("projects.card.alignWrapper", { tool: `Maven ${wm}` })}</Button>
              : <span className="badge text-amber-600">{t("projects.card.wrapperMissing", { tool: `Maven ${wm}` })}</span>)}
            {needWG && (matchWG
              ? <Button size="sm" variant="outline" disabled={disabled} onClick={() => void bindGradle(item.binding.path, matchWG.id)}><WandSparkles />{t("projects.card.alignWrapper", { tool: `Gradle ${wg}` })}</Button>
              : <span className="badge text-amber-600">{t("projects.card.wrapperMissing", { tool: `Gradle ${wg}` })}</span>)}
            {needDM && <Button size="sm" variant="outline" disabled={disabled} onClick={() => void bindMaven(item.binding.path, matchDM.id)}><WandSparkles />{t("projects.card.alignDeclared", { tool: `Maven ${matchDM.version}` })}</Button>}
            {needDG && <Button size="sm" variant="outline" disabled={disabled} onClick={() => void bindGradle(item.binding.path, matchDG.id)}><WandSparkles />{t("projects.card.alignDeclared", { tool: `Gradle ${matchDG.version}` })}</Button>}
          </div>;
        })()}
        <div className="mt-4 flex flex-col gap-2 border-t border-border pt-4 sm:flex-row">
          <select aria-label={t("projects.card.jdkAria", { name })} className="field min-w-0 flex-1" value={item.binding.jdk_id} disabled={disabled || !item.directory_exists} onChange={(event) => void bind(item.binding.path, event.target.value)}>
            {!item.bound_jdk && <option value={item.binding.jdk_id}>{t("projects.card.missingBinding", { id: item.binding.jdk_id })}</option>}
            {config?.jdks.map((jdk) => <option key={jdk.id} value={jdk.id}>{jdk.version} · {jdk.vendor}</option>)}
          </select>
          {(!!config?.mavens.length || !!item.binding.maven_id) && <select aria-label={t("projects.card.mavenAria", { name })} className="field min-w-0 sm:w-44" value={item.binding.maven_id ?? ""} disabled={disabled || !item.directory_exists} onChange={(event) => void bindMaven(item.binding.path, event.target.value)}>
            <option value="">{t("projects.card.mavenGlobal")}</option>
            {item.binding.maven_id && !config?.mavens.some((maven) => maven.id === item.binding.maven_id) && <option value={item.binding.maven_id}>{t("projects.card.missingBinding", { id: item.binding.maven_id })}</option>}
            {config?.mavens.map((maven) => <option key={maven.id} value={maven.id}>Maven {maven.version}</option>)}
          </select>}
          {(!!config?.gradles.length || !!item.binding.gradle_id) && <select aria-label={t("projects.card.gradleAria", { name })} className="field min-w-0 sm:w-44" value={item.binding.gradle_id ?? ""} disabled={disabled || !item.directory_exists} onChange={(event) => void bindGradle(item.binding.path, event.target.value)}>
            <option value="">{t("projects.card.gradleGlobal")}</option>
            {item.binding.gradle_id && !config?.gradles.some((gradle) => gradle.id === item.binding.gradle_id) && <option value={item.binding.gradle_id}>{t("projects.card.missingBinding", { id: item.binding.gradle_id })}</option>}
            {config?.gradles.map((gradle) => <option key={gradle.id} value={gradle.id}>Gradle {gradle.version}</option>)}
          </select>}
          <Button variant="outline" disabled={disabled || !recommendedJdk || item.bound_jdk?.major_version === recommended} onClick={() => recommendedJdk && void bind(item.binding.path, recommendedJdk.id)}><WandSparkles />{t("projects.card.align")}</Button>
          <Button variant="outline" disabled={disabled || !item.directory_exists || !item.bound_jdk} onClick={() => openExportPreview(item)}>{t("projects.card.exportJdeck")}</Button>
          <Button variant="outline" disabled={disabled} onClick={() => setUnbinding(item)}><Unlink />{pending === item.binding.path ? t("projects.card.working") : t("projects.card.unbind")}</Button>
        </div>
      </article>;
    })}</div>
    {unbinding && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6">
      <section role="alertdialog" aria-modal="true" className="panel max-w-md space-y-4 shadow-xl">
        <h2>{t("projects.unbind.title")}</h2>
        <p className="break-all text-sm text-muted-foreground">{t("projects.unbind.body", { path: unbinding.binding.path })}</p>
        <div className="flex justify-end gap-2">
          <Button variant="outline" autoFocus onClick={() => setUnbinding(null)}>{t("common.cancel")}</Button>
          <Button onClick={() => { const path = unbinding.binding.path; setUnbinding(null); void unbind(path); }}>{t("common.confirm")}</Button>
        </div>
      </section>
    </div>}
    {exportPreview && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-6">
      <section role="dialog" aria-modal="true" className="panel max-w-md space-y-4 shadow-xl">
        <h2>{t("projects.exportPreview.title")}</h2>
        <pre className="rounded-lg bg-muted p-3 text-xs">{exportPreview.json}</pre>
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={() => setExportPreview(null)}>{t("common.cancel")}</Button>
          <Button variant="outline" onClick={() => void exportJdeckJson(exportPreview.item, false)}>{t("projects.exportPreview.write")}</Button>
          <Button onClick={() => void exportJdeckJson(exportPreview.item, true)}>{t("projects.exportPreview.overwrite")}</Button>
        </div>
      </section>
    </div>}
  </div>;
}
