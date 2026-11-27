import { useRef } from "react";
import { api, ApiError } from "../lib/api";
import { Loading } from "../components/Shell";
import { Badge, Card, Empty, PageHead, Toggle } from "../components/ui";
import { useNotify } from "../lib/toast";
import { useApi } from "../lib/useApi";
import { useReveal } from "../lib/useReveal";
import type { ModuleItem } from "../lib/types";

export function ModulesPage() {
  const { data, error, setData } = useApi<ModuleItem[]>("/api/modules");
  const notify = useNotify();
  const root = useRef<HTMLDivElement>(null);
  useReveal(root, data !== null);

  async function flip(item: ModuleItem, next: boolean) {
    // Optimistic: the switch moves now, and rolls back if the server refuses.
    setData((rows) => rows?.map((r) => (r.key === item.key ? { ...r, enabled: next } : r)) ?? rows);
    try {
      await api.put(`/api/modules/${item.key}`, { enabled: next });
      notify(`${item.name} ${next ? "enabled" : "disabled"}.`);
    } catch (err) {
      setData((rows) => rows?.map((r) => (r.key === item.key ? { ...r, enabled: !next } : r)) ?? rows);
      notify(err instanceof ApiError ? err.message : "Could not update module.", "error");
    }
  }

  return (
    <div ref={root} className="space-y-6">
      <PageHead title="Modules" description="Turn feature groups on or off. Changes apply to the bot immediately." actions={data && <Badge tone="accent">{data.length} modules</Badge>} />

      {error && <Card className="p-5 text-sm text-danger">{error}</Card>}
      {!data && !error && <Loading />}

      {data && data.length === 0 && <Card reveal><Empty>No modules found.</Empty></Card>}

      {data && data.length > 0 && (
        <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
          {data.map((item) => (
            <Card key={item.key} reveal className="flex flex-col gap-4 p-5">
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <h2 className="font-display text-base font-semibold text-ink">{item.name}</h2>
                  <p className="mt-1 text-sm text-ink-muted">{item.description}</p>
                </div>
                <Toggle label={`Toggle ${item.name}`} checked={item.enabled} onChange={(next) => flip(item, next)} />
              </div>
              <Badge tone={item.enabled ? "ok" : "bad"}>{item.enabled ? "Enabled" : "Disabled"}</Badge>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
