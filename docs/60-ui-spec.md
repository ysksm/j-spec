# 60 — UI Spec (React-TS)

One React-TS SPA in `frontend/`, served by the **web-server** and loaded by the **Tauri GUI**.
Backend-agnostic: it talks only to the internal HTTP API (`50-http-api-spec.md`).

> This file is the **overview**. For the per-screen detail — every button, input field, option set,
> validation rule, and state — see **`62-screen-spec.md`**.

## Stack

- React + TypeScript + Vite.
- Routing: client-side (e.g. React Router).
- Data fetching: a small typed API client **generated from `50-openapi.yaml`** (single source of types).
- State: keep it simple — server state via a query cache (e.g. TanStack Query); minimal global UI state.
- Styling: pick one (Tailwind recommended) — record the choice in `73`.

## Screens (v1)

| Route | Screen | Purpose | Key API calls |
|-------|--------|---------|---------------|
| `/` | Dashboard | Overview: projects, last sync status | `projects.list`, `sync.status` |
| `/projects` | Projects | List, fetch from Jira, enable/disable | `projects.*` |
| `/sync` | Sync | Trigger sync, live progress | `sync.run`, SSE `sync.progress` |
| `/issues` | Issues | Search + filter + paging; detail drawer | `issues.search/get/history`, `metadata.get` |
| `/sql` | SQL | Query editor, run, results table, schema panel | `sql.execute`, `sql.get-schema` |

## Screen details

### Dashboard
- Cards per enabled project with last-synced time and a quick "Sync" button.

### Projects
- Table of projects; "Fetch from Jira" button; enable/disable toggles.

### Sync
- Select project (or all); "Run" / "Force full sync".
- Live progress via SSE: phase name, processed/total, messages, final outcome.

### Issues
- Filter bar (status / assignee / priority / type / labels) populated from `metadata.get`.
- Paged table; clicking a row opens a detail view with fields + change history (`issues.history`).

### SQL
- Editor (textarea or code editor) + "Run".
- Results rendered as a table; schema sidebar from `sql.get-schema`.
- Show DuckDB errors verbatim.

## Cross-cutting UI

- Global error toast for API errors (`{error:{code,message}}`).
- Loading and empty states for every data view.
- Settings entry to view/update config (`config.get/update`) with the token field redacted.

## API client generation

- Treat `50-openapi.yaml` as the contract. Generate `frontend/src/api/` types/client from it.
- Do not hand-write request/response types that duplicate the OpenAPI schema.

## Detailed spec

The full screen-by-screen specification — app shell, onboarding, dashboard, projects, sync, issues
(list + detail drawer), SQL, settings, with all controls/options/states — lives in `62-screen-spec.md`.

## Not in v1

Kanban, charts, dashboards, reports, git, terminal/process, budget, MCP screens.
