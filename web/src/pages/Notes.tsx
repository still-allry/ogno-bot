import { useMemo, useRef, useState, type FormEvent } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Button, Card, Empty, Field, PageHead } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { Note } from "../lib/types";

export function NotesPage() {
  const [targetInput, setTargetInput] = useState("");
  const [target, setTarget] = useState("");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);

  const path = useMemo(() => `/api/notes${target ? `?target=${encodeURIComponent(target)}` : ""}`, [target]);
  const { data, error, reload } = useApi<Note[]>(path, [path]);
  useReveal(root, data !== null);

  function applyFilter(event: FormEvent) {
    event.preventDefault();
    setTarget(targetInput.trim());
  }

  async function remove(note: Note) {
    if (!window.confirm("Delete this note?")) return;
    try {
      await api.post(`/api/notes/${note.id}/delete`);
      notify("Note deleted.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not delete note.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Moderator notes"
        description="Private notes on members. Only visible in this panel."
        actions={data && <Badge tone="accent">{data.length} notes</Badge>}
      />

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
            <Empty>No notes yet.</Empty>
          ) : (
            <ul className="divide-y divide-rule-soft">
              {data.map((note) => (
                <li key={note.id} className="flex flex-wrap items-start gap-3 px-5 py-4">
                  <div className="min-w-0 flex-1">
                    <p className="text-sm text-ink">
                      <span className="font-semibold">{note.targetTag}</span>
                      <span className="text-ink-dim"> · by {note.authorTag} · {note.created}</span>
                    </p>
                    <p className="mt-1 whitespace-pre-wrap text-sm leading-relaxed text-ink-muted">{note.content}</p>
                  </div>
                  <Button variant="danger" onClick={() => remove(note)} aria-label={`Delete note ${note.id}`}>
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
