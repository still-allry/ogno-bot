import { useEffect, useState, type FormEvent } from "react";
import { api, ApiError } from "../lib/api";
import { Dialog } from "./Dialog";
import { Button, Field, Select, TextArea } from "./ui";
import { ACTIONS, RULE_TYPES, action, ruleType } from "../lib/automod";
import type { AutomodContext, AutomodRule } from "../lib/types";

interface Draft {
  name: string;
  ruleType: string;
  action: string;
  affectedRoles: string[];
  ignoredRoles: string[];
  affectedChannels: string[];
  ignoredChannels: string[];
  logChannelId: string;
  customResponse: string;
  keywords: string[];
  threshold: number;
}

const EMPTY: Draft = {
  name: "",
  ruleType: "all_caps",
  action: "delete",
  affectedRoles: [],
  ignoredRoles: [],
  affectedChannels: [],
  ignoredChannels: [],
  logChannelId: "",
  customResponse: "",
  keywords: [],
  threshold: 12,
};

function toDraft(rule: AutomodRule): Draft {
  const type = ruleType(rule.ruleType);
  return {
    name: rule.name,
    ruleType: rule.ruleType,
    action: rule.action,
    affectedRoles: rule.affectedRoles,
    ignoredRoles: rule.ignoredRoles,
    affectedChannels: rule.affectedChannels,
    ignoredChannels: rule.ignoredChannels,
    logChannelId: rule.logChannelId,
    customResponse: rule.customResponse,
    keywords: rule.keywords,
    // A stored 0 means "use the built in default", so show that number.
    threshold: rule.threshold > 0 ? rule.threshold : (type?.defaultValue ?? 0),
  };
}

/** Disclosure with a checkbox list. Used for the role and channel pickers. */
function Picker({
  label,
  options,
  selected,
  onChange,
  emptyText,
}: {
  label: string;
  options: { id: string; name: string }[];
  selected: string[];
  onChange: (next: string[]) => void;
  emptyText: string;
}) {
  const names = selected
    .map((id) => options.find((option) => option.id === id)?.name ?? id)
    .filter(Boolean);

  return (
    <details className="group rounded-[var(--radius-control)] border border-edge bg-paper-3">
      <summary className="pressable flex min-h-11 items-center justify-between gap-2 px-3.5 py-2.5 text-sm font-semibold text-ink-muted hover:text-ink">
        {label}
        <span className="flex items-center gap-2 text-xs font-normal text-ink-dim">
          {selected.length > 0 ? `${selected.length} selected` : "Any"}
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8} className="accordion-chevron h-4 w-4" aria-hidden>
            <path d="M9 6l6 6-6 6" />
          </svg>
        </span>
      </summary>
      <div className="max-h-56 overflow-y-auto border-t border-edge px-3.5 py-3">
        {options.length === 0 ? (
          <p className="text-xs text-ink-dim">{emptyText}</p>
        ) : (
          <ul className="space-y-1">
            {options.map((option) => (
              <li key={option.id}>
                <label className="flex min-h-11 items-center gap-2.5 rounded-[var(--radius-control)] px-2 text-sm text-ink hover:bg-paper-2">
                  <input
                    type="checkbox"
                    className="h-4 w-4 accent-[var(--color-accent-strong)]"
                    checked={selected.includes(option.id)}
                    onChange={(event) =>
                      onChange(
                        event.target.checked
                          ? [...selected, option.id]
                          : selected.filter((id) => id !== option.id),
                      )
                    }
                  />
                  <span className="truncate">{option.name}</span>
                </label>
              </li>
            ))}
          </ul>
        )}
        {names.length > 0 && (
          <p className="mt-2 truncate border-t border-rule pt-2 text-xs text-ink-dim">{names.join(", ")}</p>
        )}
      </div>
    </details>
  );
}

function Section({ title, hint, children, open = false }: { title: string; hint: string; children: React.ReactNode; open?: boolean }) {
  return (
    <details className="group border-b border-rule last:border-b-0" open={open}>
      <summary className="pressable flex min-h-11 items-center justify-between gap-3 py-3 text-sm font-semibold text-ink hover:text-accent">
        <span>{title}</span>
        <span className="flex items-center gap-3">
          <span className="hidden text-xs font-normal text-ink-dim sm:inline">{hint}</span>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.8} className="accordion-chevron h-4 w-4 text-ink-dim" aria-hidden>
            <path d="M9 6l6 6-6 6" />
          </svg>
        </span>
      </summary>
      <div className="space-y-4 pb-4">{children}</div>
    </details>
  );
}

