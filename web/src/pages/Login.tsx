import { useEffect, useRef } from "react";
import { Navigate, useSearchParams } from "react-router";
import { gsap, useGSAP, reducedMotion } from "../lib/gsap";
import { duration } from "../lib/theme";
import { useSession } from "../lib/session";

export function LoginPage() {
  const session = useSession();
  const [params] = useSearchParams();
  const root = useRef<HTMLDivElement>(null);
  const card = useRef<HTMLDivElement>(null);
  const error = params.get("error");

  useGSAP(
    () => {
      if (!card.current || reducedMotion()) return;
      gsap.from(card.current, { y: 20, opacity: 0, duration: duration("--dur-slow"), ease: "power3.out" });
    },
    { scope: root },
  );

  useEffect(() => {
    document.title = "Sign in · Ogno Agent";
  }, []);

  if (session.status === "ready") return <Navigate to="/" replace />;

  return (
    <div ref={root} className="relative grid min-h-screen place-items-center overflow-hidden px-5">
      <div ref={card} className="relative w-full max-w-md rounded-[var(--radius-card)] border border-rule-soft bg-paper-3 p-8 shadow-[var(--shadow-overlay)]">
        <div className="flex items-center gap-3">
          <div className="grid h-11 w-11 place-items-center rounded-[var(--radius-control)] border border-accent/30 bg-accent/10 text-accent">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} className="h-5 w-5" aria-hidden>
              <path d="M12 3l7 4v10l-7 4-7-4V7l7-4zM12 8v8M8.5 10.5h7" />
            </svg>
          </div>
          <div>
            <div className="font-display text-base font-bold text-ink">Ogno Agent</div>
            <div className="text-xs text-ink-dim">Private moderation panel</div>
          </div>
        </div>

        <h1 className="mt-8 font-display text-3xl font-bold tracking-tight text-ink">Welcome back.</h1>
        <p className="mt-2 text-pretty text-[0.9375rem] text-ink-muted">
          Sign in with a whitelisted Google account to manage modules, commands and moderation.
        </p>

        {error && (
          <div role="alert" className="mt-5 rounded-[var(--radius-control)] border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger">
            {error}
          </div>
        )}

        <a
          href="/auth/google"
          className="btn-primary pressable mt-7 flex min-h-11 w-full items-center justify-center gap-3 rounded-full bg-accent-strong px-4 py-3 text-sm font-semibold text-accent-ink"
        >
          Continue with Google
        </a>

        <p className="mt-6 text-center text-xs text-ink-dim">Only approved accounts can enter this panel.</p>
      </div>
    </div>
  );
}
