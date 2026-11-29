import { useRef, useState, type FormEvent } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Button, Card, Empty, Field, PageHead } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { ReactionRole } from "../lib/types";

export function ReactionRolesPage() {
  const { data, error, reload } = useApi<ReactionRole[]>("/api/reaction-roles");
  const [channelId, setChannelId] = useState("");
  const [messageId, setMessageId] = useState("");
  const [emoji, setEmoji] = useState("");
  const [roleId, setRoleId] = useState("");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  async function add(event: FormEvent) {
    event.preventDefault();
    try {
      await api.post("/api/reaction-roles", { channelId, messageId, emoji, roleId });
      setEmoji("");
      notify("Reaction role saved.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not add reaction role.", "error");
    }
  }

  async function remove(row: ReactionRole) {
    try {
      await api.post(`/api/reaction-roles/${row.id}/delete`);
      notify("Reaction role deleted.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not delete reaction role.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Reaction roles"
        description="Members react with an emoji to get a role. The message must already exist, and the Reaction Roles module must be on."
        actions={data && <Badge tone="accent">{data.length} entries</Badge>}
      />

      <Card reveal className="p-5">
        <h2 className="font-display text-lg font-semibold text-ink">Add reaction role</h2>
        <form onSubmit={add} className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-5 lg:items-end">
          <Field label="Channel ID" value={channelId} onChange={(e) => setChannelId(e.target.value)} placeholder="123456789012345678" required />
          <Field label="Message ID" value={messageId} onChange={(e) => setMessageId(e.target.value)} placeholder="123456789012345678" required />
          <Field label="Emoji" value={emoji} onChange={(e) => setEmoji(e.target.value)} placeholder="🎉" maxLength={32} required />
          <Field label="Role ID" value={roleId} onChange={(e) => setRoleId(e.target.value)} placeholder="123456789012345678" required />
          <Button variant="primary" type="submit">
            Add
          </Button>
        </form>
      </Card>

      {error && <Card className="p-5 text-sm text-danger">{error}</Card>}
      {!data && !error && <Loading />}

      {data && (
        <Card className="overflow-hidden">
          {data.length === 0 ? (
            <Empty>No reaction roles configured. Add one above.</Empty>
          ) : (
            <ul className="divide-y divide-rule-soft">
              {data.map((row) => (
                <li key={row.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
                  <span className="grid h-9 w-9 shrink-0 place-items-center rounded-[var(--radius-badge)] border border-rule bg-paper-3 text-lg">{row.emoji}</span>
                  <p className="min-w-0 flex-1 font-mono text-xs text-ink-muted">
                    Channel {row.channelId} · Message {row.messageId} · Role {row.roleId}
                  </p>
                  <Button variant="danger" onClick={() => remove(row)} aria-label={`Delete reaction role ${row.emoji}`}>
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
