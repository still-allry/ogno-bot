import { useEffect, useState, type FormEvent } from "react";
import { api, ApiError } from "../lib/api";
import { Dialog } from "./Dialog";
import { Button, Field, Select, Toggle } from "./ui";
import { ACTIONS } from "../lib/automod";
import type { AutomodContext, AutomodSettings } from "../lib/types";

const FALLBACK: AutomodSettings = {
  defaultAction: "delete",
  defaultLogChannelId: "",
  muteDuration: 600,
  deleteMessage: true,
  ignoreBots: true,
  ignoreStaff: true,
  maxWarnings: 3,
};

export function AutomodDefaultsDialog({
  settings,
  context,
  onClose,
  onSaved,
}: {
  settings: AutomodSettings;
  context: AutomodContext;
  onClose: () => void;
  onSaved: (message: string) => void;
}) {
  const [draft, setDraft] = useState<AutomodSettings>(settings);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [closing, setClosing] = useState(false);

  useEffect(() => {
    setDraft(settings);
    setError(null);
  }, [settings]);

  function patch(next: Partial<AutomodSettings>) {
    setDraft((current) => ({ ...current, ...next }));
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await api.put("/api/automod/settings", draft);
      onSaved("Default settings saved.");
      // The sheet leaves on its own path. The parent unmounts it when the
      // dialog reports the close.
      setClosing(true);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Could not save the settings.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      open={!closing}
      onClose={onClose}
      title="Default settings"
      description="Applies to every automod rule in this server."
      footer={
        <>
          <Button onClick={() => setClosing(true)} disabled={busy}>
            Cancel
          </Button>
          <Button variant="primary" type="submit" form="automod-settings-form" disabled={busy}>
            {busy ? "Saving…" : "Save settings"}
          </Button>
        </>
      }
    >
      <form id="automod-settings-form" onSubmit={save} className="space-y-4">
        {error && <p role="alert" className="rounded-[var(--radius-control)] border border-danger/30 bg-danger/10 px-3 py-2 text-sm text-danger">{error}</p>}

        <Select label="Default action" value={draft.defaultAction} onChange={(e) => patch({ defaultAction: e.target.value })} data-autofocus>
          {ACTIONS.map((item) => (
            <option key={item.key} value={item.key}>
              {item.label}
            </option>
          ))}
        </Select>

        <Select label="Default log channel" value={draft.defaultLogChannelId} onChange={(e) => patch({ defaultLogChannelId: e.target.value })}>
          <option value="">Use the server log channel</option>
          {context.channels.map((channel) => (
            <option key={channel.id} value={channel.id}>
              {channel.name}
            </option>
          ))}
        </Select>

        <Field
          label="Mute duration in seconds"
          hint="How long automute and instant mute keep a member muted."
          type="number"
          min={60}
          max={86400}
          value={draft.muteDuration}
          onChange={(e) => patch({ muteDuration: Number(e.target.value) || 0 })}
        />

        <Field
          label="Warnings before mute"
          hint="How many active warnings trigger a mute. Zero turns the escalation off."
          type="number"
          min={0}
          max={20}
          value={draft.maxWarnings}
          onChange={(e) => patch({ maxWarnings: Number(e.target.value) || 0 })}
        />

        <ul className="space-y-2 rounded-[var(--radius-control)] border border-rule bg-paper-3 px-3.5 py-3">
          {(
            [
              ["deleteMessage", "Delete the offending message", "Every action removes the message, even a warning."],
              ["ignoreBots", "Ignore bots", "Messages from bot accounts are never checked."],
              ["ignoreStaff", "Ignore staff", "Members with moderator permissions are never checked."],
            ] as const
          ).map(([key, label, hint]) => (
            <li key={key} className="flex items-start justify-between gap-4 py-1">
              <span className="min-w-0">
                <span className="block text-sm font-semibold text-ink">{label}</span>
                <span className="block text-xs text-ink-dim">{hint}</span>
              </span>
              <Toggle label={label} checked={draft[key]} onChange={(next) => patch({ [key]: next })} />
            </li>
          ))}
        </ul>
      </form>
    </Dialog>
  );
}

export { FALLBACK as DEFAULT_AUTOMOD_SETTINGS };
