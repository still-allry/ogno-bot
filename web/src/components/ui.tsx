import {
  useId,
  type ButtonHTMLAttributes,
  type CSSProperties,
  type InputHTMLAttributes,
  type ReactNode,
  type SelectHTMLAttributes,
  type TextareaHTMLAttributes,
} from "react";

export function PageHead({ title, description, actions }: { title: string; description: string; actions?: ReactNode }) {
  return (
    <header className="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
      <div className="min-w-0">
        <h1 tabIndex={-1} className="font-display text-3xl font-bold tracking-tight text-ink sm:text-4xl">
          {title}
        </h1>
        <p className="mt-2 max-w-xl text-pretty text-[0.9375rem] text-ink-muted">{description}</p>
      </div>
      {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
    </header>
  );
}

/** A card. Add `reveal` to let it fade in when it scrolls into view. */
export function Card({ className = "", style, children, reveal = false }: { className?: string; style?: CSSProperties; children: ReactNode; reveal?: boolean }) {
  return (
    <section style={style} className={`rounded-[var(--radius-card)] border border-rule bg-paper-2 ${reveal ? "reveal" : ""} ${className}`}>
      {children}
    </section>
  );
}

type Variant = "primary" | "ghost" | "danger";
const variants: Record<Variant, string> = {
  primary: "btn-primary bg-accent-strong text-accent-ink font-semibold",
  ghost: "border border-edge bg-paper-3 text-ink-muted hover:text-ink",
  danger: "border border-danger/30 bg-danger/10 text-danger",
};

export function Button({ variant = "ghost", className = "", ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
  return (
    <button
      type="button"
      className={`pressable inline-flex min-h-11 items-center justify-center gap-2 rounded-full px-5 py-2 text-sm sm:min-h-9 ${variants[variant]} disabled:cursor-not-allowed disabled:opacity-55 ${className}`}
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
  return (
    <span className={`inline-flex items-center rounded-[var(--radius-badge)] border px-2 py-0.5 text-xs font-semibold ${tones[tone]}`}>
      {children}
    </span>
  );
}

/** Filled text field. The label floats up when the field is focused or filled. */
export function Field({ label, hint, className = "", id, ...rest }: InputHTMLAttributes<HTMLInputElement> & { label: string; hint?: string }) {
  const generated = useId();
  const fieldId = id ?? generated;
  const hintId = hint ? `${fieldId}-hint` : undefined;
  return (
    <div className={`md-field block ${className}`}>
      <label htmlFor={fieldId} className="md-field-label">
        {label}
      </label>
      <input id={fieldId} aria-describedby={hintId} className="field" placeholder={rest.placeholder ?? " "} {...rest} />
      {hint && (
        <span id={hintId} className="mt-1.5 block text-xs text-ink-dim">
          {hint}
        </span>
      )}
    </div>
  );
}

/** Filled text area. Same floating label as the single line field. */
export function TextArea({ label, hint, className = "", id, ...rest }: TextareaHTMLAttributes<HTMLTextAreaElement> & { label: string; hint?: string }) {
  const generated = useId();
  const fieldId = id ?? generated;
  const hintId = hint ? `${fieldId}-hint` : undefined;
  return (
    <div className={`md-field block ${className}`}>
      <label htmlFor={fieldId} className="md-field-label">
        {label}
      </label>
      <textarea id={fieldId} aria-describedby={hintId} className="field" placeholder={rest.placeholder ?? " "} {...rest} />
      {hint && (
        <span id={hintId} className="mt-1.5 block text-xs text-ink-dim">
          {hint}
        </span>
      )}
    </div>
  );
}

/** Filled select. The label always sits on the top edge because a select
    always holds a value. */
export function Select({ label, className = "", id, children, ...rest }: SelectHTMLAttributes<HTMLSelectElement> & { label: string }) {
  const generated = useId();
  const fieldId = id ?? generated;
  return (
    <div className={`md-field block ${className}`}>
      <label htmlFor={fieldId} className="md-field-label">
        {label}
      </label>
      <select id={fieldId} className="field" {...rest}>
        {children}
      </select>
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth={2}
        className="md-select-arrow h-4 w-4"
        aria-hidden
      >
        <path d="M6 9l6 6 6-6" />
      </svg>
    </div>
  );
}

/** MD3 switch. The thumb rides on CSS so the travel follows the track geometry. */
export function Toggle({
  checked,
  onChange,
  label,
  disabled = false,
  large = false,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
  disabled?: boolean;
  large?: boolean;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      style={
        large
          ? ({ "--switch-track": "64px", "--switch-track-h": "36px", "--switch-thumb": "26px" } as React.CSSProperties)
          : undefined
      }
      className="md-switch disabled:cursor-not-allowed disabled:opacity-50"
    >
      <span aria-hidden className="md-switch-thumb">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={3} className="md-switch-check h-3 w-3">
          <path d="M5 13l4 4L19 7" />
        </svg>
      </span>
    </button>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return (
    <div className="flex flex-col items-center gap-3 px-5 py-12 text-center">
      <span aria-hidden className="grid h-11 w-11 place-items-center rounded-[var(--radius-control)] border border-rule bg-paper-3 text-ink-dim">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.6} className="h-5 w-5">
          <path d="M4 7h16v11H4zM4 7l2-3h12l2 3M9 12h6" />
        </svg>
      </span>
      <p className="max-w-sm text-pretty text-sm text-ink-dim">{children}</p>
    </div>
  );
}

/** Placeholder block that holds the shape of the content while it loads. */
export function Skeleton({ className = "" }: { className?: string }) {
  return <div aria-hidden className={`skeleton rounded-[var(--radius-control)] bg-paper-3 ${className}`} />;
}
