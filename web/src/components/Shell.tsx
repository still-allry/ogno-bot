import { useRef, type ReactNode } from "react";
import { NavLink, Navigate, Outlet, useLocation, useNavigate } from "react-router";
import { api } from "../lib/api";
import { gsap, useGSAP, reducedMotion } from "../lib/gsap";
import { useSession } from "../lib/session";
import { Button } from "./ui";

interface NavItem {
  to: string;
  label: string;
  icon: string;
}

interface NavGroup {
  heading: string;
  items: NavItem[];
}

const NAV: NavGroup[] = [
  { heading: "Overview", items: [{ to: "/", label: "Dashboard", icon: "M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z" }] },
  {
    heading: "Configuration",
    items: [
      { to: "/settings", label: "Settings", icon: "M4 7h9M17 7h3M4 17h3M11 17h9M15 5a2 2 0 110 4 2 2 0 010-4zM9 15a2 2 0 110 4 2 2 0 010-4z" },
      { to: "/modules", label: "Modules", icon: "M3 3h8v8H3zM13 3h8v8h-8zM3 13h8v8H3zM13 13h8v8h-8z" },
      { to: "/commands", label: "Commands", icon: "M4 7l4 5-4 5M12 17h8" },
      { to: "/config", label: "Config", icon: "M12 9a3 3 0 100 6 3 3 0 000-6zM12 2v3M12 19v3M2 12h3M19 12h3" },
    ],
  },
  {
    heading: "Moderation",
    items: [
      { to: "/cases", label: "Cases", icon: "M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2z" },
      { to: "/warnings", label: "Warnings", icon: "M12 3l9 17H3zM12 9v5M12 17h.01" },
      { to: "/notes", label: "Notes", icon: "M6 3h9l4 4v14H6zM9 11h6M9 15h6" },
    ],
  },
  {
    heading: "Community",
    items: [
      { to: "/custom-commands", label: "Custom commands", icon: "M8 6l-5 6 5 6M16 6l5 6-5 6" },
      { to: "/ranks", label: "Ranks", icon: "M20 13l-7 7-9-9V4h7l9 9zM8 8h.01" },
      { to: "/reaction-roles", label: "Reaction roles", icon: "M12 3a9 9 0 110 18 9 9 0 010-18zM8 14s1.5 2 4 2 4-2 4-2" },
    ],
  },
];

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8} className="h-4 w-4 shrink-0" aria-hidden>
      <path d={d} />
    </svg>
  );
}

