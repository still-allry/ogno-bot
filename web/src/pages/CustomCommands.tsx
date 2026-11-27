import { useRef, useState, type FormEvent } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Button, Card, Empty, Field, PageHead, TextArea } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { CustomCommand } from "../lib/types";

const LIMIT = 25;

export function CustomCommandsPage() {
  const { data, error, reload } = useApi<CustomCommand[]>("/api/custom-commands");
  const [name, setName] = useState("");
  const [response, setResponse] = useState("");
  const [editingId, setEditingId] = useState<number | null>(null);
  const [editText, setEditText] = useState("");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  async function add(event: FormEvent) {
    event.preventDefault();
    try {
      await api.post("/api/custom-commands", { name, response });
      setName("");
      setResponse("");
      notify("Command added.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not add command.", "error");
    }
  }

  async function saveEdit(id: number) {
    try {
      await api.put(`/api/custom-commands/${id}`, { response: editText });
      setEditingId(null);
      notify("Command updated.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not update command.", "error");
    }
  }

  async function remove(id: number) {
    try {
      await api.del(`/api/custom-commands/${id}`);
      notify("Command deleted.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not delete command.", "error");
    }
  }

  const full = (data?.length ?? 0) >= LIMIT;

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Custom commands"
        description="Type a trigger, the bot replies with your text. Up to 25 per server."
        actions={data && <Badge tone={full ? "bad" : "accent"}>{data.length}/{LIMIT}</Badge>}
      />

      <Card reveal className="p-5">
        <h2 className="font-display text-lg font-semibold text-ink">Add command</h2>
        <p className="mt-1 text-sm text-ink-muted">Exact match, case insensitive.</p>
        <form onSubmit={add} className="mt-4 grid gap-4 sm:grid-cols-[1fr_2fr_auto] sm:items-end">
          <Field label="Trigger" value={name} onChange={(e) => setName(e.target.value)} placeholder="hello" maxLength={32} required disabled={full} />
          <Field label="Response" value={response} onChange={(e) => setResponse(e.target.value)} placeholder="Hello there!" maxLength={2000} required disabled={full} />
          <Button variant="primary" type="submit" disabled={full}>
            Add
          </Button>
        </form>
      </Card>

      {error && <Card className="p-5 text-sm text-danger">{error}</Card>}
      {!data && !error && <Loading />}

      {data && (
        <Card reveal className="overflow-hidden">
          {data.length === 0 ? (
            <Empty>No custom commands yet. Add one above.</Empty>
          ) : (
            <ul className="divide-y divide-rule-soft">
              {data.map((cmd) => (
                <li key={cmd.id} className="px-5 py-4">
                  {editingId === cmd.id ? (
                    <div className="space-y-3">
                      <TextArea label={`Response for /${cmd.name}`} value={editText} onChange={(e) => setEditText(e.target.value)} rows={2} maxLength={2000} />
                      <div className="flex gap-2">
                        <Button variant="primary" onClick={() => saveEdit(cmd.id)}>
                          Save
                        </Button>
                        <Button onClick={() => setEditingId(null)}>Cancel</Button>
                      </div>
                    </div>
                  ) : (
                    <div className="flex flex-wrap items-center gap-4">
                      <div className="min-w-0 flex-1">
                        <p className="font-mono text-sm font-semibold text-accent">/{cmd.name}</p>
                        <p className="mt-1 truncate text-sm text-ink-muted">{cmd.response}</p>
                      </div>
                      <div className="flex gap-2">
                        <Button
                          onClick={() => {
                            setEditingId(cmd.id);
                            setEditText(cmd.response);
                          }}
                        >
                          Edit
                        </Button>
                        <Button variant="danger" onClick={() => remove(cmd.id)}>
                          Delete
                        </Button>
                      </div>
                    </div>
                  )}
                </li>
              ))}
            </ul>
          )}
        </Card>
      )}
    </div>
  );
}