export function AutomodRuleDialog({
  rule,
  context,
  onClose,
  onSaved,
}: {
  rule: AutomodRule | null;
  context: AutomodContext;
  onClose: () => void;
  onSaved: (message: string) => void;
}) {
  const [draft, setDraft] = useState<Draft>(() => (rule ? toDraft(rule) : EMPTY));
  const [keywordsText, setKeywordsText] = useState(() => (rule ? rule.keywords.join("\n") : ""));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [closing, setClosing] = useState(false);

  useEffect(() => {
    setDraft(rule ? toDraft(rule) : EMPTY);
    setKeywordsText(rule ? rule.keywords.join("\n") : "");
    setError(null);
  }, [rule]);

  const info = ruleType(draft.ruleType);
  const selectedAction = action(draft.action);

  function patch(next: Partial<Draft>) {
    setDraft((current) => ({ ...current, ...next }));
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    const name = draft.name.trim();
    if (!name) {
      setError("Give the rule a name.");
      return;
    }
    const keywords = keywordsText
      .split("\n")
      .map((word) => word.trim())
      .filter(Boolean);
    if (draft.ruleType === "bad_words" && keywords.length === 0) {
      setError("Add at least one word to watch.");
      return;
    }
    setBusy(true);
    setError(null);
    const body = { ...draft, name, description: info?.description ?? "", keywords };
    try {
      if (rule) {
        await api.put(`/api/automod/rules/${rule.id}`, body);
        onSaved("Rule updated.");
      } else {
        await api.post("/api/automod/rules", body);
        onSaved("Rule created.");
      }
      // The sheet leaves on its own path. The parent unmounts it when the
      // dialog reports the close.
      setClosing(true);
    } catch (err) {
      setError(err instanceof ApiError ? err.message : "Could not save the rule.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <Dialog
      open={!closing}
      onClose={onClose}
      title={rule ? "Edit rule" : "Create rule"}
      description={rule ? "Changes apply to the next message the bot reads." : "The bot checks every new message against this rule."}
      footer={
        <>
          <Button onClick={() => setClosing(true)} disabled={busy}>
            Cancel
          </Button>
          <Button variant="primary" type="submit" form="automod-rule-form" disabled={busy}>
            {busy ? "Saving…" : rule ? "Save rule" : "Create rule"}
          </Button>
        </>
      }
    >
      <form id="automod-rule-form" onSubmit={save} className="space-y-2">
        {error && <p role="alert" className="mb-2 rounded-[var(--radius-control)] border border-danger/30 bg-danger/10 px-3 py-2 text-sm text-danger">{error}</p>}

        <div className="accordion">
          <Section title="Basics" hint="Name and what to catch" open>
            <Field label="Name" value={draft.name} onChange={(e) => patch({ name: e.target.value })} placeholder="No caps in chat" maxLength={60} required data-autofocus />
            <Select
              label="Rule Type"
              value={draft.ruleType}
              onChange={(e) => {
                const next = ruleType(e.target.value);
                patch({ ruleType: e.target.value, threshold: next?.defaultValue ?? 0 });
              }}
            >
              {RULE_TYPES.map((item) => (
                <option key={item.key} value={item.key}>
                  {item.label}
                </option>
              ))}
            </Select>
            <p className="text-xs text-ink-dim">{info?.description}</p>
            {info?.parameter === "keywords" && (
              <TextArea
                label={info.parameterLabel}
                hint={info.parameterHint}
                value={keywordsText}
                onChange={(e) => setKeywordsText(e.target.value)}
                placeholder={draft.ruleType === "links" ? "example.com" : "one word per line"}
              />
            )}
            {info?.parameter === "threshold" && (
              <Field
                label={info.parameterLabel}
                hint={info.parameterHint}
                type="number"
                min={1}
                max={100000}
                value={draft.threshold}
                onChange={(e) => patch({ threshold: Math.max(1, Number(e.target.value) || 1) })}
              />
            )}
          </Section>

          <Section title="Actions" hint="What happens on a hit">
            <Select label="Action" value={draft.action} onChange={(e) => patch({ action: e.target.value })}>
              {ACTIONS.map((item) => (
                <option key={item.key} value={item.key}>
                  {item.label}
                </option>
              ))}
            </Select>
            <p className="text-xs text-ink-dim">{selectedAction?.description}</p>
          </Section>

          <Section title="Permissions" hint="Who and where the rule applies">
            <div className="grid gap-3 sm:grid-cols-2">
              <Picker
                label="Affected Roles"
                options={context.roles}
                selected={draft.affectedRoles}
                onChange={(next) => patch({ affectedRoles: next })}
                emptyText="No roles loaded. The bot needs the Manage Roles permission."
              />
              <Picker
                label="Ignored Roles"
                options={context.roles}
                selected={draft.ignoredRoles}
                onChange={(next) => patch({ ignoredRoles: next })}
                emptyText="No roles loaded."
              />
              <Picker
                label="Affected Channels"
                options={context.channels}
                selected={draft.affectedChannels}
                onChange={(next) => patch({ affectedChannels: next })}
                emptyText="No channels loaded. The bot needs the View Channels permission."
              />
              <Picker
                label="Ignored Channels"
                options={context.channels}
                selected={draft.ignoredChannels}
                onChange={(next) => patch({ ignoredChannels: next })}
                emptyText="No channels loaded."
              />
            </div>
          </Section>

          <Section title="Additional Options" hint="Log channel and reply">
            <Select label="Log Channel" value={draft.logChannelId} onChange={(e) => patch({ logChannelId: e.target.value })}>
              <option value="">Use the default log channel</option>
              {context.channels.map((channel) => (
                <option key={channel.id} value={channel.id}>
                  {channel.name}
                </option>
              ))}
            </Select>
            <TextArea
              label="Custom Response"
              hint="Sent in the channel where the message broke the rule. {user} becomes a mention, {reason} the reason."
              value={draft.customResponse}
              onChange={(e) => patch({ customResponse: e.target.value })}
              placeholder="{user}, please keep it calm here."
              maxLength={1000}
            />
          </Section>
        </div>
      </form>
    </Dialog>
  );
}