export function AppShell() {
  const session = useSession();
  const { pathname } = useLocation();
  const navigate = useNavigate();
  const navRef = useRef<HTMLElement>(null);
  const indicatorRef = useRef<HTMLSpanElement>(null);
  const mainRef = useRef<HTMLDivElement>(null);

  // Sidebar enters once, items stagger in.
  useGSAP(
    () => {
      if (reducedMotion()) return;
      gsap.from("[data-nav]", { x: -14, opacity: 0, duration: 0.5, stagger: 0.035, ease: "power3.out" });
    },
    { scope: navRef, dependencies: [session.status] },
  );

  // The active indicator glides to the current item instead of snapping.
  useGSAP(
    () => {
      const active = navRef.current?.querySelector<HTMLElement>('[aria-current="page"]');
      if (!active || !indicatorRef.current) return;
      gsap.to(indicatorRef.current, {
        y: active.offsetTop,
        height: active.offsetHeight,
        opacity: 1,
        duration: reducedMotion() ? 0 : 0.55,
        ease: "power3.out",
      });
    },
    { scope: navRef, dependencies: [pathname] },
  );

  // Each route change lifts the new page in.
  useGSAP(
    () => {
      const page = mainRef.current?.firstElementChild;
      if (!page || reducedMotion()) return;
      gsap.fromTo(page, { opacity: 0, y: 14 }, { opacity: 1, y: 0, duration: 0.5, ease: "power3.out", clearProps: "transform,opacity" });
    },
    { scope: mainRef, dependencies: [pathname] },
  );

  if (session.status === "loading") {
    return <div className="grid min-h-screen place-items-center text-sm text-ink-dim">Loading the panel…</div>;
  }
  if (session.status === "anon") {
    return <Navigate to="/login" replace />;
  }

  const { me } = session;

  async function signOut() {
    await api.post("/api/logout").catch(() => undefined);
    navigate("/login", { replace: true });
  }

  return (
    <div className="flex min-h-screen">
      <aside className="fixed inset-y-0 left-0 z-40 hidden w-64 flex-col border-r border-rule bg-paper-2 px-4 py-5 lg:flex">
        <div className="mb-7 flex items-center gap-3 px-1">
          <div className="grid h-10 w-10 place-items-center rounded-xl border border-accent/30 bg-accent/10 text-accent">
            <Icon d="M12 3l7 4v10l-7 4-7-4V7l7-4zM12 8v8M8.5 10.5h7" />
          </div>
          <div>
            <div className="font-display text-base font-bold text-ink">Ogno Agent</div>
            <div className="text-xs text-ink-dim">Moderation panel</div>
          </div>
        </div>

        <nav ref={navRef} className="relative flex-1 space-y-5 overflow-y-auto pr-1" aria-label="Admin sections">
          <span
            ref={indicatorRef}
            aria-hidden
            className="pointer-events-none absolute left-0 w-[3px] rounded-full bg-accent opacity-0"
            style={{ top: 0, height: 0 }}
          />
          {NAV.map((group) => (
            <div key={group.heading}>
              <p className="mb-2 px-3 text-xs font-semibold text-ink-dim">{group.heading}</p>
              <div className="space-y-1">
                {group.items.map((item) => (
                  <NavLink
                    key={item.to}
                    to={item.to}
                    end={item.to === "/"}
                    data-nav
                    className={({ isActive }) =>
                      `flex items-center gap-3 rounded-[var(--radius-control)] border px-3 py-2 text-sm transition-colors duration-150 ${
                        isActive
                          ? "border-accent/20 bg-accent-soft font-semibold text-ink"
                          : "border-transparent text-ink-muted hover:bg-paper-3 hover:text-ink"
                      }`
                    }
                  >
                    <Icon d={item.icon} />
                    {item.label}
                  </NavLink>
                ))}
              </div>
            </div>
          ))}
        </nav>

        <div className="mt-4 rounded-[var(--radius-control)] border border-rule bg-paper-3 p-3 text-xs text-ink-muted">
          <div className="truncate text-ink">{me.guildName}</div>
          <div className="mt-0.5 text-ink-dim">Bot connected</div>
        </div>
      </aside>

      <div className="flex min-w-0 flex-1 flex-col lg:pl-64">
        <header className="sticky top-0 z-30 border-b border-rule bg-paper/90">
          <div className="mx-auto flex h-16 max-w-[var(--container-page)] items-center justify-between gap-4 px-4 sm:px-7">
            <div className="min-w-0 truncate text-sm text-ink-muted lg:hidden">{me.guildName}</div>
            <div className="ml-auto flex items-center gap-3">
              <div className="hidden text-right sm:block">
                <div className="text-sm text-ink">{me.email}</div>
                <div className="text-xs text-ink-dim">Community manager</div>
              </div>
              <div className="grid h-9 w-9 place-items-center rounded-full border border-accent/30 bg-accent/10 text-sm font-bold text-accent" aria-hidden>
                {me.avatarInitial}
              </div>
              <Button onClick={signOut} aria-label="Sign out">
                Sign out
              </Button>
            </div>
          </div>
        </header>

        <nav aria-label="Admin sections" className="flex gap-2 overflow-x-auto border-b border-rule px-4 py-3 lg:hidden">
          {NAV.flatMap((group) => group.items).map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              end={item.to === "/"}
              className={({ isActive }) =>
                `shrink-0 rounded-full border px-3 py-1.5 text-sm transition-colors ${
                  isActive ? "border-accent/30 bg-accent-soft text-ink" : "border-rule text-ink-muted hover:text-ink"
                }`
              }
            >
              {item.label}
            </NavLink>
          ))}
        </nav>

        <main className="mx-auto w-full max-w-[var(--container-page)] flex-1 px-4 py-8 sm:px-7">
          <div ref={mainRef}>
            <Outlet />
          </div>
        </main>

        <footer className="mx-auto w-full max-w-[var(--container-page)] px-4 pb-6 text-xs text-ink-dim sm:px-7">
          Ogno Agent · private moderation panel · all actions logged
        </footer>
      </div>
    </div>
  );
}

/** Wraps a page section that needs a plain text fallback while data loads. */
export function Loading({ children }: { children?: ReactNode }) {
  return <div className="py-16 text-center text-sm text-ink-dim">{children ?? "Loading…"}</div>;
}
