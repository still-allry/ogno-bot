import { useEffect, useRef, useState, type FormEvent } from "react";
import { Link } from "react-router";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Button, Card, Field, PageHead, TextArea } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { ServerConfig } from "../lib/types";

interface Draft {
  welcomeChannel: string;
  logChannel: string;
  welcomeMessage: string;
  autoroles: string;
  lockdownChannels: string;
}

const splitIds = (raw: string) => raw.split(",").map((s) => s.trim()).filter(Boolean);

export function ConfigPage() {
  const { data, error, reload } = useApi<ServerConfig>("/api/config");
  const [draft, setDraft] = useState<Draft | null>(null);
  const [saving, setSaving] = useState(false);
  const notify = useNotify();
  const root = useRef<HTMLFormElement>(null);
  useReveal(root, data !== null);

  useEffect(() => {
    if (!data) return;
    setDraft({
      welcomeChannel: data.welcomeChannel,
      logChannel: data.logChannel,
      welcomeMessage: data.welcomeMessage,
      autoroles: data.autoroles.join(", "),
      lockdownChannels: data.lockdownChannels.join(", "),
    });
  }, [data]);

  if (error) return <Card className="p-5 text-sm text-danger">{error}</Card>;
  if (!draft) return <Loading />;

  function set<K extends keyof Draft>(key: K, value: string) {
    setDraft((current) => (current ? { ...current, [key]: value } : current));
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    setSaving(true);
    try {
      await api.put("/api/config", {
        welcomeChannel: draft!.welcomeChannel.trim(),
        logChannel: draft!.logChannel.trim(),
        welcomeMessage: draft!.welcomeMessage,
        autoroles: splitIds(draft!.autoroles),
        lockdownChannels: splitIds(draft!.lockdownChannels),
      });
      notify("Config saved.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not save config.", "error");
    } finally {
      setSaving(false);
    }
  }

  return (
    <form ref={root} onSubmit={save} className="space-y-6">
      <PageHead
        title="Server config"
        description="Where the bot posts, what it greets with, and which roles and channels it touches."
        actions={
          <Button variant="primary" type="submit" disabled={saving}>
            {saving ? "Saving…" : "Save config"}
          </Button>
        }
      />

      <div className="grid gap-4 lg:grid-cols-2">
        <Card reveal className="space-y-4 p-5">
          <h2 className="font-display text-lg font-semibold text-ink">Channels and welcome</h2>
          <Field label="Welcome channel ID" value={draft.welcomeChannel} onChange={(e) => set("welcomeChannel", e.target.value)} placeholder="123456789012345678" />
          <Field label="Log channel ID" value={draft.logChannel} onChange={(e) => set("logChannel", e.target.value)} placeholder="123456789012345678" />
          <TextArea
            label="Welcome message"
            value={draft.welcomeMessage}
            onChange={(e) => set("welcomeMessage", e.target.value)}
            rows={3}
            hint="Placeholders: {user} and {server}."
          />
        </Card>

        <div className="space-y-4">
          <Card reveal className="space-y-4 p-5">
            <h2 className="font-display text-lg font-semibold text-ink">Autoroles on join</h2>
            <Field
              label="Role IDs"
              value={draft.autoroles}
              onChange={(e) => set("autoroles", e.target.value)}
              placeholder="123456789012345678, 987654321098765432"
              hint="Requires the Welcome module. The bot needs Manage Roles and must sit above these roles."
            />
          </Card>

          <Card reveal className="space-y-4 p-5">
            <h2 className="font-display text-lg font-semibold text-ink">Lockdown channels</h2>
            <Field
              label="Channel IDs"
              value={draft.lockdownChannels}
              onChange={(e) => set("lockdownChannels", e.target.value)}
              placeholder="123456789012345678, 987654321098765432"
              hint="Used by /lockdown. Leave empty to affect every text channel."
            />
            <p className="text-sm text-ink-muted">
              Need to switch things off? <Link to="/modules" className="text-accent hover:underline">Modules</Link> and{" "}
              <Link to="/commands" className="text-accent hover:underline">Commands</Link> control what runs.
            </p>
          </Card>
        </div>
      </div>
    </form>
  );
}
