// Typed client for the internal HTTP API (docs/50-http-api-spec.md).
// All endpoints are POST /api/{domain}.{action} with a JSON body, except SSE (GET).

export interface Project {
  key: string;
  id: string;
  name: string;
  enabled: boolean;
  lastSynced: string | null;
}

export interface Issue {
  id: string;
  key: string;
  projectId: string;
  summary: string;
  status: string;
  issueType: string;
  assignee: string | null;
  priority: string | null;
  storyPoints: number | null;
  labels: string[];
  createdAt: string;
  updatedAt: string;
}

export interface ColumnMeta {
  name: string;
  type: string;
}

export interface ResultSet {
  columns: ColumnMeta[];
  rows: unknown[][];
}

export interface SyncProgress {
  project: string;
  phase: string;
  processed: number;
  total: number | null;
  message: string;
}

async function call<T>(action: string, body: unknown = {}): Promise<T> {
  const res = await fetch(`/api/${action}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: { message: res.statusText } }));
    throw new Error(err?.error?.message ?? `request failed: ${action}`);
  }
  return res.json() as Promise<T>;
}

export const api = {
  configGet: () => call<{ config: unknown }>("config.get"),
  projectsList: () => call<{ projects: Project[] }>("projects.list"),
  projectsFetch: () => call<{ projects: Project[] }>("projects.fetch"),
  projectsEnable: (key: string) => call<{ project: Project }>("projects.enable", { key }),
  projectsDisable: (key: string) => call<{ project: Project }>("projects.disable", { key }),
  syncRun: (project?: string, force = false) =>
    call<{ outcome: unknown[] }>("sync.run", { project, force }),
  issuesSearch: (project: string, limit = 50) =>
    call<{ issues: Issue[]; total: number }>("issues.search", { project, limit }),
  sqlExecute: (project: string, sql: string, limit?: number) =>
    call<{ result: ResultSet }>("sql.execute", { project, sql, limit }),
  sqlSchema: (project: string) =>
    call<{ tables: { name: string; columns: ColumnMeta[] }[] }>("sql.get-schema", { project }),
};

/// Subscribe to the sync progress SSE stream.
export function streamSyncProgress(
  project: string | undefined,
  onProgress: (p: SyncProgress) => void,
  onDone: () => void,
): () => void {
  const q = project ? `?project=${encodeURIComponent(project)}` : "";
  const es = new EventSource(`/api/sync.progress${q}`);
  es.addEventListener("progress", (e) => onProgress(JSON.parse((e as MessageEvent).data)));
  es.addEventListener("done", () => {
    es.close();
    onDone();
  });
  return () => es.close();
}
