import { useRef, useState, type MouseEvent, type ReactNode } from "react";
import { Boxes, Check, Gauge, Layers, Lock, PackageOpen, ShieldCheck, Terminal, Zap } from "lucide-react";
import type { TFunction } from "../i18n/index.ts";
import SectionHeading from "./SectionHeading.tsx";

/** Glass card with a mouse-tracked radial spotlight on the border and surface. */
function Spotlight({
  children,
  revealDelay = 0,
  className = "",
}: {
  children: ReactNode;
  revealDelay?: number;
  className?: string;
}) {
  const ref = useRef<HTMLDivElement | null>(null);
  const rectRef = useRef<DOMRect | null>(null);

  const handleEnter = () => {
    rectRef.current = ref.current?.getBoundingClientRect() ?? null;
  };

  const handleMove = (event: MouseEvent<HTMLDivElement>) => {
    const el = ref.current;
    if (!el) return;
    const rect = rectRef.current ?? el.getBoundingClientRect();
    el.style.setProperty("--mx", `${event.clientX - rect.left}px`);
    el.style.setProperty("--my", `${event.clientY - rect.top}px`);
  };

  return (
    <div
      ref={ref}
      onMouseEnter={handleEnter}
      onMouseMove={handleMove}
      data-reveal
      style={revealDelay ? { transitionDelay: `${revealDelay}ms` } : undefined}
      className={`spotlight overflow-hidden rounded-2xl ${className}`}
    >
      {children}
    </div>
  );
}

function Card({
  icon,
  title,
  desc,
  revealDelay,
  className = "",
  children,
}: {
  icon: ReactNode;
  title: string;
  desc: string;
  revealDelay: number;
  className?: string;
  children: ReactNode;
}) {
  return (
    <Spotlight revealDelay={revealDelay} className={`flex flex-col ${className}`}>
      <div className="flex h-full flex-col p-5 sm:p-6">
        <div className="flex items-center gap-2.5">
          <span className="grid h-8 w-8 shrink-0 place-items-center rounded-lg border border-line bg-accent-soft text-accent">
            {icon}
          </span>
          <h3 className="text-[14px] font-semibold leading-snug tracking-tight text-ink sm:text-[15px]">{title}</h3>
        </div>
        <p className="mt-2.5 text-[12.5px] leading-relaxed text-muted">{desc}</p>
        <div className="mt-4 flex-1">{children}</div>
      </div>
    </Spotlight>
  );
}

function Chip({ children }: { children: ReactNode }) {
  return (
    <span className="rounded-md border border-line bg-surface px-1.5 py-0.5 font-mono text-[9.5px] leading-tight text-muted">
      {children}
    </span>
  );
}

function ShimFlow({ t }: { t: TFunction }) {
  return (
    <div className="rounded-xl border border-line bg-surface p-3">
      <div className="flex items-center gap-1.5">
        <span className="shrink-0 rounded-md border border-line bg-canvas px-2 py-1 font-mono text-[9.5px] text-body">
          {t("bento.card1.terminal")}
        </span>
        <span className="beam h-px flex-1 bg-gradient-to-r from-transparent via-accent/60 to-transparent" />
        <span className="shrink-0 rounded-md border border-accent/40 bg-accent-soft px-2 py-1 font-mono text-[9.5px] text-accent">
          {t("bento.card1.shim")}
        </span>
        <span
          className="beam h-px flex-1 bg-gradient-to-r from-transparent via-accent/60 to-transparent"
          style={{ animationDelay: "1.2s" }}
        />
        <span className="shrink-0 rounded-md border border-java/35 bg-java/10 px-2 py-1 font-mono text-[9.5px] text-java">
          {t("bento.card1.target")}
        </span>
      </div>
      <div className="mt-3 flex flex-wrap items-center gap-x-2 gap-y-1 font-mono text-[9.5px] text-faint">
        <span>argv</span>
        <span className="text-line-strong">/</span>
        <span>stdio</span>
        <span className="text-line-strong">/</span>
        <span>exit code</span>
        <span className="text-line-strong">/</span>
        <span>JAVA_HOME</span>
        <span className="ml-auto rounded border border-line px-1.5 py-0.5 text-[9px] text-ok">
          {t("bento.card1.metric")}
        </span>
      </div>
    </div>
  );
}

