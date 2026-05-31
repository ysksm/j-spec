# 50 — Internal HTTP API Spec

The API between the React-TS frontend and the Rust backend (web-server, and Tauri's local server).
RPC-style: `POST /api/{domain}.{action}` with a JSON body; JSON response.
SSE for progress streams. A machine-readable contract should be maintained in `50-openapi.yaml`
(create alongside this doc and generate the TS client from it).

## Conventions

- All endpoints are `POST` and accept/return `application/json`, except SSE streams (`GET`).
- Success: HTTP 200 with the response body below.
- Error: non-2xx with `{ "error": { "code": "<CODE>", "message": "<human readable>" } }`.
- The API token (Jira) is **never** returned; redact it.

## Config

### `POST /api/config.get` → `{ config: ConfigSettings }` (token redacted)
### `POST /api/config.update`
Body: partial `ConfigSettings`. → `{ config: ConfigSettings }`
### `POST /api/config.initialize`
Body: `{ endpoint, email, apiToken, dataDir? }` → `{ config: ConfigSettings }`

## Projects

### `POST /api/projects.list` → `{ projects: Project[] }` (with sync status)
### `POST /api/projects.fetch` → `{ projects: Project[] }` (fetch from Jira, merged)
### `POST /api/projects.enable`  Body: `{ key }` → `{ project: Project }`
### `POST /api/projects.disable` Body: `{ key }` → `{ project: Project }`

## Sync

### `POST /api/sync.run`
Body: `{ project?: string, force?: boolean }` (omit project = all enabled) → `{ outcome: SyncOutcome[] }`
### `POST /api/sync.status`
Body: `{ project?: string }` → `{ status: { project, lastSynced, running, lastOutcome }[] }`
### `GET /api/sync.progress`  (SSE)
Streams `SyncProgress` events: `event: progress\ndata: {json}\n\n`. Ends with a `done` event.

## Issues

### `POST /api/issues.search`
Body: `{ project, filters?: { status?, assignee?, priority?, type?, labels?[] }, limit?, offset? }`
→ `{ issues: Issue[], total: number }`
### `POST /api/issues.get`
Body: `{ key }` → `{ issue: Issue }`
### `POST /api/issues.history`
Body: `{ key }` → `{ history: ChangeHistoryEntry[] }`

## Metadata

### `POST /api/metadata.get`
Body: `{ project }` → `{ statuses, priorities, issueTypes, components, fixVersions, labels }`

## SQL

### `POST /api/sql.execute`
Body: `{ project, sql, limit? }` → `{ result: ResultSet }`  (read-oriented; see safety note)
### `POST /api/sql.get-schema`
Body: `{ project }` → `{ tables: { name, columns: { name, type }[] }[] }`

## Static / SPA

- `GET /` and unmatched non-`/api` routes serve the React-TS SPA (`web-server` only).

## Safety

- `sql.execute` runs user SQL through the DuckDB HTTP server; it must be read-oriented. Reject DDL/DML
  where feasible (`74-implementation-pitfalls.md`). Internal filter values (issues.search) are
  parameterized/escaped — never string-concatenated raw user input.

## Versioning of this contract

- Keep `50-openapi.yaml` in lockstep with this file. The frontend's TS types are generated from it,
  so any change here requires regenerating the client (`60-ui-spec.md`).

## Not in v1

`issues.update` (write-back), analytics/sprint/charts/dashboards/git/process/agent/mcp endpoints.
