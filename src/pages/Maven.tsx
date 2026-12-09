import { useCallback, useEffect, useState } from "react";
import { ArchiveRestore, Check, Cloud, Database, FolderOpen, RefreshCw, ShieldCheck } from "lucide-react";
import { api } from "../lib/ipc";
import type { MavenBackup, MavenStatus, MirrorPreset } from "../lib/types";

const mirrors: { id: Exclude<MirrorPreset, "custom">; name: string; description: string }[] = [
  { id: "official", name: "Maven 中央仓库", description: "移除 JDeck 托管镜像，保留其他用户配置。" },
  { id: "aliyun", name: "阿里云", description: "maven.aliyun.com/repository/public" },
  { id: "tencent", name: "腾讯云", description: "mirrors.cloud.tencent.com/nexus/repository/maven-public" },
  { id: "huawei", name: "华为云", description: "repo.huaweicloud.com/repository/maven" },
];

function formatSize(bytes: number | null): string {
  if (bytes === null) return "未知";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KiB", "MiB", "GiB", "TiB"];
  let value = bytes / 1024;
  let unit = units[0];
  for (let index = 1; index < units.length && value >= 1024; index += 1) {
    value /= 1024;
    unit = units[index];
  }
  return `${value.toFixed(value >= 100 ? 0 : 1)} ${unit}`;
}

