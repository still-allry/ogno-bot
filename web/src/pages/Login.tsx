import { useEffect, useRef } from "react";
import { Navigate, useSearchParams } from "react-router";
import { gsap, useGSAP, reducedMotion } from "../lib/gsap";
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
      gsap.from(card.current, { y: 26, opacity: 0, duration: 0.8, ease: "power3.out" });
      gsap.from("[data-orb]", { scale: 0.85, opacity: 0, duration: 1.6, stagger: 0.2, ease: "power2.out" });
      gsap.to("[data-orb]", { y: 22, duration: 6, repeat: -1, yoyo: true, ease: "sine.inOut", stagger: 0.8 });
    },
    { scope: root },
  );

  useEffect(() => {
    document.title = "Sign in · Ogno Agent";
  }, []);

  if (session.status === "ready") return <Navigate to="/" replace />;

  return (
    <div ref={root} className="relative grid min-h-screen place-items-center overflow-hidden px-5">
      <div data-orb className="pointer-events-none absolute -top-24 -left-16 h-80 w-80 rounded-full bg-accent/15 blur-3xl" aria-hidden />
      <div data-orb className="pointer-events-none absolute -right-24 -bottom-32 h-96 w-96 rounded-full bg-accent-strong/15 blur-3xl" aria-hidden />

      <div ref={card} className="relative w-full max-w-md rounded-3xl border border-rule bg-paper-2 p-8 shadow-2xl">
        <div className="flex items-center gap-3">
          <div className="grid h-11 w-11 place-items-center rounded-2xl border border-accent/30 bg-accent/10 text-accent">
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
        <p className="mt-2 text-[15px] text-ink-muted">Sign in with a whitelisted Google account to manage modules, commands and moderation.</p>

        {error && (
          <div role="alert" className="mt-5 rounded-[var(--radius-control)] border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger">
            {error}
          </div>
        )}

        <a
          href="/auth/google"
          className="mt-7 flex w-full items-center justify-center gap-3 rounded-[var(--radius-control)] bg-accent px-4 py-3 text-sm font-semibold text-accent-ink shadow-lg shadow-accent/20 transition-colors hover:bg-accent-strong"
        >
          Continue with Google
        </a>

        <p className="mt-6 text-center text-xs text-ink-dim">Only emails listed in ADMIN_EMAILS can enter.</p>
      </div>
    </div>
  );
}
