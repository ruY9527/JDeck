import { useState } from "react";
import { Gauge, LoaderCircle } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import type { MirrorPreset, MirrorProbeResult } from "@/lib/types";

interface Props {
  disabled?: boolean;
  onSelect: (preset: Exclude<MirrorPreset, "custom">) => void;
}

export function MirrorBenchmark({ disabled, onSelect }: Props) {
  const { t } = useI18n();
  const [running, setRunning] = useState(false);
  const [results, setResults] = useState<MirrorProbeResult[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function bench() {
    setRunning(true);
    setError(null);
    try { setResults(await api.benchMirrors()); }
    catch (cause) { setError(String(cause)); }
    finally { setRunning(false); }
  }

  return <div className="mt-4 space-y-3 rounded-xl border border-border bg-muted/30 p-3">
    <div className="flex flex-wrap items-center justify-between gap-2">
      <span className="text-xs text-muted-foreground">{t("mirror.bench.hint")}</span>
      <Button type="button" size="sm" variant="outline" disabled={running || disabled} onClick={() => void bench()}>
        {running ? <LoaderCircle className="animate-spin" /> : <Gauge />}{running ? t("mirror.bench.running") : t("mirror.bench.start")}
      </Button>
    </div>
    {error && <p role="alert" className="text-xs text-destructive">{error}</p>}
    {results && <div className="grid gap-2 sm:grid-cols-2">
      {results.map((item, index) => {
        const preset = item.preset === "custom" ? null : item.preset;
        const nameKey = preset ? (`maven.preset.${preset}.name` as MessageKey) : null;
        return <div key={item.preset} className="flex items-center justify-between gap-2 rounded-lg border border-border bg-background px-3 py-2 text-xs">
          <div className="min-w-0">
            <span className="font-medium">{nameKey ? t(nameKey) : item.preset}</span>
            <span className={`ml-2 ${item.reachable ? "text-emerald-600 dark:text-emerald-400" : "text-destructive"}`}>
              {item.reachable && item.latency_ms !== null ? `${item.latency_ms} ms` : t("mirror.bench.unreachable")}
            </span>
            {index === 0 && item.reachable && <span className="badge ml-2 text-emerald-600">{t("mirror.bench.fastest")}</span>}
          </div>
          {preset && item.reachable && <Button type="button" size="sm" variant="ghost" disabled={disabled} onClick={() => onSelect(preset)}>{t("mirror.bench.use")}</Button>}
        </div>;
      })}
    </div>}
  </div>;
}
