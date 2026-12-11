import { useCallback, useEffect, useState } from "react";
import { ArchiveRestore, Check, Cloud, Database, Gauge, RefreshCw, ShieldCheck, TriangleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import type { GradleBackup, GradleStatus, MirrorPreset } from "@/lib/types";

const presets: { id: Exclude<MirrorPreset, "custom">; name: MessageKey; description: MessageKey }[] = [
  { id: "official", name: "maven.preset.official.name", description: "gradle.preset.official.description" },
  { id: "aliyun", name: "maven.preset.aliyun.name", description: "gradle.preset.aliyun.description" },
  { id: "tencent", name: "maven.preset.tencent.name", description: "gradle.preset.tencent.description" },
  { id: "huawei", name: "maven.preset.huawei.name", description: "gradle.preset.huawei.description" },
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

/** Gradle half of the Build tools page. */
export function GradlePanel() {
  const { t } = useI18n();
  const [status, setStatus] = useState<GradleStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [pending, setPending] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      setStatus(await api.gradleStatus());
    } catch (cause) {
      setError(String(cause));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void refresh(); }, [refresh]);

  const apply = async (preset: Exclude<MirrorPreset, "custom">, name: MessageKey) => {
    if (pending) return;
    setPending(`preset:${preset}`);
    setError(null);
    setNotice(null);
    try {
      setStatus(await api.applyGradleMirror(preset));
      setNotice(t("gradle.notice.switched", { name: t(name) }));
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const restore = async (backup: GradleBackup) => {
    if (pending || !window.confirm(t("gradle.backup.confirm"))) return;
    setPending(`restore:${backup.id}`);
    setError(null);
    setNotice(null);
    try {
      setStatus(await api.restoreGradleBackup(backup.id));
      setNotice(t("gradle.notice.restored"));
    } catch (cause) {
      setError(String(cause));
    } finally {
      setPending(null);
    }
  };

  const disabled = pending !== null;

  return (
    <div className="space-y-6">
      <div className="flex items-start justify-between gap-4">
        <div>
          <p className="eyebrow">{t("gradle.eyebrow")}</p>
          <h2 className="mt-2 text-2xl font-semibold tracking-tight text-foreground">{t("gradle.title")}</h2>
          <p className="mt-2 text-sm text-muted-foreground">{t("gradle.subtitle")}</p>
        </div>
        <Button variant="outline" onClick={() => void refresh()} disabled={loading || disabled}>
          <RefreshCw className={loading ? "animate-spin" : ""} />{t("common.refresh")}
        </Button>
      </div>

      {error && <div className="rounded-xl border border-destructive/30 bg-destructive/5 px-4 py-3 text-sm text-destructive" role="alert">{error}</div>}
      {notice && <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/5 px-4 py-3 text-sm text-emerald-700 dark:text-emerald-400" role="status">{notice}</div>}
      {loading && !status && <section className="panel p-8 text-center text-sm text-muted-foreground">{t("gradle.loading")}</section>}

      {status && <>
        {status.preset === "custom" && <div className="flex gap-3 rounded-xl border border-amber-500/40 bg-amber-500/10 p-4 text-sm leading-6 text-amber-700 dark:text-amber-300">
          <TriangleAlert className="mt-0.5 size-4 shrink-0" />
          <span>{status.script_owned ? t("gradle.script.edited") : t("gradle.script.unmanaged")}</span>
        </div>}

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><Gauge size={17} />{t("gradle.home.title")}</h3>
          <p className="mt-2 break-all font-mono text-xs text-muted-foreground">{status.gradle_home}</p>
          <p className="mt-1 text-xs text-muted-foreground">{status.home_source === "environment" ? t("gradle.home.sourceEnv") : t("gradle.home.sourceDefault")}</p>
          <div className="mt-4 border-t border-border pt-3">
            <p className="flex flex-wrap items-center gap-2 text-sm text-foreground">
              {t("gradle.script.title")}
              <span className="badge">{status.script_exists ? t("gradle.script.exists") : t("gradle.script.absent")}</span>
              {status.script_exists && <span className={`badge ${status.script_owned ? "bg-emerald-500/15 text-emerald-600" : "text-destructive"}`}>{status.script_owned ? t("gradle.script.managed") : t("gradle.script.unmanaged")}</span>}
            </p>
            <p className="mt-1 break-all font-mono text-xs text-muted-foreground">{status.init_script}</p>
          </div>
        </section>

        <section className="panel p-5">
          <div className="flex flex-wrap items-start justify-between gap-4">
            <h3 className="flex items-center gap-2 font-medium text-foreground"><Cloud size={17} />{t("gradle.preset.title")}</h3>
            {status.preset === "custom" && <span className="badge">{t("gradle.customBadge")}</span>}
          </div>
          <div className="mt-4 grid gap-3 md:grid-cols-2">
            {presets.map((preset) => <button
              key={preset.id}
              className={`rounded-xl border p-4 text-left transition ${status.preset === preset.id ? "border-primary bg-primary/5" : "border-border hover:border-muted-foreground"}`}
              onClick={() => void apply(preset.id, preset.name)}
              disabled={disabled || status.preset === "custom"}
              aria-pressed={status.preset === preset.id}
            >
              <span className="flex items-center justify-between font-medium text-foreground">{t(preset.name)}{status.preset === preset.id && <Check size={16} />}</span>
              <span className="mt-2 block break-all text-xs leading-5 text-muted-foreground">{t(preset.description)}</span>
            </button>)}
          </div>
          <div className="mt-4 space-y-2">
            <p className="text-xs font-medium uppercase tracking-wider text-muted-foreground">{t("gradle.preset.current")}</p>
            {status.repositories.length === 0
              ? <p className="text-sm text-muted-foreground">{t("maven.mirror.empty")}</p>
              : <div className="rounded-lg bg-muted px-3 py-2 text-xs"><p className="break-all text-muted-foreground">{t("gradle.repositories", { value: status.repositories.join(" · ") })}</p></div>}
          </div>
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><Database size={17} />{t("gradle.caches.title")}</h3>
          <p className="mt-2 break-all font-mono text-xs text-muted-foreground">{status.caches_dir}</p>
          <p className="mt-2 text-sm text-foreground">{status.caches_size === null ? t("gradle.caches.missing") : t("gradle.caches.size", { size: formatSize(status.caches_size, t("common.unknown")) })}</p>
          {status.caches_error && <p className="mt-2 text-xs text-amber-700">{status.caches_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ShieldCheck size={17} />{t("gradle.cli.title")}</h3>
          {status.gradle_path
            ? <div className="mt-3 text-sm text-foreground"><p>{status.gradle_version ?? t("common.unknown")}</p><p className="mt-1 break-all text-xs text-muted-foreground">{status.gradle_path}</p></div>
            : <p className="mt-3 text-sm text-muted-foreground">{t("gradle.cli.missing")}</p>}
          {status.gradle_error && <p className="mt-2 text-xs text-amber-700">{status.gradle_error}</p>}
        </section>

        <section className="panel p-5">
          <h3 className="flex items-center gap-2 font-medium text-foreground"><ArchiveRestore size={17} />{t("gradle.backup.title")}</h3>
          <p className="mt-1 text-xs text-muted-foreground">{t("gradle.backup.hint")}</p>
          <div className="mt-4 space-y-2">
            {status.backups.length === 0 ? <p className="text-sm text-muted-foreground">{t("gradle.backup.empty")}</p> : status.backups.map((backup) => (
              <div key={backup.id} className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-border px-3 py-2">
                <div><p className="font-mono text-xs text-foreground">gradle-init-{backup.id}</p><p className="mt-1 text-xs text-muted-foreground">{backup.original_exists ? t("gradle.backup.restorable") : t("gradle.backup.absent")}</p></div>
                <Button variant="outline" onClick={() => void restore(backup)} disabled={disabled}>{t("gradle.backup.restore")}</Button>
              </div>
            ))}
          </div>
        </section>
      </>}
    </div>
  );
}
