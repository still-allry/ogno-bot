import {
  useRef,
  type ButtonHTMLAttributes,
  type InputHTMLAttributes,
  type ReactNode,
  type SelectHTMLAttributes,
  type TextareaHTMLAttributes,
} from "react";
import { gsap, useGSAP, reducedMotion } from "../lib/gsap";

export function PageHead({ title, description, actions }: { title: string; description: string; actions?: ReactNode }) {
  return (
    <header className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
      <div>
        <h1 className="font-display text-3xl font-bold tracking-tight text-ink sm:text-4xl">{title}</h1>
        <p className="mt-2 max-w-xl text-[15px] text-ink-muted">{description}</p>
      </div>
      {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
    </header>
  );
}

/** A card. Add `reveal` to animate it in on scroll (handled by the page's useGSAP). */
export function Card({ className = "", children, reveal = false }: { className?: string; children: ReactNode; reveal?: boolean }) {
  return (
    <section className={`rounded-[var(--radius-card)] border border-rule bg-paper-2 ${reveal ? "reveal" : ""} ${className}`}>
      {children}
    </section>
  );
}

type Variant = "primary" | "ghost" | "danger";
const variants: Record<Variant, string> = {
  primary: "bg-accent text-accent-ink font-semibold shadow-lg shadow-accent/20 hover:bg-accent-strong",
  ghost: "border border-rule bg-paper-3 text-ink-muted hover:text-ink hover:border-ink-dim",
  danger: "border border-danger/30 bg-danger/10 text-danger hover:bg-danger/20",
};

export function Button({ variant = "ghost", className = "", ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
  return (
    <button
      type="button"
      className={`inline-flex items-center justify-center gap-2 rounded-[var(--radius-control)] px-4 py-2 text-sm transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-55 ${variants[variant]} ${className}`}
      {...rest}
    />
  );
}

export function Badge({ tone = "neutral", children }: { tone?: "ok" | "bad" | "accent" | "neutral"; children: ReactNode }) {
  const tones = {
    ok: "border-success/30 bg-success/10 text-success",
    bad: "border-danger/30 bg-danger/10 text-danger",
    accent: "border-accent/30 bg-accent/10 text-accent",
    neutral: "border-rule bg-paper-3 text-ink-muted",
  };
  return <span className={`inline-flex items-center rounded-md border px-2 py-0.5 text-xs font-semibold ${tones[tone]}`}>{children}</span>;
}

export function Field({ label, hint, className = "", ...rest }: InputHTMLAttributes<HTMLInputElement> & { label: string; hint?: string }) {
  return (
    <label className={`block ${className}`}>
      <span className="mb-1.5 block text-sm font-semibold text-ink-muted">{label}</span>
      <input
        className="field w-full rounded-[var(--radius-control)] border border-rule bg-paper-3 px-3.5 py-2.5 text-[15px] text-ink placeholder:text-ink-dim hover:border-ink-dim focus:outline-2 focus:outline-focus"
        {...rest}
      />
      {hint && <span className="mt-1.5 block text-xs text-ink-dim">{hint}</span>}
    </label>
  );
}

export function TextArea({ label, hint, className = "", ...rest }: TextareaHTMLAttributes<HTMLTextAreaElement> & { label: string; hint?: string }) {
  return (
    <label className={`block ${className}`}>
      <span className="mb-1.5 block text-sm font-semibold text-ink-muted">{label}</span>
      <textarea
        className="field min-h-24 w-full resize-y rounded-[var(--radius-control)] border border-rule bg-paper-3 px-3.5 py-2.5 text-[15px] text-ink placeholder:text-ink-dim hover:border-ink-dim focus:outline-2 focus:outline-focus"
        {...rest}
      />
      {hint && <span className="mt-1.5 block text-xs text-ink-dim">{hint}</span>}
    </label>
  );
}

export function Select({ label, className = "", children, ...rest }: SelectHTMLAttributes<HTMLSelectElement> & { label: string }) {
  return (
    <label className={`block ${className}`}>
      <span className="mb-1.5 block text-sm font-semibold text-ink-muted">{label}</span>
      <select
        className="field w-full rounded-[var(--radius-control)] border border-rule bg-paper-3 px-3.5 py-2.5 text-[15px] text-ink hover:border-ink-dim focus:outline-2 focus:outline-focus"
        {...rest}
      >
        {children}
      </select>
    </label>
  );
}

/** Spring toggle. The thumb overshoots with GSAP, so flipping it feels physical. */
export function Toggle({ checked, onChange, label, disabled = false }: { checked: boolean; onChange: (next: boolean) => void; label: string; disabled?: boolean }) {
  const thumb = useRef<HTMLSpanElement>(null);

  useGSAP(
    () => {
      if (!thumb.current) return;
      if (reducedMotion()) {
        gsap.set(thumb.current, { x: checked ? 18 : 0 });
        return;
      }
      gsap.to(thumb.current, { x: checked ? 18 : 0, duration: 0.5, ease: "back.out(2.4)" });
    },
    { dependencies: [checked], scope: thumb },
  );

  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={`relative inline-flex h-6 w-[42px] shrink-0 items-center rounded-full border p-[2px] transition-colors duration-200 disabled:cursor-not-allowed disabled:opacity-50 ${
        checked ? "border-accent-strong bg-accent" : "border-rule bg-paper-3"
      }`}
    >
      <span ref={thumb} aria-hidden className={`block h-[18px] w-[18px] rounded-full ${checked ? "bg-accent-ink" : "bg-ink-dim"}`} />
    </button>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return <div className="px-5 py-12 text-center text-sm text-ink-dim">{children}</div>;
}
