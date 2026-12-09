import { useCallback, useEffect, useState } from "react";
import { Download, FolderOpen, FolderPlus, Link2, RefreshCw, Unlink, WandSparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import { api } from "@/lib/ipc";
import type { Config, ProjectInspection, ProjectListItem } from "@/lib/types";
import { useDeck } from "@/stores/deck";

const buildLabels = { maven: "Maven", gradle: "Gradle", unknown: "未识别构建系统" };

function matchingJdk(config: Config | null, major: number | null) {
  if (!config || major === null) return undefined;
  return config.jdks.filter((jdk) => jdk.major_version === major)
    .sort((a, b) => b.version.localeCompare(a.version, undefined, { numeric: true }))[0];
}

function statusLabel(item: ProjectListItem) {
  if (item.recommendation_status === "missing_jdk") return "绑定的 JDK 已缺失";
  if (item.recommendation_status === "mismatch") return "与推荐版本不一致";
  if (item.recommendation_status === "matched") return "版本已匹配";
  return item.directory_exists ? "未声明推荐版本" : "项目目录不存在";
}

export function Projects() {
  const { config, busy, acceptConfig, openDownload } = useDeck();
  const [items, setItems] = useState<ProjectListItem[]>([]);
  const [draft, setDraft] = useState<ProjectInspection | null>(null);
  const [draftJdk, setDraftJdk] = useState("");
  const [writeVersionFile, setWriteVersionFile] = useState(false);
  const [removeVersionFile, setRemoveVersionFile] = useState(false);
  const [loading, setLoading] = useState(true);
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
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

  const draftRecommended = matchingJdk(config, draft?.recommended_major ?? null);
  return <div>
    <header className="page-header"><div><p className="eyebrow">PROJECT ENVIRONMENTS</p><h1>项目环境</h1><p>识别 Maven / Gradle 声明，让不同目录自动使用正确的 JDK。</p></div><div className="flex gap-2"><Button variant="outline" size="icon" aria-label="刷新项目列表" disabled={disabled || loading} onClick={() => void refresh()}><RefreshCw className={loading ? "animate-spin" : ""} /></Button><Button disabled={disabled} onClick={() => void addProject()}><FolderPlus />添加项目</Button></div></header>
    {error && <div role="alert" className="panel mb-4 border-destructive/30"><p className="break-words text-sm text-destructive">{error}</p><Button className="mt-3" variant="outline" disabled={loading} onClick={() => void refresh()}>重试</Button></div>}
    {draft && <section className="panel mb-5 space-y-4" aria-label="添加项目绑定">
      <div><p className="eyebrow">NEW PROJECT</p><h2 className="mt-1 break-all">{draft.name}</h2><p className="mt-1 break-all text-xs text-muted-foreground">{draft.path}</p></div>
      <div className="flex flex-wrap items-center gap-2 text-xs"><span className="badge">{buildLabels[draft.build_system]}</span>{draft.recommended_major !== null ? <span>推荐 Java {draft.recommended_major} · {draft.recommendation_source}</span> : <span className="text-muted-foreground">未发现 Java 版本声明，可手动选择。</span>}</div>
      {draft.recommended_major !== null && !draftRecommended && <div className="rounded-lg border border-border bg-muted/40 p-3 text-sm"><p>本机尚无 Java {draft.recommended_major}。</p><Button className="mt-3" variant="outline" onClick={() => openDownload(draft.recommended_major!)}><Download />前往下载中心</Button></div>}
      <div className="flex flex-col gap-3 sm:flex-row sm:items-end"><label className="min-w-0 flex-1 text-xs text-muted-foreground">绑定 JDK<select aria-label="新项目 JDK" className="field mt-1 w-full" value={draftJdk} disabled={disabled || !config?.jdks.length} onChange={(event) => setDraftJdk(event.target.value)}>{!config?.jdks.length && <option value="">请先安装或导入 JDK</option>}{config?.jdks.map((jdk) => <option key={jdk.id} value={jdk.id}>{jdk.version} · {jdk.vendor} · {jdk.path}</option>)}</select></label><Button disabled={disabled || !draftJdk} onClick={() => void bind(draft.path, draftJdk, writeVersionFile)}><Link2 />{pending === draft.path ? "正在绑定…" : "确认绑定"}</Button></div>
      <label className="flex items-start gap-2 text-xs text-muted-foreground"><input type="checkbox" checked={writeVersionFile} disabled={disabled || !!draft.existing_version_file} onChange={(event) => setWriteVersionFile(event.target.checked)} /><span>写入 `.java-version`（默认关闭，不修改 Git 工作区）{draft.existing_version_file && "；项目已有版本文件，将保留原文件"}</span></label>
    </section>}
    <div className="mb-3 flex items-center justify-between gap-3"><h2 className="text-sm font-medium">已绑定项目 <span className="text-muted-foreground">{items.length}</span></h2><label className="flex items-center gap-2 text-xs text-muted-foreground"><input type="checkbox" checked={removeVersionFile} onChange={(event) => setRemoveVersionFile(event.target.checked)} />解绑时清理匹配的 `.java-version`</label></div>
    {loading && <p role="status" className="panel text-sm text-muted-foreground">正在读取项目绑定…</p>}
    {!loading && items.length === 0 && !draft && <div className="panel py-12 text-center"><FolderPlus className="mx-auto size-7 text-muted-foreground" /><h2 className="mt-4">还没有项目绑定</h2><p className="hint mx-auto mt-2 max-w-md">添加一个 Maven 或 Gradle 项目。默认只修改 JDeck 配置，不会写入项目文件。</p><Button className="mt-5" disabled={disabled} onClick={() => void addProject()}>选择项目目录</Button></div>}
    <div className="space-y-3">{items.map((item) => {
      const recommended = item.inspection?.recommended_major ?? null;
      const recommendedJdk = matchingJdk(config, recommended);
      return <article className="panel" key={item.binding.path}>
        <div className="flex flex-col gap-4 xl:flex-row xl:items-start xl:justify-between"><div className="min-w-0"><div className="flex flex-wrap items-center gap-2"><h2 className="break-all">{item.inspection?.name ?? item.binding.path.split(/[\\/]/).at(-1)}</h2><span className="badge">{item.inspection ? buildLabels[item.inspection.build_system] : "目录不可用"}</span><span className={`badge ${item.recommendation_status === "mismatch" || item.recommendation_status === "missing_jdk" || !item.directory_exists ? "text-destructive" : ""}`}>{statusLabel(item)}</span></div><p className="mt-2 break-all text-xs text-muted-foreground">{item.binding.path}</p><p className="mt-2 text-xs text-muted-foreground">{recommended !== null ? `构建文件推荐 Java ${recommended} · ${item.inspection?.recommendation_source}` : "未检测到构建版本声明"}{item.inspection?.existing_version_file && ` · 本地版本文件：${item.inspection.existing_version_file}`}</p></div><Button variant="ghost" size="icon" aria-label={`打开项目目录 ${item.binding.path}`} disabled={!item.directory_exists} onClick={() => void openDirectory(item.binding.path)}><FolderOpen /></Button></div>
        {recommended !== null && !recommendedJdk && <div className="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border bg-muted/40 p-3 text-xs"><span>缺少推荐的 Java {recommended}，下载后可一键对齐。</span><Button size="sm" variant="outline" onClick={() => openDownload(recommended)}><Download />下载 Java {recommended}</Button></div>}
        <div className="mt-4 flex flex-col gap-2 border-t border-border pt-4 sm:flex-row"><select aria-label={`${item.inspection?.name ?? item.binding.path} 的绑定 JDK`} className="field min-w-0 flex-1" value={item.binding.jdk_id} disabled={disabled || !item.directory_exists} onChange={(event) => void bind(item.binding.path, event.target.value)}>{!item.bound_jdk && <option value={item.binding.jdk_id}>缺失：{item.binding.jdk_id}</option>}{config?.jdks.map((jdk) => <option key={jdk.id} value={jdk.id}>{jdk.version} · {jdk.vendor}</option>)}</select><Button variant="outline" disabled={disabled || !recommendedJdk || item.bound_jdk?.major_version === recommended} onClick={() => recommendedJdk && void bind(item.binding.path, recommendedJdk.id)}><WandSparkles />对齐推荐</Button><Button variant="outline" disabled={disabled} onClick={() => void unbind(item.binding.path)}><Unlink />{pending === item.binding.path ? "处理中…" : "解除绑定"}</Button></div>
      </article>;
    })}</div>
  </div>;
}