export default function Maven() {
  const [status, setStatus] = useState<MavenStatus | null>(null);
  const [backups, setBackups] = useState<MavenBackup[]>([]);
  const [repository, setRepository] = useState("");
  const [loading, setLoading] = useState(true);
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [next, saved] = await Promise.all([api.mavenStatus(), api.listMavenBackups()]);
      setStatus(next);
      setRepository(next.local_repository_text);
      setBackups(saved);
    } catch (cause) {
      setError(String(cause));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void refresh(); }, [refresh]);

  const update = async (key: string, preset: MirrorPreset | null, localRepository: string | null, message: string) => {
    if (pending) return;
    setPending(key);
    setError(null);
    setNotice(null);
    try {
      const next = await api.updateMavenSettings(preset, localRepository);
      setStatus(next);
      if (localRepository !== null) setRepository(next.local_repository_text);
      setBackups(await api.listMavenBackups());
      setNotice(message);
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const restore = async (backup: MavenBackup) => {
    if (pending || !window.confirm("恢复前会备份当前 settings.xml；仅在文件仍与备份后的状态一致时执行。继续吗？")) return;
    setPending(`restore:${backup.id}`);
    setError(null);
    setNotice(null);
    try {
      const next = await api.restoreMavenBackup(backup.id);
      setStatus(next);
      setRepository(next.local_repository_text);
      setBackups(await api.listMavenBackups());
      setNotice("已恢复备份前的 settings.xml 状态。");
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const browseRepository = async () => {
    try {
      const selected = await api.chooseDirectory();
      if (selected) setRepository(selected);
    } catch (cause) {
      setError(String(cause));
    }
  };

  const disabled = pending !== null;

  return (
    <div className="space-y-6">
      <header className="page-header">
        <div>
          <p className="eyebrow">MAVEN WORKSPACE</p>
          <h2 className="mt-2 text-2xl font-semibold tracking-tight text-foreground">Maven 镜像源管家</h2>
          <p className="mt-2 text-sm text-muted-foreground">只更新 JDeck 标记的 mirror 与 localRepository，保留 servers、profiles、proxies。</p>
        </div>
        <button className="btn-secondary" onClick={() => void refresh()} disabled={loading || disabled}>
          <RefreshCw size={16} className={loading ? "animate-spin" : ""} />刷新
        </button>
      </header>

      {error && <div className="rounded-xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700" role="alert">{error}</div>}
      {notice && <div className="rounded-xl border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm text-emerald-700" role="status">{notice}</div>}
      {loading && !status && <section className="panel p-8 text-center text-sm text-muted-foreground">正在读取 Maven 配置与本地仓库…</section>}

      {status && <>
        <section className="panel p-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div>
              <h3 className="flex items-center gap-2 font-medium text-foreground"><Cloud size={17} />镜像源</h3>
              <p className="mt-1 text-xs text-muted-foreground">{status.settings_exists ? "已读取" : "尚未创建"} · {status.settings_path}</p>
            </div>
            {status.preset === "custom" && <span className="badge badge-amber">检测到自定义 central 镜像</span>}
          </div>
          <div className="mt-4 grid gap-3 md:grid-cols-2">
            {mirrors.map((mirror) => <button
              key={mirror.id}
              className={`rounded-xl border p-4 text-left transition ${status.preset === mirror.id ? "border-foreground bg-muted" : "border-border hover:border-muted-foreground"}`}
              onClick={() => void update(`mirror:${mirror.id}`, mirror.id, null, `已切换为${mirror.name}。`)}
              disabled={disabled}
              aria-pressed={status.preset === mirror.id}
            >
              <span className="flex items-center justify-between font-medium text-foreground">{mirror.name}{status.preset === mirror.id && <Check size={16} />}</span>
              <span className="mt-2 block break-all text-xs leading-5 text-muted-foreground">{mirror.description}</span>
            </button>)}
          </div>
          <div className="mt-4 space-y-2">
            <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">当前 mirrors</p>
            {status.mirrors.length === 0 ? <p className="text-sm text-muted-foreground">未配置镜像，Maven 使用官方中央仓库。</p> : status.mirrors.map((mirror, index) => (
              <div key={`${mirror.id}:${index}`} className="rounded-lg bg-muted px-3 py-2 text-xs">
                <span className="font-medium text-foreground">{mirror.name || mirror.id}</span>
                {mirror.managed && <span className="ml-2 text-emerald-700">JDeck 托管</span>}
                <span className="ml-2 text-muted-foreground">mirrorOf={mirror.mirror_of || "未设置"}</span>
                <p className="mt-1 break-all text-muted-foreground">{mirror.url || "未设置 URL"}</p>
              </div>
            ))}
          </div>
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><Database size={17} />本地仓库</h3>
          <div className="mt-4 flex flex-col gap-2 sm:flex-row">
            <label className="sr-only" htmlFor="maven-repository">本地仓库绝对路径</label>
            <input id="maven-repository" className="field flex-1" value={repository} onChange={(event) => setRepository(event.target.value)} disabled={disabled} />
            <button className="btn-secondary" onClick={() => void browseRepository()} disabled={disabled}><FolderOpen size={16} />选择</button>
            <button className="btn-primary" onClick={() => void update("repository", null, repository, "已更新 Maven 本地仓库路径。")} disabled={disabled || !repository.trim()}>保存路径</button>
          </div>
          <p className="mt-3 text-sm text-foreground">实际路径：{status.local_repository}</p>
          <p className="mt-1 text-sm text-foreground">仓库体积：{formatSize(status.local_repository_size)}</p>
          {status.local_repository_error && <p className="mt-2 text-xs text-amber-700">{status.local_repository_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ShieldCheck size={17} />本机 Maven</h3>
          {status.mvn_path ? <div className="mt-3 text-sm text-foreground"><p>{status.mvn_version}</p><p className="mt-1 break-all text-xs text-muted-foreground">{status.mvn_path}</p></div> : <p className="mt-3 text-sm text-amber-700">{status.mvn_error}</p>}
          {status.mvn_path && status.mvn_error && <p className="mt-2 text-xs text-amber-700">{status.mvn_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ArchiveRestore size={17} />配置备份</h3>
          <p className="mt-1 text-xs text-muted-foreground">采用 compare-before-restore；检测到你后续修改时会保留当前文件并停止恢复。</p>
          <div className="mt-4 space-y-2">
            {backups.length === 0 ? <p className="text-sm text-muted-foreground">暂无 Maven 配置备份。</p> : backups.map((backup) => (
              <div key={backup.id} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
                <div><p className="font-mono text-xs text-foreground">maven-settings-{backup.id}</p><p className="mt-1 text-xs text-muted-foreground">{backup.original_exists ? "可恢复原文件" : "可恢复为原先无 settings.xml"}</p></div>
                <button className="btn-secondary" onClick={() => void restore(backup)} disabled={disabled}>恢复此备份</button>
              </div>
            ))}
          </div>
        </section>
      </>}
    </div>
  );
}
