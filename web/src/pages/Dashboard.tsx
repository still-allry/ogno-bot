import { useMemo, useRef, useState, type CSSProperties } from "react";
import { Link } from "react-router";
import { CountUp } from "../components/CountUp";
import { LineChart, type Series } from "../components/LineChart";
import { Badge, Card, Empty, PageHead } from "../components/ui";
import { Loading } from "../components/Shell";
import { gsap, useGSAP, reducedMotion } from "../lib/gsap";
import { duration, token } from "../lib/theme";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { Dashboard } from "../lib/types";

const PERIODS = [
  { key: "today", label: "Today" },
  { key: "7", label: "7 days" },
  { key: "30", label: "30 days" },
];

export function DashboardPage() {
  const [period, setPeriod] = useState("7");
  const { data, error, reload } = useApi<Dashboard>(`/api/dashboard?period=${period}`, [period]);
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  const palette = useMemo(
    () => ({
      accent: token("--chart-1"),
      accentFill: token("--chart-1-fill"),
      success: token("--chart-2"),
      successFill: token("--chart-2-fill"),
      danger: token("--chart-3"),
      dangerFill: token("--chart-3-fill"),
    }),
    [],
  );

  // The headline band gets one entrance, when the numbers arrive.
  useGSAP(
    () => {
      if (!data || reducedMotion()) return;
      gsap.from("[data-hero]", { y: 14, opacity: 0, duration: duration("--dur-slow"), stagger: 0.06, ease: "power3.out", clearProps: "transform,opacity" });
    },
    { scope: root, dependencies: [data !== null] },
  );

  const memberLabels = useMemo(() => data?.memberPoints.map((p) => p.label) ?? [], [data]);
  const joinLabels = useMemo(() => data?.joinPoints.map((p) => p.label) ?? [], [data]);

  const memberSeries = useMemo<Series[]>(
    () =>
      data
        ? [
            { label: "Members", data: data.memberPoints.map((p) => p.members), color: palette.accent, fill: palette.accentFill },
            { label: "Online", data: data.memberPoints.map((p) => p.online), color: palette.success, fill: palette.successFill },
          ]
        : [],
    [data, palette],
  );
  const joinSeries = useMemo<Series[]>(
    () =>
      data
        ? [
            { label: "Joins", data: data.joinPoints.map((p) => p.joined), color: palette.success, fill: palette.successFill },
            { label: "Leaves", data: data.joinPoints.map((p) => p.left), color: palette.danger, fill: palette.dangerFill },
          ]
        : [],
    [data, palette],
  );

  const periodLabel = PERIODS.find((p) => p.key === period)?.label ?? "7 days";
  const hasHistory = Boolean(
    data && (data.memberPoints.some((p) => p.members > 0 || p.online > 0) || data.joinPoints.some((p) => p.joined > 0 || p.left > 0)),
  );

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Dashboard"
        description="Community health, moderation and growth at a glance."
        actions={
          <div role="group" aria-label="Period" className="segmented">
            <span
              aria-hidden
              className="segmented-thumb"
              style={{ "--segment-index": PERIODS.findIndex((p) => p.key === period) } as CSSProperties}
            />
            {PERIODS.map((p) => (
              <button
                key={p.key}
                type="button"
                aria-pressed={period === p.key}
                onClick={() => setPeriod(p.key)}
                className="segmented-option pressable min-h-11 px-4 py-1.5 text-sm sm:min-h-9"
              >
                {p.label}
              </button>
            ))}
          </div>
        }
      />

      {error && (
        <Card className="flex flex-wrap items-center justify-between gap-3 border-danger/40 p-5">
          <p className="text-sm text-danger">{error}</p>
          <button type="button" onClick={reload} className="pressable min-h-11 rounded-[var(--radius-control)] border border-edge bg-paper-3 px-4 py-2 text-sm text-ink hover:border-ink-dim sm:min-h-9">
            Try again
          </button>
        </Card>
      )}
      {!data && !error && <Loading />}

      {data && (
        <>
          <Card className="reveal grid gap-8 p-6 lg:grid-cols-[minmax(0,0.9fr)_minmax(0,1.1fr)] lg:items-center">
            <div>
              <p data-hero className="text-sm font-semibold text-ink-dim">
                Net growth, last {periodLabel.toLowerCase()}
              </p>
              <p data-hero className={`mt-2 font-display text-6xl font-bold tabular-nums ${data.net >= 0 ? "text-success" : "text-danger"}`}>
                {data.net > 0 ? "+" : ""}
                <CountUp value={data.net} />
              </p>
              <p data-hero className="mt-2 text-pretty text-sm text-ink-muted">
                {data.joined} joined, {data.left} left in the last {periodLabel.toLowerCase()}.
              </p>
            </div>

            <dl className="grid grid-cols-2 gap-x-6 gap-y-5 sm:grid-cols-4">
              <Stat label="Members" value={data.totalMembers} />
              <Stat label="Online now" value={data.online} />
              <Stat label="Joined" value={data.joined} />
              <Stat label="Left" value={data.left} />
            </dl>
          </Card>

          <Card className="p-5">
            <h2 className="font-display text-lg font-semibold text-ink">Activity</h2>
            <dl className="mt-4 grid grid-cols-2 gap-x-6 gap-y-5 sm:grid-cols-4">
              <Stat label="Messages" value={data.messages} />
              <Stat label="Daily chatters, avg" value={data.avgDailyChatters} />
              <Stat label="Automod actions" value={data.automod} />
              <Stat label="Mod actions" value={data.modActions} />
            </dl>
          </Card>

          {hasHistory ? (
            <div className="grid gap-4 lg:grid-cols-2">
              <Card reveal className="min-w-0 p-5">
                <h2 className="font-display text-lg font-semibold text-ink">Member count</h2>
                <p className="text-sm text-ink-muted">Total and online members over the period.</p>
                <div className="mt-4">
                  <LineChart label={`Member count over the last ${periodLabel.toLowerCase()}`} labels={memberLabels} series={memberSeries} />
                </div>
              </Card>
              <Card reveal className="min-w-0 p-5">
                <h2 className="font-display text-lg font-semibold text-ink">Joins and leaves</h2>
                <p className="text-sm text-ink-muted">Who arrived and who left.</p>
                <div className="mt-4">
                  <LineChart label={`Joins and leaves over the last ${periodLabel.toLowerCase()}`} labels={joinLabels} series={joinSeries} />
                </div>
              </Card>
            </div>
          ) : (
            <Card className="p-5">
              <Empty>No daily snapshots yet, so there is nothing to chart. The bot stores one snapshot per day.</Empty>
            </Card>
          )}

          <Card className="overflow-hidden">
            <div className="flex items-center justify-between border-b border-rule px-5 py-4">
              <h2 className="font-display text-lg font-semibold text-ink">Recent cases</h2>
              <Link to="/cases" className="pressable tap-row text-sm text-accent hover:underline">
                View all
              </Link>
            </div>
            {data.recent.length === 0 ? (
              <Empty>No moderation cases yet.</Empty>
            ) : (
              <ul className="divide-y divide-rule-soft">
                {data.recent.map((c) => (
                  <li key={c.id} className="flex flex-wrap items-center gap-3 px-5 py-3">
                    <Link to={`/cases/${c.caseNo}`} className="tap-row font-mono text-sm text-accent hover:underline">
                      #{c.caseNo}
                    </Link>
                    <Badge tone="neutral">{c.kind}</Badge>
                    <span className="min-w-0 flex-1 truncate text-sm text-ink">{c.targetTag}</span>
                    <Badge tone={c.active ? "ok" : "neutral"}>{c.active ? "active" : "cleared"}</Badge>
                  </li>
                ))}
              </ul>
            )}
          </Card>
        </>
      )}
    </div>
  );
}

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <div>
      <dt className="text-pretty text-sm text-ink-dim">{label}</dt>
      <dd className="mt-1 font-display text-2xl font-bold tabular-nums text-ink">
        <CountUp value={value} />
      </dd>
    </div>
  );
}
