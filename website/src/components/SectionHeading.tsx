interface SectionHeadingProps {
  eyebrow: string;
  title: string;
  subtitle: string;
  /** `left` is used by dense sections that pair the heading with a control. */
  align?: "center" | "left";
}

export default function SectionHeading({ eyebrow, title, subtitle, align = "center" }: SectionHeadingProps) {
  const centered = align === "center";
  return (
    <div data-reveal className={centered ? "mx-auto max-w-3xl text-center" : "max-w-2xl text-left"}>
      <span className="inline-flex items-center gap-2 rounded-full border border-line bg-surface px-3 py-1 font-mono text-[10px] uppercase tracking-[0.2em] text-accent">
        {eyebrow}
      </span>
      <h2 className="mt-4 text-balance text-[clamp(1.6rem,3.8vw,2.6rem)] font-semibold leading-tight tracking-tight text-ink">
        {title}
      </h2>
      <p
        className={`mt-3 max-w-2xl text-pretty text-[14px] leading-relaxed text-muted sm:text-[15px] ${
          centered ? "mx-auto" : ""
        }`}
      >
        {subtitle}
      </p>
    </div>
  );
}
