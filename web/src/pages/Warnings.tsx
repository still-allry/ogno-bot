import { useMemo, useRef, useState, type FormEvent } from "react";
import { Link } from "react-router";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Button, Card, Empty, Field, PageHead } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { Case } from "../lib/types";

export function WarningsPage() {
  const [targetInput, setTargetInput] = useState("");
  const [target, setTarget] = useState("");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);

  const path = useMemo(() => `/api/warnings${target ? `?target=${encodeURIComponent(target)}` : ""}`, [target]);
  const { data, error, reload } = useApi<Case[]>(path, [path]);
  useReveal(root, data !== null);

  function applyFilter(event: FormEvent) {
    event.preventDefault();
    setTarget(targetInput.trim());
  }

  async function clear(c: Case) {
    try {
      await api.post(`/api/warnings/${c.id}/clear`);
      notify("Warning cleared.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not clear warning.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead title="Warnings" description="Active warnings across the server. Clear one once it has been dealt with." actions={data && <Badge tone="accent">{data.length} active</Badge>} />

      <Card reveal className="p-4">
        <form onSubmit={applyFilter} className="flex flex-wrap items-end gap-3">
          <Field label="Target user ID" value={targetInput} onChange={(e) => setTargetInput(e.target.value)} placeholder="Optional" className="min-w-[220px] flex-1" />
          <Button variant="primary" type="submit">
            Filter
          </Button>
          <Button
            onClick={() => {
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
        <Card reveal className="overflow-hidden">
          {data.length === 0 ? (
            <Empty>No active warnings.</Empty>
          ) : (
            <ul className="divide-y divide-rule-soft">
              {data.map((c) => (
                <li key={c.id} className="flex flex-wrap items-center gap-3 px-5 py-3">
                  <Link to={`/cases/${c.caseNo}`} className="font-mono text-sm text-accent hover:underline">
                    #{c.caseNo}
                  </Link>
                  <span className="min-w-0 flex-1 truncate text-ink">{c.targetTag}</span>
                  <span className="hidden max-w-[260px] truncate text-sm text-ink-muted md:block">{c.reason}</span>
                  <span className="font-mono text-xs text-ink-dim">{c.created}</span>
                  <Button variant="ghost" onClick={() => clear(c)} aria-label={`Clear warning ${c.caseNo}`}>
                    Clear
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
