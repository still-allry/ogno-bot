import { useEffect, useRef, useState, type FormEvent } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Button, Card, Field, PageHead, Select, Toggle } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { Settings } from "../lib/types";

export function SettingsPage() {
  const { data, error, reload } = useApi<Settings>("/api/settings");
  const [draft, setDraft] = useState<Settings | null>(null);
  const [managers, setManagers] = useState("");
  const [saving, setSaving] = useState(false);
  const notify = useNotify();
  const root = useRef<HTMLFormElement>(null);
  useReveal(root, data !== null);

  useEffect(() => {
    if (!data) return;
    setDraft(data);
    setManagers(data.managerRoles.join(", "));
  }, [data]);

  if (error) return <Card className="p-5 text-sm text-danger">{error}</Card>;
  if (!draft) return <Loading />;

  function update<K extends keyof Settings>(key: K, value: Settings[K]) {
    setDraft((current) => (current ? { ...current, [key]: value } : current));
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    setSaving(true);
    try {
      await api.put("/api/settings", {
        ...draft,
        managerRoles: managers.split(",").map((r) => r.trim()).filter(Boolean),
      });
      notify("Settings saved.");
      reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not save settings.", "error");
    } finally {
      setSaving(false);
    }
  }

  return (
    <form ref={root} onSubmit={save} className="space-y-6">
      <PageHead
        title="Bot settings"
        description="How the bot presents itself, who manages it, and global behaviour."
        actions={
          <Button variant="primary" type="submit" disabled={saving}>
            {saving ? "Saving…" : "Save settings"}
          </Button>
        }
      />

      <div className="grid gap-4 lg:grid-cols-2">
        <Card reveal className="space-y-4 p-5">
          <h2 className="font-display text-lg font-semibold text-ink">Identity</h2>
          <Field label="Bot nickname" value={draft.nickname} onChange={(e) => update("nickname", e.target.value)} placeholder="Ogno Agent" />
          <Field label="Timezone" value={draft.timezone} onChange={(e) => update("timezone", e.target.value)} placeholder="UTC" />
          <Select label="Server language" value={draft.language} onChange={(e) => update("language", e.target.value)}>
            <option value="en">English</option>
            <option value="id">Bahasa Indonesia</option>
          </Select>
          <Field
            label="Command prefix"
            value="/"
            readOnly
            disabled
            hint="Slash commands only. Prefix commands are disabled."
          />
        </Card>

        <Card reveal className="space-y-4 p-5">
          <h2 className="font-display text-lg font-semibold text-ink">Managers and channels</h2>
          <Field
            label="Manager role IDs"
            value={managers}
            onChange={(e) => setManagers(e.target.value)}
            placeholder="123456789012345678, 987654321098765432"
            hint="Comma separated. Members with these roles can manage the bot."
          />
          <Field label="Updates channel ID" value={draft.updatesChannel} onChange={(e) => update("updatesChannel", e.target.value)} placeholder="123456789012345678" />

          <div className="flex items-start justify-between gap-4 rounded-[var(--radius-control)] border border-rule bg-paper-3 p-4">
            <div>
              <p className="text-sm font-semibold text-ink">Disable warnings for disabled modules</p>
              <p className="mt-1 text-xs text-ink-dim">Stay quiet when a command or module is switched off.</p>
            </div>
            <Toggle label="Disable warnings for disabled modules" checked={draft.disableWarnings} onChange={(v) => update("disableWarnings", v)} />
          </div>
        </Card>
      </div>
    </form>
  );
}