function ProjectTree({ t }: { t: TFunction }) {
  return (
    <div className="rounded-xl border border-line bg-surface p-3 font-mono text-[10.5px] leading-relaxed">
      <div className="text-muted">legacy-erp/</div>
      <div className="flex items-center gap-1 pl-3 text-body">
        <span className="text-faint">├─</span>
        <span>pom.xml</span>
        <span className="ml-auto text-[9.5px] text-faint">&lt;release&gt;8&lt;/release&gt;</span>
      </div>
      <div className="flex items-center gap-1 pl-3 text-body">
        <span className="text-faint">└─</span>
        <span>.java-version</span>
        <span className="ml-auto text-[9.5px] text-faint">8</span>
      </div>
      <div className="mt-2.5 flex flex-wrap items-center gap-1.5 border-t border-line pt-2.5">
        <span className="rounded-md bg-accent-soft px-1.5 py-0.5 text-[9.5px] text-accent">
          {t("bento.card2.recommend", { major: 8 })}
        </span>
        <span className="inline-flex items-center gap-1 rounded-md border border-ok/30 bg-ok/10 px-1.5 py-0.5 text-[9.5px] text-ok">
          <Check className="h-2.5 w-2.5" aria-hidden="true" />
          {t("bento.card2.aligned")}
        </span>
        <span className="ml-auto font-mono text-[9px] text-faint">{t("bento.card2.bound")}</span>
      </div>
    </div>
  );
}

function JdkStore({ t }: { t: TFunction }) {
  const vendors = ["Temurin", "GraalVM", "Corretto", "Zulu", "Microsoft", "Liberica"];
  return (
    <div className="rounded-xl border border-line bg-surface p-3">
      <div className="flex flex-wrap gap-1">
        {vendors.map((vendor) => (
          <span
            key={vendor}
            className="rounded-md border border-line bg-canvas px-1.5 py-0.5 font-mono text-[9px] text-muted"
          >
            {vendor}
          </span>
        ))}
      </div>
      <div className="mt-3">
        <div className="flex items-center justify-between font-mono text-[9.5px] text-muted">
          <span className="truncate">{t("bento.card3.downloading")}</span>
          <span className="ml-2 shrink-0 tabular-nums text-faint">68%</span>
        </div>
        <div className="mt-1.5 h-1.5 overflow-hidden rounded-full bg-line">
          <div className="h-full w-[68%] rounded-full bg-gradient-to-r from-accent to-aqua" />
        </div>
      </div>
      <div className="mt-2.5 inline-flex items-center gap-1 rounded-md border border-ok/30 bg-ok/10 px-1.5 py-0.5 font-mono text-[9px] text-ok">
        <ShieldCheck className="h-2.5 w-2.5" aria-hidden="true" />
        {t("bento.card3.verified")}
      </div>
    </div>
  );
}

function TerminalWiring({ t }: { t: TFunction }) {
  return (
    <div className="rounded-xl border border-line bg-surface p-3">
      <div className="flex flex-wrap gap-1.5">
        <Chip>CMD</Chip>
        <Chip>PowerShell 5.1</Chip>
        <Chip>PowerShell 7+</Chip>
        <span className="ml-auto inline-flex items-center gap-1 font-mono text-[9px] text-faint">
          <Lock className="h-2.5 w-2.5" aria-hidden="true" />
          HKCU only
        </span>
      </div>
      <div className="mt-2.5 space-y-1 font-mono text-[9.5px] leading-relaxed">
        <div className="flex items-center gap-1.5 text-body">
          <span className="text-faint">›</span>
          <span className="truncate">AutoRun → jdeck-init.cmd</span>
        </div>
        <div className="flex items-center gap-1.5 text-body">
          <span className="text-faint">›</span>
          <span className="truncate">Profile → # &gt;&gt;&gt; jdeck begin &gt;&gt;&gt;</span>
        </div>
      </div>
      <div className="mt-2.5 flex flex-wrap gap-1.5 border-t border-line pt-2.5 font-mono text-[9px]">
        <span className="rounded border border-line px-1.5 py-0.5 text-muted">{t("bento.card4.autorun")}</span>
        <span className="rounded border border-line px-1.5 py-0.5 text-muted">{t("bento.card4.backup")}</span>
        <span className="rounded border border-line px-1.5 py-0.5 text-muted">{t("bento.card4.rollback")}</span>
      </div>
    </div>
  );
}

const MIRRORS = [
  { id: "aliyun", url: "maven.aliyun.com" },
  { id: "tencent", url: "mirrors.cloud.tencent.com" },
  { id: "huawei", url: "repo.huaweicloud.com" },
  { id: "official", url: "repo.maven.apache.org" },
] as const;

