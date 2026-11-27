import { useRef, useState, type FormEvent } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Button, Card, Empty, Field, PageHead } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { Rank } from "../lib/types";

export function RanksPage() {
  const { data, error, reload } = useApi<Rank[]>("/api/ranks");
  const [roleId, setRoleId] = useState("");
  const [label, setLabel] = useState("");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  async function add(event: FormEvent) {
    event.preventDefault();
    try {
      await api.post("/api/ranks", { roleId, label });
      setRoleId("");
      setLabel("");
      notify("Rank saved.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not add rank.", "error");
    }
  }

  async function remove(rank: Rank) {
    try {
      await api.post(`/api/ranks/${rank.id}/delete`);
      notify("Rank deleted.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not delete rank.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead title="Self-assignable ranks" description="Members use /rank to claim these roles." actions={data && <Badge tone="accent">{data.length} ranks</Badge>} />

      <Card reveal className="p-5">
        <h2 className="font-display text-lg font-semibold text-ink">Add rank</h2>
        <p className="mt-1 text-sm text-ink-muted">A role ID and the label members see.</p>
        <form onSubmit={add} className="mt-4 grid gap-4 sm:grid-cols-[1fr_1fr_auto] sm:items-end">
          <Field label="Role ID" value={roleId} onChange={(e) => setRoleId(e.target.value)} placeholder="123456789012345678" required />
          <Field label="Label" value={label} onChange={(e) => setLabel(e.target.value)} placeholder="Community" maxLength={32} required />
          <Button variant="primary" type="submit">
            Add
          </Button>
        </form>
      </Card>

      {error && <Card className="p-5 text-sm text-danger">{error}</Card>}
      {!data && !error && <Loading />}

      {data && (
        <Card reveal className="overflow-hidden">
          {data.length === 0 ? (
            <Empty>No ranks configured. Add one above.</Empty>
          ) : (
            <ul className="divide-y divide-rule-soft">
              {data.map((rank) => (
                <li key={rank.id} className="flex items-center justify-between gap-4 px-5 py-4">
                  <div className="min-w-0">
                    <p className="font-semibold text-ink">{rank.label}</p>
                    <p className="font-mono text-xs text-ink-dim">Role {rank.roleId}</p>
                  </div>
                  <Button variant="danger" onClick={() => remove(rank)} aria-label={`Delete rank ${rank.label}`}>
                    Delete
                  </Button>
                </li>
              ))}
            </ul>
          )}
        </Card>
      )}
    </div>
  );
}
