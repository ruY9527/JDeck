import { CheckCircle2, MinusCircle, XCircle } from "lucide-react";
import type { TFunction } from "../i18n/index.ts";
import SectionHeading from "./SectionHeading.tsx";

type RowId = "windows" | "macos" | "restart" | "graphical" | "perproject" | "mirrors" | "size";
type ColId = "jdeck" | "manual" | "cli" | "panel";
type CellState = "yes" | "partial" | "no";

const ROWS: readonly RowId[] = ["windows", "macos", "restart", "graphical", "perproject", "mirrors", "size"];
const COLS: readonly ColId[] = ["jdeck", "manual", "cli", "panel"];

const STATES: Record<RowId, Record<ColId, CellState>> = {
  windows: { jdeck: "yes", manual: "partial", cli: "partial", panel: "partial" },
  macos: { jdeck: "yes", manual: "partial", cli: "yes", panel: "partial" },
  restart: { jdeck: "yes", manual: "no", cli: "partial", panel: "no" },
  graphical: { jdeck: "yes", manual: "no", cli: "no", panel: "yes" },
  perproject: { jdeck: "yes", manual: "no", cli: "partial", panel: "no" },
  mirrors: { jdeck: "yes", manual: "no", cli: "no", panel: "partial" },
  size: { jdeck: "yes", manual: "yes", cli: "yes", panel: "no" },
};

function StateIcon({ state }: { state: CellState }) {
  if (state === "yes") return <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-ok" aria-hidden="true" />;
  if (state === "partial") return <MinusCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-warn" aria-hidden="true" />;
  return <XCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-faint" aria-hidden="true" />;
}

export default function Comparison({ t }: { t: TFunction }) {
  return (
    <section id="compare" className="relative mx-auto mt-24 w-full max-w-7xl px-4 sm:mt-28 sm:px-6 lg:px-8">
      <SectionHeading
        eyebrow={t("compare.eyebrow")}
        title={t("compare.title")}
        subtitle={t("compare.subtitle")}
      />

      {/* 桌面端表格 */}
      <div
        data-reveal
        className="mt-10 hidden overflow-hidden rounded-2xl border border-line bg-surface backdrop-blur-md md:block"
      >
        <div className="grid grid-cols-[minmax(0,1.35fr)_repeat(4,minmax(0,1fr))]">
          <div className="border-b border-line px-4 py-3 font-mono text-[10px] uppercase tracking-[0.16em] text-faint">
            {t("compare.dimension")}
          </div>
          {COLS.map((col) => (
            <div
              key={col}
              className={`border-b border-line px-3 py-3 text-center ${
                col === "jdeck" ? "border-x border-accent/20 bg-accent-soft" : ""
              }`}
            >
              <div
                className={`flex items-center justify-center gap-1.5 text-[12px] font-medium ${
                  col === "jdeck" ? "text-accent" : "text-body"
                }`}
              >
                {t(`compare.${col}`)}
              </div>
              {col === "jdeck" ? (
                <span className="mt-1 inline-block rounded-full border border-accent/40 bg-accent/10 px-1.5 py-px font-mono text-[9px] text-accent">
                  {t("compare.badge")}
                </span>
              ) : null}
            </div>
          ))}

          {ROWS.map((row) => (
            <div key={row} className="contents">
              <div className="border-b border-line px-4 py-3 text-[12.5px] text-body last:border-b-0">
                {t(`compare.row.${row}`)}
              </div>
              {COLS.map((col) => (
                <div
                  key={col}
                  className={`flex items-start gap-1.5 border-b border-line px-3 py-3 text-[11.5px] leading-snug ${
                    col === "jdeck"
                      ? "border-x border-accent/20 bg-accent-soft text-ink"
                      : "text-muted"
                  }`}
                >
                  <StateIcon state={STATES[row][col]} />
                  <span className="min-w-0">{t(`compare.row.${row}.${col}`)}</span>
                </div>
              ))}
            </div>
          ))}
        </div>
      </div>

      {/* 移动端卡片 */}
      <div className="mt-8 space-y-2.5 md:hidden">
        {ROWS.map((row) => (
          <div key={row} data-reveal className="rounded-xl border border-line bg-surface p-3 backdrop-blur-md">
            <div className="text-[12.5px] font-medium text-ink">{t(`compare.row.${row}`)}</div>
            <ul className="mt-2 space-y-1">
              {COLS.map((col) => (
                <li
                  key={col}
                  className={`flex items-start gap-2 rounded-lg px-2 py-1 ${
                    col === "jdeck" ? "bg-accent-soft" : ""
                  }`}
                >
                  <StateIcon state={STATES[row][col]} />
                  <span
                    className={`w-[84px] shrink-0 truncate text-[10.5px] ${
                      col === "jdeck" ? "text-accent" : "text-faint"
                    }`}
                  >
                    {t(`compare.${col}`)}
                  </span>
                  <span
                    className={`min-w-0 text-[11.5px] leading-snug ${
                      col === "jdeck" ? "text-ink" : "text-muted"
                    }`}
                  >
                    {t(`compare.row.${row}.${col}`)}
                  </span>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
    </section>
  );
}
