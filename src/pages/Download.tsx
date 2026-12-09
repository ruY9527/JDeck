import { useEffect, useRef, useState } from "react";
import { Download as DownloadIcon, LoaderCircle, RefreshCw, Search, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { api } from "@/lib/ipc";
import { isActiveJob, type Package, type DownloadProgress } from "@/lib/types";
import { useDeck } from "@/stores/deck";

function bytes(value: number): string { return value >= 1024**3 ? `${(value/1024**3).toFixed(1)} GB` : `${(value/1024**2).toFixed(1)} MB`; }
const labels: Record<DownloadProgress["stage"],string> = { metadata: "获取下载信息", downloading: "正在下载", verifying: "SHA-256 校验", extracting: "解压安装包", installing: "登记 JDK", completed: "已安装", cancelled: "已取消", failed: "下载失败" };
function Job({ job }: { job: DownloadProgress }) {
  const cancel = useDeck((state) => state.cancelDownload);
  const percentage = job.total ? Math.min(100, job.bytes/job.total*100) : undefined;
  return <div className="mt-3 space-y-2"><div className="flex items-center justify-between gap-3 text-xs"><span role="status" className={job.stage === "failed" ? "text-destructive" : "text-primary"}>{labels[job.stage]}{job.stage === "downloading" && ` · ${bytes(job.bytes)}${job.total ? ` / ${bytes(job.total)} · ${percentage?.toFixed(0)}%` : ""} · ${bytes(job.speed)}/s`}</span>{isActiveJob(job) && <button aria-label="取消下载" className="text-muted-foreground hover:text-foreground" onClick={() => void cancel(job.job_id)}><X className="size-4" /></button>}</div>{isActiveJob(job) && <progress aria-label="下载进度" className="h-1.5 w-full accent-[var(--primary)]" max={100} value={percentage} />}{job.error && <p role="alert" className="break-words text-xs text-destructive">{job.error}</p>}</div>;
}

export function Download() {
  const { jobs, startDownload, config, downloadMajor, consumeDownloadMajor } = useDeck();
  const [version, setVersion] = useState("LTS"); const [distribution,setDistribution] = useState(""); const [search,setSearch] = useState("");
  const [packages,setPackages] = useState<Package[]>([]); const [loading,setLoading] = useState(false); const [error,setError] = useState<string | null>(null); const [refresh,setRefresh] = useState(0);
  const generation = useRef(0);
  useEffect(() => {
    if (downloadMajor !== null) {
      setVersion(String(downloadMajor));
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
  const filtered = packages.filter((item) => `${item.distribution} ${item.java_version} ${item.filename}`.toLowerCase().includes(search.toLowerCase()));
  const allJobs = Object.values(jobs); const activeCount = allJobs.filter(isActiveJob).length;
  return <div><header className="page-header"><div><p className="eyebrow">YOUR NEXT RUNTIME</p><h1>下载中心</h1><p>通过 Foojay 获取 OpenJDK，校验后自动加入已安装列表。</p></div><Button variant="outline" size="icon" aria-label="刷新下载列表" disabled={loading} onClick={() => setRefresh((n) => n+1)}><RefreshCw className={loading ? "animate-spin" : ""} /></Button></header>
    <div className="mb-5 space-y-3"><div role="group" aria-label="Java 版本" className="flex flex-wrap gap-1 rounded-xl border border-border bg-card p-1">{["All","LTS","25","21","17","11","8"].map((value) => <button key={value} aria-pressed={version === value} onClick={() => setVersion(value)} className={`flex-1 rounded-lg px-2 py-2 text-xs ${version === value ? "bg-primary text-primary-foreground" : "text-muted-foreground hover:bg-muted"}`}>{value}</button>)}</div><div className="flex gap-3"><select className="field min-w-40" aria-label="发行商" value={distribution} onChange={(e) => setDistribution(e.target.value)}><option value="">全部发行商</option>{[["temurin","Temurin"],["graalvm_community","GraalVM Community"],["corretto","Corretto"],["zulu","Zulu"],["microsoft","Microsoft"],["liberica","Liberica"]].map(([id,label]) => <option key={id} value={id}>{label}</option>)}</select><label className="relative min-w-0 flex-1"><Search className="absolute left-3 top-3 size-4 text-muted-foreground" /><input aria-label="搜索 JDK" className="field field-search w-full" placeholder="搜索版本或安装包…" value={search} onChange={(e) => setSearch(e.target.value)} /></label></div></div>
    {error && <div role="alert" className="panel mb-4 border-destructive/30"><p className="break-words text-sm text-destructive">{error}</p><p className="hint mt-2">请检查网络，或在设置中配置 HTTP / SOCKS5 代理后重试。</p><Button className="mt-3" variant="outline" onClick={() => setRefresh((n) => n+1)}>重试</Button></div>}
    {loading && <div role="status" className="flex items-center gap-2 py-8 text-sm text-muted-foreground"><LoaderCircle className="size-4 animate-spin" />正在查询发行商安装包…</div>}
    <div className="space-y-3">{filtered.map((item) => {
      const job = allJobs.filter((job) => job.package_id === item.id).at(-1); const active = job && isActiveJob(job);
      const installed = config?.jdks.some((jdk) => jdk.source === "managed" && jdk.path.split(/[\\/]/).includes(`jdeck-${item.id}`));
      return <article className="panel" key={item.id}><div className="flex items-center justify-between gap-4"><div className="min-w-0"><div className="flex items-center gap-2"><h2 className="capitalize">{item.distribution} <span className="font-normal">{item.java_version}</span></h2>{item.term_of_support === "lts" && <span className="badge">LTS</span>}</div><p className="mt-1 text-xs text-muted-foreground">{item.architecture} · {item.archive_type} · {item.size ? bytes(item.size) : "大小以下载响应为准"}</p><p className="mt-2 truncate text-[11px] text-muted-foreground" title={item.filename}>{item.filename}</p></div><Button variant={installed ? "outline" : "default"} disabled={!!active || activeCount >= 2 || !!installed} onClick={() => void startDownload(item.id)}><DownloadIcon />{installed ? "已安装" : active ? "下载中" : "下载"}</Button></div>{job && <Job job={job} />}</article>;
    })}</div>
    {!loading && !error && filtered.length === 0 && <p className="py-10 text-center text-sm text-muted-foreground">当前系统与筛选条件没有匹配的安装包。</p>}
    {allJobs.some((job) => !filtered.some((item) => item.id === job.package_id)) && <section className="panel mt-5"><h2>其他下载任务</h2>{allJobs.filter((job) => !filtered.some((item) => item.id === job.package_id)).map((job) => <div key={job.job_id} className="mt-4"><p className="truncate text-xs text-muted-foreground">{job.package_id}</p><Job job={job} /></div>)}</section>}
  </div>;
}
