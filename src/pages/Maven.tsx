import { useCallback, useEffect, useState } from "react";
import { ArchiveRestore, Check, Cloud, Database, FolderOpen, RefreshCw, ShieldCheck } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import type { MavenBackup, MavenStatus, MirrorPreset } from "@/lib/types";

const presets: { id: Exclude<MirrorPreset, "custom">; name: MessageKey; description: MessageKey }[] = [
  { id: "official", name: "maven.preset.official.name", description: "maven.preset.official.description" },
  { id: "aliyun", name: "maven.preset.aliyun.name", description: "maven.preset.aliyun.description" },
  { id: "tencent", name: "maven.preset.tencent.name", description: "maven.preset.tencent.description" },
  { id: "huawei", name: "maven.preset.huawei.name", description: "maven.preset.huawei.description" },
];

function formatSize(bytes: number | null, unknown: string): string {
  if (bytes === null) return unknown;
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

/** Maven half of the Build tools page. */
export function MavenPanel() {
  const { t } = useI18n();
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
    if (pending || !window.confirm(t("maven.backup.confirm"))) return;
    setPending(`restore:${backup.id}`);
    setError(null);
    setNotice(null);
    try {
      const next = await api.restoreMavenBackup(backup.id);
      setStatus(next);
      setRepository(next.local_repository_text);
      setBackups(await api.listMavenBackups());
      setNotice(t("maven.notice.restored"));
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
      <div className="flex items-start justify-between gap-4">
        <div>
          <p className="eyebrow">{t("maven.eyebrow")}</p>
          <h2 className="mt-2 text-2xl font-semibold tracking-tight text-foreground">{t("maven.title")}</h2>
          <p className="mt-2 text-sm text-muted-foreground">{t("maven.subtitle")}</p>
        </div>
        <Button variant="outline" onClick={() => void refresh()} disabled={loading || disabled}>
          <RefreshCw className={loading ? "animate-spin" : ""} />{t("common.refresh")}
        </Button>
      </div>

      {error && <div className="rounded-xl border border-destructive/30 bg-destructive/5 px-4 py-3 text-sm text-destructive" role="alert">{error}</div>}
      {notice && <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/5 px-4 py-3 text-sm text-emerald-700 dark:text-emerald-400" role="status">{notice}</div>}
      {loading && !status && <section className="panel p-8 text-center text-sm text-muted-foreground">{t("maven.loading")}</section>}

      {status && <>
        <section className="panel p-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <div>
              <h3 className="flex items-center gap-2 font-medium text-foreground"><Cloud size={17} />{t("maven.mirror.title")}</h3>
              <p className="mt-1 text-xs text-muted-foreground">{status.settings_exists ? t("maven.mirror.exists") : t("maven.mirror.absent")} · {status.settings_path}</p>
            </div>
            {status.preset === "custom" && <span className="badge">{t("maven.mirror.customBadge")}</span>}
          </div>
          <div className="mt-4 grid gap-3 md:grid-cols-2">
            {presets.map((preset) => <button
              key={preset.id}
              className={`rounded-xl border p-4 text-left transition ${status.preset === preset.id ? "border-primary bg-primary/5" : "border-border hover:border-muted-foreground"}`}
              onClick={() => void update(`mirror:${preset.id}`, preset.id, null, t("maven.notice.switched", { name: t(preset.name) }))}
              disabled={disabled}
              aria-pressed={status.preset === preset.id}
            >
              <span className="flex items-center justify-between font-medium text-foreground">{t(preset.name)}{status.preset === preset.id && <Check size={16} />}</span>
              <span className="mt-2 block break-all text-xs leading-5 text-muted-foreground">{t(preset.description)}</span>
            </button>)}
          </div>
          <div className="mt-4 space-y-2">
            <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">{t("maven.mirror.current")}</p>
            {status.mirrors.length === 0 ? <p className="text-sm text-muted-foreground">{t("maven.mirror.empty")}</p> : status.mirrors.map((mirror, index) => (
              <div key={`${mirror.id}:${index}`} className="rounded-lg bg-muted px-3 py-2 text-xs">
                <span className="font-medium text-foreground">{mirror.name || mirror.id}</span>
                {mirror.managed && <span className="ml-2 text-emerald-700">{t("maven.mirror.managed")}</span>}
                <span className="ml-2 text-muted-foreground">{t("maven.mirror.mirrorOf", { value: mirror.mirror_of || t("maven.mirror.mirrorOfEmpty") })}</span>
                <p className="mt-1 break-all text-muted-foreground">{mirror.url || t("maven.mirror.noUrl")}</p>
              </div>
            ))}
          </div>
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><Database size={17} />{t("maven.repository.title")}</h3>
          <div className="mt-4 flex flex-col gap-2 sm:flex-row">
            <label className="sr-only" htmlFor="maven-repository">{t("maven.repository.aria")}</label>
            <input id="maven-repository" className="field flex-1" value={repository} onChange={(event) => setRepository(event.target.value)} disabled={disabled} />
            <Button variant="outline" onClick={() => void browseRepository()} disabled={disabled}><FolderOpen size={16} />{t("maven.repository.choose")}</Button>
            <Button onClick={() => void update("repository", null, repository, t("maven.notice.repository"))} disabled={disabled || !repository.trim()}>{t("maven.repository.save")}</Button>
          </div>
          <p className="mt-3 text-sm text-foreground">{t("maven.repository.actual", { path: status.local_repository })}</p>
          <p className="mt-1 text-sm text-foreground">{t("maven.repository.size", { size: formatSize(status.local_repository_size, t("common.unknown")) })}</p>
          {status.local_repository_error && <p className="mt-2 text-xs text-amber-700">{status.local_repository_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ShieldCheck size={17} />{t("maven.cli.title")}</h3>
          {status.mvn_path ? <div className="mt-3 text-sm text-foreground"><p>{status.mvn_version}</p><p className="mt-1 break-all text-xs text-muted-foreground">{status.mvn_path}</p></div> : <p className="mt-3 text-sm text-amber-700">{status.mvn_error}</p>}
          {status.mvn_path && status.mvn_error && <p className="mt-2 text-xs text-amber-700">{status.mvn_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ArchiveRestore size={17} />{t("maven.backup.title")}</h3>
          <p className="mt-1 text-xs text-muted-foreground">{t("maven.backup.hint")}</p>
          <div className="mt-4 space-y-2">
            {backups.length === 0 ? <p className="text-sm text-muted-foreground">{t("maven.backup.empty")}</p> : backups.map((backup) => (
              <div key={backup.id} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
                <div><p className="font-mono text-xs text-foreground">maven-settings-{backup.id}</p><p className="mt-1 text-xs text-muted-foreground">{backup.original_exists ? t("maven.backup.restorable") : t("maven.backup.absent")}</p></div>
                <Button variant="outline" onClick={() => void restore(backup)} disabled={disabled}>{t("maven.backup.restore")}</Button>
              </div>
            ))}
          </div>
        </section>
      </>}
    </div>
  );
}
