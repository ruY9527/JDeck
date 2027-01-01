import { useEffect, useRef, useState } from "react";
import { Download as DownloadIcon, LoaderCircle, RefreshCw, Search, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import { isActiveJob, type Package, type DownloadProgress } from "@/lib/types";
import { useDeck } from "@/stores/deck";

function bytes(value: number): string { return value >= 1024**3 ? `${(value/1024**3).toFixed(1)} GB` : `${(value/1024**2).toFixed(1)} MB`; }

const stageLabels: Record<DownloadProgress["stage"], MessageKey> = {
  metadata: "download.stage.metadata",
  downloading: "download.stage.downloading",
  verifying: "download.stage.verifying",
  extracting: "download.stage.extracting",
  installing: "download.stage.installing",
  completed: "download.stage.completed",
  cancelled: "download.stage.cancelled",
  failed: "download.stage.failed",
};

function Job({ job }: { job: DownloadProgress }) {
  const cancel = useDeck((state) => state.cancelDownload);
  const { t } = useI18n();
  const percentage = job.total ? Math.min(100, job.bytes/job.total*100) : undefined;
  const detail = job.stage === "downloading"
    ? [`${bytes(job.bytes)}${job.total ? ` / ${bytes(job.total)} · ${percentage?.toFixed(0)}%` : ""} · ${bytes(job.speed)}/s`].join("")
    : null;
  return <div className="mt-3 space-y-2">
    <div className="flex items-center justify-between gap-3 text-xs">
      <span role="status" className={job.stage === "failed" ? "text-destructive" : "text-primary"}>{t(stageLabels[job.stage])}{detail && ` · ${detail}`}</span>
      {isActiveJob(job) && <button aria-label={t("download.cancel.aria")} className="text-muted-foreground hover:text-foreground" onClick={() => void cancel(job.job_id)}><X className="size-4" /></button>}
    </div>
    {isActiveJob(job) && <progress aria-label={t("download.progress.aria")} className="h-1.5 w-full accent-[var(--primary)]" max={100} value={percentage} />}
    {job.error && <p role="alert" className="break-words text-xs text-destructive">{job.error}</p>}
  </div>;
}

export function Download() {
  const { jobs, startDownload, config, downloadMajor, consumeDownloadMajor } = useDeck();
  const { t } = useI18n();
  const [version, setVersion] = useState("LTS"); const [distribution,setDistribution] = useState(""); const [search,setSearch] = useState(""); const [sortOrder, setSortOrder] = useState<"default" | "size_asc" | "size_desc">("default"); const [freeOnly, setFreeOnly] = useState(false); const [hideInstalled, setHideInstalled] = useState(false); const [archiveFilter, setArchiveFilter] = useState<"" | "zip" | "tar.gz">(""); const [archFilter, setArchFilter] = useState<"" | "x64" | "aarch64">("");
  const [packages,setPackages] = useState<Package[]>([]); const [loading,setLoading] = useState(false); const [error,setError] = useState<string | null>(null); const [refresh,setRefresh] = useState(0);
  const generation = useRef(0);
  useEffect(() => {
    if (downloadMajor !== null) {
      if ([8, 11, 17, 21, 25].includes(downloadMajor)) {
        setVersion(String(downloadMajor));
        setSearch("");
      } else {
        setVersion("All");
        setSearch(String(downloadMajor));
      }
      consumeDownloadMajor();
    }
  }, [downloadMajor, consumeDownloadMajor]);
  useEffect(() => {
    const current = ++generation.current; let disposed = false;
    setLoading(true); setError(null); setPackages([]);
    const timer = window.setTimeout(() => {
      void api.searchPackages({ version: ["All","LTS"].includes(version) ? null : Number(version), lts: version === "LTS", distribution: distribution || null }).then((data) => { if (!disposed && current === generation.current) setPackages(data); }).catch((error: unknown) => { if (!disposed && current === generation.current) setError(String(error)); }).finally(() => { if (!disposed && current === generation.current) setLoading(false); });
    }, 180);
    return () => { disposed = true; window.clearTimeout(timer); };
  },[version,distribution,refresh,config?.proxy.enabled,config?.proxy.url]);
  const filtered = packages
    .filter((item) => {
      if (freeOnly && !item.free_use_in_production) return false;
      if (archiveFilter && item.archive_type !== archiveFilter) return false;
      if (archFilter && !item.architecture.toLowerCase().includes(archFilter)) return false;
      if (hideInstalled && config?.jdks.some((jdk) => jdk.source === "managed" && jdk.path.split(/[\\/]/).includes(`jdeck-${item.id}`))) return false;
      return `${item.distribution} ${item.java_version} ${item.filename}`.toLowerCase().includes(search.toLowerCase());
    })
    .sort((a, b) => sortOrder === "size_asc" ? (a.size || Number.MAX_SAFE_INTEGER) - (b.size || Number.MAX_SAFE_INTEGER) : sortOrder === "size_desc" ? (b.size || 0) - (a.size || 0) : 0);
  const allJobs = Object.values(jobs); const activeCount = allJobs.filter(isActiveJob).length;
  const versionFilters = ["All", "LTS", "25", "21", "17", "11", "8"];
  return <div>
    <header className="page-header">
      <div><p className="eyebrow">{t("download.eyebrow")}</p><h1>{t("download.title")}</h1><p>{t("download.subtitle")}</p></div>
      <Button variant="outline" size="icon" aria-label={t("download.refresh")} disabled={loading} onClick={() => setRefresh((n) => n+1)}><RefreshCw className={loading ? "animate-spin" : ""} /></Button>
    </header>
    <div className="mb-5 space-y-3">
      <div role="group" aria-label={t("download.versions.aria")} className="flex flex-wrap gap-1 rounded-xl border border-border bg-card p-1">
        {versionFilters.map((value) => <button key={value} aria-pressed={version === value} onClick={() => setVersion(value)} className={`flex-1 rounded-lg px-2 py-2 text-xs ${version === value ? "bg-primary text-primary-foreground" : "text-muted-foreground hover:bg-muted"}`}>{value === "All" ? t("download.versions.all") : value}</button>)}
      </div>
      <div className="flex gap-3">
        <select className="field min-w-40" aria-label={t("download.distribution.aria")} value={distribution} onChange={(e) => setDistribution(e.target.value)}>
          <option value="">{t("download.distribution.all")}</option>
          {[["temurin","Temurin"],["graalvm_community","GraalVM Community"],["corretto","Corretto"],["zulu","Zulu"],["microsoft","Microsoft"],["liberica","Liberica"]].map(([id,label]) => <option key={id} value={id}>{label}</option>)}
        </select>
        <label className="relative min-w-0 flex-1"><Search className="absolute left-3 top-3 size-4 text-muted-foreground" /><input aria-label={t("download.search.aria")} className="field field-search w-full" placeholder={t("download.search.placeholder")} value={search} onChange={(e) => setSearch(e.target.value)} /></label>
        <button type="button" className={`badge cursor-pointer ${freeOnly ? "bg-primary/15 text-primary" : ""}`} onClick={() => setFreeOnly((prev) => !prev)}>{t("download.filter.freeOnly")}</button>
        <button type="button" className={`badge cursor-pointer ${hideInstalled ? "bg-primary/15 text-primary" : ""}`} onClick={() => setHideInstalled((prev) => !prev)}>{t("download.filter.hideInstalled")}</button>
        <select className="field text-xs" aria-label={t("download.filter.archive")} value={archiveFilter} onChange={(e) => setArchiveFilter(e.target.value as typeof archiveFilter)}>
          <option value="">{t("download.filter.archiveAll")}</option>
          <option value="zip">zip</option>
          <option value="tar.gz">tar.gz</option>
        </select>
        <select className="field text-xs" aria-label={t("download.filter.arch")} value={archFilter} onChange={(e) => setArchFilter(e.target.value as typeof archFilter)}>
          <option value="">{t("download.filter.archAll")}</option>
          <option value="x64">x64</option>
          <option value="aarch64">aarch64</option>
        </select>
        <button type="button" className={`badge cursor-pointer ${sortOrder !== "default" ? "bg-primary/15 text-primary" : ""}`} onClick={() => setSortOrder((prev) => prev === "default" ? "size_asc" : prev === "size_asc" ? "size_desc" : "default")}>{sortOrder === "size_asc" ? t("download.sort.smallest") : sortOrder === "size_desc" ? t("download.sort.largest") : t("download.sort.default")}</button>
      </div>
      <p className="hint">{t("download.matchCount", { count: filtered.length })}</p>
      {activeCount > 0 && <p className="hint">{t("download.activeSlots", { count: activeCount })}</p>}
    </div>
    {error && <div role="alert" className="panel mb-4 border-destructive/30"><p className="break-words text-sm text-destructive">{error}</p><p className="hint mt-2">{t("download.error.hint")}</p><Button className="mt-3" variant="outline" onClick={() => setRefresh((n) => n+1)}>{t("common.retry")}</Button></div>}
    {loading && <div role="status" className="flex items-center gap-2 py-8 text-sm text-muted-foreground"><LoaderCircle className="size-4 animate-spin" />{t("download.loading")}</div>}
    <div className="space-y-3">{filtered.map((item) => {
      const job = allJobs.filter((job) => job.package_id === item.id).at(-1); const active = job && isActiveJob(job);
      const installed = config?.jdks.some((jdk) => jdk.source === "managed" && jdk.path.split(/[\\/]/).includes(`jdeck-${item.id}`));
      return <article className="panel" key={item.id}>
        <div className="flex items-center justify-between gap-4">
          <div className="min-w-0">
            <div className="flex items-center gap-2"><h2 className="capitalize">{item.distribution} <span className="font-normal">{item.java_version}</span></h2>{item.term_of_support === "lts" && <span className="badge">LTS</span>}</div>
            <p className="mt-1 text-xs text-muted-foreground">{t("download.meta", { arch: item.architecture, archive: item.archive_type, size: item.size ? bytes(item.size) : t("download.sizeFromResponse") })}</p>
            <p className="mt-2 truncate text-[11px] text-muted-foreground" title={item.filename}>{item.filename}</p>
          </div>
          <Button variant={installed ? "outline" : "default"} disabled={!!active || activeCount >= 2 || !!installed} onClick={() => void startDownload(item.id)}><DownloadIcon />{installed ? t("download.action.installed") : active ? t("download.action.downloading") : job?.stage === "failed" ? t("common.retry") : t("download.action.download")}</Button>
        </div>
        {job && <Job job={job} />}
      </article>;
    })}</div>
    {!loading && !error && filtered.length === 0 && <p className="py-10 text-center text-sm text-muted-foreground">{t("download.empty")}</p>}
    {allJobs.some((job) => !filtered.some((item) => item.id === job.package_id)) && <section className="panel mt-5">
      <h2>{t("download.otherJobs")}</h2>
      {allJobs.filter((job) => !filtered.some((item) => item.id === job.package_id)).map((job) => <div key={job.job_id} className="mt-4"><p className="truncate text-xs text-muted-foreground">{job.package_id}</p><Job job={job} /></div>)}
    </section>}
  </div>;
}
