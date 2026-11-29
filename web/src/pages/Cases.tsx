import { useMemo, useRef, useState, type FormEvent } from "react";
import { Link } from "react-router";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Button, Card, Empty, Field, PageHead, Select } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { Case } from "../lib/types";

const KINDS = ["ban", "kick", "warn", "mute", "unmute", "unban", "softban", "purge", "lock", "unlock", "lockdown", "note"];

export function CasesPage() {
  const [kind, setKind] = useState("");
  const [targetInput, setTargetInput] = useState("");
  const [target, setTarget] = useState("");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);

  const query = useMemo(() => {
    const params = new URLSearchParams();
    if (kind) params.set("kind", kind);
    if (target) params.set("target", target);
    const qs = params.toString();
    return `/api/cases${qs ? `?${qs}` : ""}`;
  }, [kind, target]);

  const { data, error, reload } = useApi<Case[]>(query, [query]);
  useReveal(root, data !== null);

  function applyFilter(event: FormEvent) {
    event.preventDefault();
    setTarget(targetInput.trim());
  }

  async function remove(c: Case) {
    if (!window.confirm(`Delete case #${c.caseNo} permanently?`)) return;
    try {
      await api.post(`/api/cases/${c.id}/delete`);
      notify("Case deleted.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not delete case.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Cases"
        description="Browse and filter the moderation history."
        actions={data && <Badge tone="accent">{data.length} cases</Badge>}
      />

      <Card reveal className="p-4">
        <form onSubmit={applyFilter} className="grid gap-3 sm:grid-cols-[1fr_1fr_auto_auto] sm:items-end">
          <Select label="Type" value={kind} onChange={(e) => setKind(e.target.value)}>
            <option value="">All types</option>
            {KINDS.map((k) => (
              <option key={k} value={k}>
                {k}
              </option>
            ))}
          </Select>
          <Field label="Target user ID" value={targetInput} onChange={(e) => setTargetInput(e.target.value)} placeholder="123456789012345678" />
          <Button variant="primary" type="submit">
            Filter
          </Button>
          <Button
            onClick={() => {
              setKind("");
              setTargetInput("");
              setTarget("");
            }}
          >
            Reset
          </Button>
        </form>
      </Card>

      {error && <Card className="p-5 text-sm text-danger">{error}</Card>}
      {!data && !error && <Loading />}

      {data && (
        <Card className="overflow-hidden">
          {data.length === 0 ? (
            <Empty>No cases match your filters.</Empty>
          ) : (
            <div className="overflow-x-auto">
              <table className="w-full min-w-[720px] text-left text-sm">
                <thead className="border-b border-rule text-ink-muted">
                  <tr>
                    <th className="px-5 py-3 font-semibold">Case</th>
                    <th className="px-3 py-3 font-semibold">Type</th>
                    <th className="px-3 py-3 font-semibold">Target</th>
                    <th className="px-3 py-3 font-semibold">Moderator</th>
                    <th className="px-3 py-3 font-semibold">Reason</th>
                    <th className="px-3 py-3 font-semibold">Status</th>
                    <th className="px-3 py-3 font-semibold">Created</th>
                    <th className="px-3 py-3" />
                  </tr>
                </thead>
                <tbody className="divide-y divide-rule-soft">
                  {data.map((c) => (
                    <tr key={c.id} className="transition-colors hover:bg-paper-3">
                      <td className="px-5 py-3">
                        <Link to={`/cases/${c.caseNo}`} className="tap-row font-mono text-accent hover:underline">
                          #{c.caseNo}
                        </Link>
                      </td>
                      <td className="px-3 py-3"><Badge>{c.kind}</Badge></td>
                      <td className="max-w-[180px] truncate px-3 py-3 text-ink">{c.targetTag}</td>
                      <td className="px-3 py-3 text-ink-muted">{c.moderatorTag}</td>
                      <td className="max-w-[220px] truncate px-3 py-3 text-ink-muted">{c.reason}</td>
                      <td className="px-3 py-3"><Badge tone={c.active ? "ok" : "neutral"}>{c.active ? "active" : "cleared"}</Badge></td>
                      <td className="px-3 py-3 font-mono text-xs text-ink-dim">{c.created}</td>
                      <td className="px-3 py-3 text-right">
                        <Button variant="danger" onClick={() => remove(c)} aria-label={`Delete case ${c.caseNo}`}>
                          Delete
                        </Button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Card>
      )}
    </div>
  );
}
