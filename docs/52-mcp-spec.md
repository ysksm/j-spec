# 52 — MCP Server Spec

> **Phase: v5.** MCP is a later-phase feature (see `11-feature-list.md`). This document specifies the
> design now so it can be built later without re-deciding the contract. Several tools depend on
> features delivered in earlier phases (SQL analytics = v1, saved objects/charts/dashboards = v3);
> by the time MCP is built (v5) those backing features exist.

## Purpose

Expose go-jira-rs data and saved objects to AI assistants/agents through the **Model Context Protocol
(MCP)**, so an LLM can query the local DuckDB store, inspect schema, and manage saved queries/charts/
dashboards on the user's behalf — without direct database access.

The MCP server is a thin protocol adapter: it validates a tool call, then delegates to the same core
services the HTTP API and CLI use. It never talks to DuckDB except through the DuckDB HTTP client
(`22-duckdb-http-interface.md`).

## Transport & protocol

- **Protocol**: JSON-RPC 2.0, following the Model Context Protocol specification.
- **Transport**: Streamable HTTP. Single endpoint, mounted at **`POST /mcp`** (and `/mcp/*`) on the
  Rust web-server (and, for the desktop app, on Tauri's embedded local server — see `61-gui-tauri-spec.md`).
- **Stateless**: each request is self-contained; the server keeps no required per-connection session
  state. (Caller identity is carried per request — see "Caller identity".)
- **Protocol version**: pin a specific MCP protocol revision at implementation time and record it here.
- **Content type**: `application/json` for requests/responses; the server may stream responses where
  the transport calls for it.

## MCP lifecycle methods

The server implements the standard MCP methods:

| Method | Purpose |
|--------|---------|
| `initialize` | Handshake; returns server info + capabilities (advertises `tools`). |
| `tools/list` | Returns the tool catalog (names, descriptions, JSON-Schema input). |
| `tools/call` | Invokes a tool by name with arguments; returns its result. |

Only the **tools** capability is advertised in v5 (no resources/prompts unless added later).

## Authentication & binding

- The server binds to **localhost** by default (same trust posture as the rest of the stack).
- A **bearer token** gates access: clients send `Authorization: Bearer <token>`. The token is read from
  configuration (`settings.json` → `mcp.token`). If MCP is disabled in config, `/mcp` returns 404/disabled.
- Never bind `0.0.0.0` by default; document any remote exposure as an explicit opt-in with its risks.

## Tool catalog

All tools delegate to core services. "Backing phase" = the phase that delivers the underlying feature;
the tool ships in v5 regardless. R = read-only, W = mutates saved objects.

| Tool | R/W | Backing | Description |
|------|-----|---------|-------------|
| `projects_list` | R | v1 | List configured projects + sync status. |
| `schema_get` | R | v1 | Tables + columns for a project's DuckDB (and the workspace DB). |
| `data_query` | R | v1 | Run a **SELECT-only** SQL query against a project DB. Row-capped. Supports `:param` binding. |
| `data_summary` | R | v1 | Lightweight stats: row counts per table / simple aggregates for a project. |
| `query_list` | R | v3 | List saved queries (workspace DB). |
| `query_get` | R | v3 | Get one saved query by id. |
| `query_save` | W | v3 | Create/update a saved query (name, description, SQL with `:param`). |
| `query_delete` | W | v3 | Delete a saved query. |
| `chart_list` | R | v3 | List saved charts. |
| `chart_get` | R | v3 | Get one chart (config + bound query). |
| `chart_save` | W | v3 | Create/update a chart. |
| `chart_delete` | W | v3 | Delete a chart. |
| `dashboard_list` | R | v3 | List dashboards. |
| `dashboard_get` | R | v3 | Get one dashboard (layout). |
| `dashboard_save` | W | v3 | Create/update a dashboard. |
| `dashboard_delete` | W | v3 | Delete a dashboard. |
| `task_complete` | — | v5 | Signal the UI/agent host that the agent finished a unit of work. |

> Scope note: if any backing feature (e.g. saved objects) is descoped, drop the corresponding tools and
> `log`/document the reduced catalog rather than shipping tools that 500.

## Tool details (representative)

### `data_query` (read-only SQL)
- **Input** (JSON Schema):
  ```json
  {
    "type": "object",
    "required": ["project", "sql"],
    "properties": {
      "project": { "type": "string", "description": "project key" },
      "sql":     { "type": "string", "description": "a single SELECT statement" },
      "params":  { "type": "object", "description": "named values for :param placeholders" },
      "limit":   { "type": "integer", "description": "max rows (default 1000, hard cap enforced)" }
    }
  }
  ```
- **Behavior**: validate the statement is read-only (SELECT/CTE only; reject DDL/DML — see Safety),
  bind `:param` values, run via the DuckDB HTTP client, return up to `limit` rows.
- **Output**: `{ columns: [{name,type}], rows: [[...]], rowCount, truncated: bool }`.

### `schema_get`
- **Input**: `{ project: string, includeWorkspace?: boolean }`.
- **Output**: `{ tables: [{ name, columns: [{name, type}] }] }`. Mirrors `sql.get-schema`
  (`50-http-api-spec.md`).

### `data_summary`
- **Input**: `{ project: string, tables?: string[] }`.
- **Output**: per-table `{ name, rowCount }` plus a few cheap aggregates (e.g. issue count by status).
  Implemented as bounded SELECTs; never a full scan dump.

### `projects_list`
- **Input**: `{}` → **Output**: `{ projects: Project[] }` (same shape as `projects.list`).

### Saved-object CRUD (`query_*`, `chart_*`, `dashboard_*`)
- Delegate 1:1 to the workspace service used by the HTTP API (`50-http-api-spec.md`, v3 endpoints).
- `*_save` inputs carry the object body (name, description, SQL/config/layout); `*_get`/`*_delete`
  take an `id`; `*_list` take `{}`.

### `task_complete`
- **Input**: `{ message?: string, status?: "success" | "error", detail?: object }`.
- **Behavior**: emits an event on the event bus so the UI/agent host can react. No data mutation.

## Parameter binding (`:param`)

- Saved queries and `data_query` support named placeholders `:name`.
- The server binds `params` values safely (parameterized / properly escaped). Raw string concatenation
  of caller input into SQL is forbidden (`74-implementation-pitfalls.md`).

## Safety

- **Read-only data access**: `data_query`/`data_summary` accept only SELECT/CTE; reject `INSERT/UPDATE/
  DELETE/DROP/ALTER/CREATE/ATTACH/COPY ... TO` etc. The authoritative guard is server-side.
- **Row caps**: enforce a hard maximum row count (default 1000) regardless of requested `limit`; set
  `truncated: true` when capped.
- **Localhost + bearer token**: as above.
- **Saved-object writes** (`*_save`/`*_delete`) are the only mutating tools and touch only the workspace
  DB, never issue/sync data.
- **Error passthrough**: return DuckDB/service errors as MCP tool errors with a clear message; never leak
  the bearer token or secrets.

## Caller identity

- Each call may carry a caller identity (e.g. `source` = an agent/session id, plus `sessionId`) via
  request metadata. The server records it for audit/logging but does not require server-side session
  state (stateless transport).

## Relationship to the rest of the system

```
AI agent ──MCP (JSON-RPC/HTTP)──> /mcp handler ──> core services ──DuckDB HTTP──> DuckDB
                                                  └─> workspace service (saved objects)
```

- The `/mcp` handler is a sibling of the `/api/*` handlers in `crates/web-server` (and mirrored in
  `crates/tauri-app`). It reuses the exact same core services — no duplicated query logic.
- It uses the DuckDB HTTP client only (`22-duckdb-http-interface.md`); it does not link DuckDB.

## Configuration (`settings.json`)

```jsonc
{
  "mcp": {
    "enabled": false,        // off by default; enable to expose /mcp
    "token": "***"           // bearer token; redacted in config.get / config show
  }
}
```

- When `enabled` is false, `/mcp` is not mounted (or returns disabled).
- `mcp.token` is a secret: redact it everywhere config is surfaced (same rule as `jira.apiToken`).

## Testing

- Unit: tool input-schema validation; read-only SQL guard (accept SELECT/CTE, reject DDL/DML);
  `:param` binding incl. injection attempts.
- Integration: drive `initialize` → `tools/list` → `tools/call` over HTTP against a seeded DuckDB
  (via the DuckDB HTTP server) and the mock data; verify `data_query` row caps and `schema_get` output.
- Auth: requests without/with wrong bearer token are rejected; disabled config → `/mcp` unavailable.

## Out of scope (even at v5, unless later added)

- MCP resources/prompts capabilities (only `tools` in v5).
- Write-back to Jira via MCP.
- Launching external agent processes (that is the separate process-runner/agent feature, v4+).

## Traceability

This feature is the `AI / MCP` row in `11-feature-list.md` (v5). Its data tools reuse `sql.execute`/
`sql.get-schema` semantics (`50-http-api-spec.md`); its saved-object tools reuse the v3 workspace
endpoints; storage/SQL go through `22-duckdb-http-interface.md`.
