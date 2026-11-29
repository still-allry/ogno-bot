import { useMemo, useRef, useState, type CSSProperties } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { AutomodDefaultsDialog, DEFAULT_AUTOMOD_SETTINGS } from "../components/AutomodDefaultsDialog";
import { AutomodRuleDialog } from "../components/AutomodRuleDialog";
import { Dialog } from "../components/Dialog";
import { Badge, Button, Card, Empty, Field, PageHead, Toggle } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import { actionLabel, ruleTypeLabel } from "../lib/automod";
import type { AutomodContext, AutomodRule, AutomodSettings, ModuleItem } from "../lib/types";

const EMPTY_CONTEXT: AutomodContext = { roles: [], channels: [] };

export function AutomodPage() {
  const rules = useApi<AutomodRule[]>("/api/automod/rules");
  const settings = useApi<AutomodSettings>("/api/automod/settings");
  const context = useApi<AutomodContext>("/api/automod/context");
  const modules = useApi<ModuleItem[]>("/api/modules");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, rules.data !== null);

  const [query, setQuery] = useState("");
  const [editing, setEditing] = useState<AutomodRule | null>(null);
  const [creating, setCreating] = useState(false);
  const [defaultsOpen, setDefaultsOpen] = useState(false);
  const [deleting, setDeleting] = useState<AutomodRule | null>(null);
  const [closingDelete, setClosingDelete] = useState(false);

  const module = modules.data?.find((item) => item.key === "automod");

  const visible = useMemo(() => {
    const rows = rules.data ?? [];
    const needle = query.trim().toLowerCase();
    if (!needle) return rows;
    return rows.filter(
      (rule) =>
        rule.name.toLowerCase().includes(needle) ||
        ruleTypeLabel(rule.ruleType).toLowerCase().includes(needle) ||
        rule.description.toLowerCase().includes(needle),
    );
  }, [rules.data, query]);

  async function flipModule(next: boolean) {
    if (!module) return;
    modules.setData((rows) => rows?.map((row) => (row.key === "automod" ? { ...row, enabled: next } : row)) ?? rows);
    try {
      await api.put("/api/modules/automod", { enabled: next });
      notify(`Automod ${next ? "enabled" : "disabled"}.`);
    } catch (err) {
      modules.setData((rows) => rows?.map((row) => (row.key === "automod" ? { ...row, enabled: !next } : row)) ?? rows);
      notify(err instanceof ApiError ? err.message : "Could not update the module.", "error");
    }
  }

  async function flipRule(rule: AutomodRule, next: boolean) {
    rules.setData((rows) => rows?.map((row) => (row.id === rule.id ? { ...row, enabled: next } : row)) ?? rows);
    try {
      await api.put(`/api/automod/rules/${rule.id}/enabled`, { enabled: next });
      notify(`${rule.name} ${next ? "enabled" : "disabled"}.`);
    } catch (err) {
      rules.setData((rows) => rows?.map((row) => (row.id === rule.id ? { ...row, enabled: !next } : row)) ?? rows);
      notify(err instanceof ApiError ? err.message : "Could not update the rule.", "error");
    }
  }

  async function remove() {
    if (!deleting) return;
    try {
      await api.del(`/api/automod/rules/${deleting.id}`);
      notify(`${deleting.name} deleted.`);
      // The confirm sheet leaves on its own path before the page drops it.
      setClosingDelete(true);
      rules.reload();
    } catch (err) {
      notify(err instanceof ApiError ? err.message : "Could not delete the rule.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Automod"
        description="Rules the bot checks on every message. A rule can warn, delete, mute or ban the sender."
        actions={
          <div className="flex items-center gap-3 rounded-[var(--radius-card)] border border-rule bg-paper-2 px-3.5 py-2.5">
            <span className="text-sm font-semibold text-ink-muted">{module?.enabled ? "On" : "Off"}</span>
            <Toggle large label="Automod module" checked={module?.enabled ?? false} onChange={flipModule} disabled={!module} />
          </div>
        }
      />

      <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <div className="flex flex-wrap gap-2">
          <Button variant="primary" onClick={() => setCreating(true)}>
            Create Rule
          </Button>
          <Button onClick={() => setDefaultsOpen(true)}>Manage Default Settings</Button>
        </div>
        <div className="w-full sm:max-w-xs">
          <Field
            label="Search rules"
            type="search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Name, type or keyword"
          />
        </div>
      </div>

      {rules.error && <Card className="p-5 text-sm text-danger">{rules.error}</Card>}
      {!rules.data && !rules.error && <Loading>Loading rules…</Loading>}

      {rules.data && visible.length === 0 && (
        <Card reveal>
          <Empty>{query.trim() ? "No rule matches that search." : "No rules yet. Create one to let the bot act on messages."}</Empty>
        </Card>
      )}

      {rules.data && visible.length > 0 && (
        <div className="stagger-in grid gap-3 lg:grid-cols-2">
          {visible.map((rule, index) => (
            <Card key={rule.id} style={{ "--i": index } as CSSProperties} className="flex flex-col gap-4 p-5">
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <h2 className="font-display text-base font-semibold text-ink">{rule.name}</h2>
                  <p className="mt-1 text-sm text-ink-muted">
                    <span className="font-semibold text-ink">{ruleTypeLabel(rule.ruleType)}</span>
                    {rule.description ? ` · ${rule.description}` : ""}
                  </p>
                </div>
                <Toggle label={`Toggle ${rule.name}`} checked={rule.enabled} onChange={(next) => flipRule(rule, next)} />
              </div>

              <div className="flex flex-wrap items-center gap-2">
                <Badge tone={rule.enabled ? "ok" : "bad"}>{rule.enabled ? "Enabled" : "Disabled"}</Badge>
                <Badge tone="neutral">{actionLabel(rule.action)}</Badge>
              </div>

              <div className="mt-auto flex flex-wrap gap-2 border-t border-rule pt-4">
                <Button onClick={() => setEditing(rule)}>Edit</Button>
                <Button variant="danger" onClick={() => { setClosingDelete(false); setDeleting(rule); }} aria-label={`Delete rule ${rule.name}`}>
                  Delete
                </Button>
              </div>
            </Card>
          ))}
        </div>
      )}

      {(creating || editing) && (
        <AutomodRuleDialog
          rule={editing}
          context={context.data ?? EMPTY_CONTEXT}
          onClose={() => {
            setCreating(false);
            setEditing(null);
          }}
          onSaved={(message) => {
            notify(message);
            rules.reload();
          }}
        />
      )}

      {defaultsOpen && (
        <AutomodDefaultsDialog
          settings={settings.data ?? DEFAULT_AUTOMOD_SETTINGS}
          context={context.data ?? EMPTY_CONTEXT}
          onClose={() => setDefaultsOpen(false)}
          onSaved={(message) => {
            notify(message);
            settings.reload();
          }}
        />
      )}

      {deleting && (
        <Dialog
          open={!closingDelete}
          onClose={() => setDeleting(null)}
          title="Delete rule"
          description={`"${deleting.name}" stops being checked and cannot be restored.`}
          footer={
            <>
              <Button onClick={() => setClosingDelete(true)}>Cancel</Button>
              <Button variant="danger" onClick={remove}>
                Delete rule
              </Button>
            </>
          }
        >
          <p className="text-sm text-ink-muted">The rule is removed from the panel and from the bot.</p>
        </Dialog>
      )}
    </div>
  );
}
