import { useRef } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Card, PageHead, Toggle } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { CommandGroup } from "../lib/types";

export function CommandsPage() {
  const { data, error, setData } = useApi<CommandGroup[]>("/api/commands");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  const total = data?.reduce((sum, g) => sum + g.commands.length, 0) ?? 0;

  function setEnabled(name: string, enabled: boolean) {
    setData(
      (groups) =>
        groups?.map((g) => ({
          ...g,
          commands: g.commands.map((c) => (c.name === name ? { ...c, enabled } : c)),
        })) ?? groups,
    );
  }

  async function flip(name: string, next: boolean) {
    setEnabled(name, next);
    try {
      await api.put(`/api/commands/${name}`, { enabled: next });
    } catch (err) {
      setEnabled(name, !next);
      notify(err instanceof ApiError ? err.message : "Could not update command.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead
        title="Commands"
        description="Toggle slash commands. A disabled command replies with a clear message and never runs."
        actions={<Badge tone="accent">{total} commands</Badge>}
      />

      {error && <Card className="p-5 text-sm text-danger">{error}</Card>}
      {!data && !error && <Loading />}

      {data?.map((group) => (
        <Card key={group.category} className="overflow-hidden">
          <div className="flex items-center justify-between border-b border-rule px-5 py-3.5">
            <h2 className="font-display text-base font-semibold text-ink">{group.category}</h2>
            <Badge>{group.commands.length} commands</Badge>
          </div>
          <ul className="divide-y divide-rule-soft">
            {group.commands.map((command) => (
              <li key={command.name} className="flex items-center justify-between gap-4 px-5 py-3">
                <div className="flex min-w-0 items-center gap-3">
                  <span className="grid h-8 w-8 shrink-0 place-items-center rounded-[var(--radius-badge)] border border-rule bg-paper-3 font-mono text-sm text-accent">/</span>
                  <div className="min-w-0">
                    <div className="flex items-center gap-2">
                      <span className="truncate font-mono text-sm font-semibold text-ink">{command.name}</span>
                      <Badge tone={command.enabled ? "ok" : "bad"}>{command.enabled ? "on" : "off"}</Badge>
                    </div>
                    <p className="truncate text-sm text-ink-muted">{command.description}</p>
                  </div>
                </div>
                <Toggle label={`Toggle /${command.name}`} checked={command.enabled} onChange={(next) => flip(command.name, next)} />
              </li>
            ))}
          </ul>
        </Card>
      ))}
    </div>
  );
}
