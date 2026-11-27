import { useMemo, useRef, useState } from "react";
import { Link } from "react-router";
import { CountUp } from "../components/CountUp";
import { LineChart, type Series } from "../components/LineChart";
import { Badge, Button, Card, Empty, PageHead } from "../components/ui";
import { Loading } from "../components/Shell";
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
  const { data, error } = useApi<Dashboard>(`/api/dashboard?period=${period}`, [period]);
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  const memberLabels = useMemo(() => data?.memberPoints.map((p) => p.label) ?? [], [data]);
  const joinLabels = useMemo(() => data?.joinPoints.map((p) => p.label) ?? [], [data]);

  const memberSeries = useMemo<Series[]>(
    () =>
      data
        ? [
            { label: "Members", data: data.memberPoints.map((p) => p.members), color: "#b57cff" },
            { label: "Online", data: data.memberPoints.map((p) => p.online), color: "#5fe3b0" },
          ]
        : [],
    [data],
  );
  const joinSeries = useMemo<Series[]>(
    () =>
      data
        ? [
            { label: "Joins", data: data.joinPoints.map((p) => p.joined), color: "#5fe3b0" },
            { label: "Leaves", data: data.joinPoints.map((p) => p.left), color: "#f27a8e" },
          ]
        : [],
    [data],
  );

  const stats = data
    ? [
        { label: "Members", value: data.totalMembers },
        { label: "Online now", value: data.online },
        { label: "Joined", value: data.joined },
        { label: "Left", value: data.left },
        { label: "Net growth", value: data.net },
        { label: "Messages", value: data.messages },
        { label: "Daily chatters (avg)", value: data.avgDailyChatters },
        { label: "Automod actions", value: data.automod },
        { label: "Mod actions", value: data.modActions },
      ]
    : [];

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Dashboard"
        description="Community health, moderation and growth at a glance."
        actions={
          <div className="flex gap-2" role="group" aria-label="Period">
            {PERIODS.map((p) => (
              <Button key={p.key} variant={period === p.key ? "primary" : "ghost"} onClick={() => setPeriod(p.key)} aria-pressed={period === p.key} className="rounded-full">
                {p.label}
              </Button>
            ))}
          </div>
        }
      />

      {error && <Card className="p-5 text-sm text-danger">{error}</Card>}
      {!data && !error && <Loading />}

      {data && (
        <>
          <div className="grid grid-cols-2 gap-3 lg:grid-cols-3 xl:grid-cols-5">
            {stats.map((stat) => (
              <Card key={stat.label} reveal className="p-4">
                <p className="text-sm text-ink-muted">{stat.label}</p>
                <p className="mt-2 font-display text-2xl font-bold text-ink">
                  {stat.label === "Net growth" && stat.value >= 0 ? "+" : ""}
                  <CountUp value={stat.value} />
                </p>
              </Card>
            ))}
          </div>

          <div className="grid gap-4 lg:grid-cols-2">
            <Card reveal className="p-5">
              <h2 className="font-display text-lg font-semibold text-ink">Member count</h2>
              <p className="text-sm text-ink-muted">Total and online members over the period.</p>
              <div className="mt-4">
                <LineChart labels={memberLabels} series={memberSeries} />
              </div>
            </Card>
            <Card reveal className="p-5">
              <h2 className="font-display text-lg font-semibold text-ink">Joins and leaves</h2>
              <p className="text-sm text-ink-muted">Who arrived and who left.</p>
              <div className="mt-4">
                <LineChart labels={joinLabels} series={joinSeries} />
              </div>
            </Card>
          </div>

          <Card reveal className="overflow-hidden">
            <div className="flex items-center justify-between border-b border-rule px-5 py-4">
              <h2 className="font-display text-lg font-semibold text-ink">Recent cases</h2>
              <Link to="/cases" className="text-sm text-accent hover:underline">
                View all
              </Link>
            </div>
            {data.recent.length === 0 ? (
              <Empty>No moderation cases yet.</Empty>
            ) : (
              <ul className="divide-y divide-rule-soft">
                {data.recent.map((c) => (
                  <li key={c.id} className="flex flex-wrap items-center gap-3 px-5 py-3">
                    <Link to={`/cases/${c.caseNo}`} className="font-mono text-sm text-accent hover:underline">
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
