import { useRef } from "react";
import { Link, useNavigate, useParams } from "react-router";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Button, Card, PageHead } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { Case } from "../lib/types";

export function CaseDetailPage() {
  const { caseNo } = useParams();
  const { data, error } = useApi<Case>(`/api/cases/${caseNo}`, [caseNo]);
  const navigate = useNavigate();
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  async function remove(c: Case) {
    if (!window.confirm("Delete this case permanently?")) return;
    try {
      await api.post(`/api/cases/${c.id}/delete`);
      notify("Case deleted.");
      navigate("/cases", { replace: true });
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not delete case.", "error");
    }
  }

  if (error) return <Card className="p-5 text-sm text-danger">{error}</Card>;
  if (!data) return <Loading />;

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title={`Case #${data.caseNo}`}
        description={`${data.kind.toUpperCase()} · ${data.targetTag}`}
        actions={
          <>
            <Link to="/cases" className="inline-flex items-center rounded-[var(--radius-control)] border border-rule bg-paper-3 px-4 py-2 text-sm text-ink-muted hover:text-ink">
              Back to cases
            </Link>
            <Button variant="danger" onClick={() => remove(data)}>
              Delete
            </Button>
          </>
        }
      />

      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <Card reveal className="p-5">
          <p className="text-sm text-ink-muted">Type</p>
          <p className="mt-2 font-display text-xl font-bold text-ink">{data.kind}</p>
        </Card>
        <Card reveal className="p-5">
          <p className="text-sm text-ink-muted">Status</p>
          <div className="mt-2">
            <Badge tone={data.active ? "ok" : "neutral"}>{data.active ? "Active" : "Cleared"}</Badge>
          </div>
        </Card>
        <Card reveal className="p-5">
          <p className="text-sm text-ink-muted">Created</p>
          <p className="mt-2 font-mono text-base text-ink">{data.created}</p>
        </Card>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card reveal className="p-5">
          <h2 className="font-display text-lg font-semibold text-ink">Target</h2>
          <p className="mt-2 text-ink">{data.targetTag}</p>
          <p className="mt-1 font-mono text-xs text-ink-dim">User ID {data.targetId}</p>
        </Card>
        <Card reveal className="p-5">
          <h2 className="font-display text-lg font-semibold text-ink">Moderator</h2>
          <p className="mt-2 text-ink">{data.moderatorTag}</p>
        </Card>
      </div>

      <Card reveal className="p-5">
        <h2 className="font-display text-lg font-semibold text-ink">Reason</h2>
        <p className="mt-3 whitespace-pre-wrap leading-relaxed text-ink-muted">{data.reason}</p>
      </Card>
    </div>
  );
}