function MirrorButler({ t }: { t: TFunction }) {
  const [active, setActive] = useState<(typeof MIRRORS)[number]["id"]>("aliyun");
  const current = MIRRORS.find((mirror) => mirror.id === active) ?? MIRRORS[0];

  return (
    <div className="rounded-xl border border-line bg-surface p-3">
      <div className="flex flex-wrap gap-1">
        {MIRRORS.map((mirror) => (
          <button
            key={mirror.id}
            type="button"
            onClick={() => setActive(mirror.id)}
            aria-pressed={active === mirror.id}
            className={`rounded-md border px-2 py-1 font-mono text-[9.5px] transition-colors ${
              active === mirror.id
                ? "border-accent/45 bg-accent-soft text-accent"
                : "border-line bg-canvas text-muted hover:text-ink"
            }`}
          >
            {t(`bento.card5.${mirror.id}`)}
          </button>
        ))}
      </div>
      <div className="mt-2.5 overflow-hidden rounded-lg border border-line bg-canvas px-2.5 py-2 font-mono text-[9.5px] leading-relaxed">
        <div className="truncate text-faint">&lt;mirror&gt;</div>
        <div className="truncate pl-2 text-body">
          &lt;url&gt;https://{current.url}/repository/maven-public/&lt;/url&gt;
        </div>
        <div className="truncate text-faint">&lt;/mirror&gt;</div>
      </div>
      <div className="mt-2 flex items-center gap-1.5 font-mono text-[9px] text-ok">
        <Check className="h-2.5 w-2.5" aria-hidden="true" />
        <span className="truncate">{t("bento.card5.applied")}</span>
      </div>
    </div>
  );
}

function DoctorRing({ t }: { t: TFunction }) {
  return (
    <div className="flex items-center gap-3 rounded-xl border border-line bg-surface p-3">
      <div className="relative h-[68px] w-[68px] shrink-0">
        <svg viewBox="0 0 100 100" className="h-full w-full" aria-hidden="true">
          <defs>
            <linearGradient id="doctor-ring" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0" stopColor="#818cf8" />
              <stop offset="1" stopColor="#22d3ee" />
            </linearGradient>
          </defs>
          <circle cx="50" cy="50" r="42" fill="none" stroke="var(--c-line)" strokeWidth="7" />
          <circle
            cx="50"
            cy="50"
            r="42"
            fill="none"
            stroke="url(#doctor-ring)"
            strokeWidth="7"
            strokeLinecap="round"
            strokeDasharray="264"
            strokeDashoffset="4"
            transform="rotate(-90 50 50)"
          />
        </svg>
        <div className="absolute inset-0 grid place-items-center">
          <span className="font-mono text-[16px] font-semibold tabular-nums text-ink">100</span>
        </div>
      </div>
      <div className="min-w-0 flex-1">
        <div className="text-[10px] uppercase tracking-[0.14em] text-faint">{t("bento.card6.score")}</div>
        <div className="mt-0.5 truncate text-[11px] text-muted">11 {t("bento.card6.checks")}</div>
        <div className="mt-2 flex flex-wrap gap-1">
          <Chip>{t("bento.card6.cmd1")}</Chip>
          <Chip>{t("bento.card6.cmd4")}</Chip>
        </div>
      </div>
    </div>
  );
}

export default function BentoFeatures({ t }: { t: TFunction }) {
  return (
    <section id="features" className="relative mx-auto mt-24 w-full max-w-7xl px-4 sm:mt-28 sm:px-6 lg:px-8">
      <SectionHeading eyebrow={t("bento.eyebrow")} title={t("bento.title")} subtitle={t("bento.subtitle")} />

      <div className="mt-10 grid gap-3.5 sm:gap-4 lg:grid-cols-12">
        <Card
          icon={<Zap className="h-4 w-4" />}
          title={t("bento.card1.title")}
          desc={t("bento.card1.desc")}
          revealDelay={0}
          className="lg:col-span-7"
        >
          <ShimFlow t={t} />
        </Card>

        <Card
          icon={<Layers className="h-4 w-4" />}
          title={t("bento.card2.title")}
          desc={t("bento.card2.desc")}
          revealDelay={60}
          className="lg:col-span-5"
        >
          <ProjectTree t={t} />
        </Card>

        <Card
          icon={<PackageOpen className="h-4 w-4" />}
          title={t("bento.card3.title")}
          desc={t("bento.card3.desc")}
          revealDelay={0}
          className="lg:col-span-5"
        >
          <JdkStore t={t} />
        </Card>

        <Card
          icon={<Terminal className="h-4 w-4" />}
          title={t("bento.card4.title")}
          desc={t("bento.card4.desc")}
          revealDelay={60}
          className="lg:col-span-7"
        >
          <TerminalWiring t={t} />
        </Card>

        <Card
          icon={<Boxes className="h-4 w-4" />}
          title={t("bento.card5.title")}
          desc={t("bento.card5.desc")}
          revealDelay={0}
          className="lg:col-span-6"
        >
          <MirrorButler t={t} />
        </Card>

        <Card
          icon={<Gauge className="h-4 w-4" />}
          title={t("bento.card6.title")}
          desc={t("bento.card6.desc")}
          revealDelay={60}
          className="lg:col-span-6"
        >
          <DoctorRing t={t} />
        </Card>
      </div>
    </section>
  );
}
