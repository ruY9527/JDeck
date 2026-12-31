import { useEffect, useState } from "react";
import { Boxes } from "lucide-react";
import { useI18n, type MessageKey } from "@/i18n";
import { api } from "@/lib/ipc";
import type { MirrorPreset } from "@/lib/types";
import { MavenPanel } from "@/pages/Maven";
import { GradlePanel } from "@/pages/Gradle";

type Tab = "maven" | "gradle";

/**
 * One page, two build tools: the sidebar stays at six entries while Maven and
 * Gradle each keep their own mirror manager, status and backup list.
 */
export function BuildTools() {
  const { t } = useI18n();
  const [tab, setTab] = useState<Tab>("maven");
  const [mavenPreset, setMavenPreset] = useState<MirrorPreset | null>(null);
  const [gradlePreset, setGradlePreset] = useState<MirrorPreset | null>(null);
  useEffect(() => {
    let closed = false;
    void api.mavenStatus().then((s) => { if (!closed) setMavenPreset(s.preset); }).catch(() => undefined);
    void api.gradleStatus().then((s) => { if (!closed) setGradlePreset(s.preset); }).catch(() => undefined);
    return () => { closed = true; };
  }, [tab]);
  const tabs: { id: Tab; label: string; preset: MirrorPreset | null }[] = [
    { id: "maven", label: t("buildTools.tab.maven"), preset: mavenPreset },
    { id: "gradle", label: t("buildTools.tab.gradle"), preset: gradlePreset },
  ];
  return <div>
    <header className="page-header">
      <div>
        <p className="eyebrow">{t("buildTools.eyebrow")}</p>
        <h1>{t("buildTools.title")}</h1>
        <p>{t("buildTools.subtitle")}</p>
      </div>
      <div role="tablist" aria-label={t("buildTools.title")} className="flex gap-1 rounded-xl border border-border bg-card p-1">
        {tabs.map((item) => <button
          key={item.id}
          role="tab"
          id={`buildtools-tab-${item.id}`}
          aria-selected={tab === item.id}
          aria-controls={`buildtools-panel-${item.id}`}
          onClick={() => setTab(item.id)}
          className={`flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs ${tab === item.id ? "bg-primary text-primary-foreground" : "text-muted-foreground hover:bg-muted"}`}
        >
          <Boxes className="size-3.5" />{item.label}
          {item.preset && <span className={`ml-1 rounded px-1.5 py-0.5 text-[10px] ${tab === item.id ? "bg-primary-foreground/20 text-primary-foreground" : "bg-muted text-muted-foreground"}`}>{t(`maven.preset.${item.preset}.name` as MessageKey)}</span>}
        </button>)}
      </div>
    </header>
    <div role="tabpanel" id={`buildtools-panel-${tab}`} aria-labelledby={`buildtools-tab-${tab}`}>
      {tab === "maven" ? <MavenPanel /> : <GradlePanel />}
    </div>
  </div>;
}
