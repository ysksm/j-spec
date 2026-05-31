# 22 — DuckDB HTTP Interface (core design)

This is the defining architectural decision of the project. **All SQL is executed by sending it to a
DuckDB HTTP server over REST.** Rust never links `libduckdb`.

## Why

- **Compile time**: linking `libduckdb` (a large C++ library) dominates Rust build time and complicates
  cross-compilation. Removing it keeps `cargo build` fast.
- **Process isolation**: one DuckDB process can serve all local frontends (CLI/GUI/Web) and is the single
  writer, simplifying concurrency.
- **Uniformity**: the same REST client works from Rust and (if ever needed) directly from TS.

## The DuckDB httpserver extension

DuckDB's `httpserver` community extension exposes an HTTP endpoint that accepts SQL and returns results.
We start a DuckDB instance with this extension loaded and bound to a local port.

Startup (conceptual — confirm exact flags against the installed extension version during task 2):

```sql
INSTALL httpserver FROM community;
LOAD httpserver;
SELECT httpserver_start('127.0.0.1', 9999, '<token>');
```

- Bind to **localhost only**.
- Use an **auth token** (random per process) passed by clients in an `Authorization` header.
- One server process; databases are attached/opened as needed (see "per-project databases").

> Implementation note: the exact start mechanism (CLI invocation vs. embedded bootstrap) and the
> request/response JSON shape must be pinned down in **task 2** and documented back here as the
> single source of truth. Treat the snippets here as the contract to verify, not yet verified.

## Request / response contract (to implement & verify in task 2)

- **Request**: `POST http://127.0.0.1:<port>/` (or the extension's query path) with the SQL in the body,
  `Authorization: Bearer <token>`, content negotiation for JSON results.
- **Response**: rows as JSON (column names + typed values). Errors returned with a non-2xx status and a
  JSON error body.
- The Rust client (`DuckdbHttpClient`) wraps this: `query(db, sql) -> Result<ResultSet>`,
  `execute(db, sql) -> Result<()>`.

## Per-project databases

Each project gets its own DuckDB database file: `<data_root>/db/<PROJECT_KEY>/data.duckdb`.
Options for serving multiple DBs from one process (decide in task 2, document the choice):

1. **ATTACH** each project DB by path and qualify queries (`ATTACH '…' AS proj; SELECT … FROM proj.issues`).
2. Or open the relevant DB per request.

The chosen approach must support concurrent reads and serialized writes.

## Connection management (Rust side)

- A `DuckdbHttpClient` holds the base URL + token, backed by a pooled `reqwest::Client`.
- A small `DuckdbServer` manager handles: locate-or-start the process, health-check, expose
  base URL + token, and shutdown.
- Health check: a trivial `SELECT 1` on startup; retry with backoff until ready.

## Lifecycle: who starts/stops the server

| Frontend | Start | Stop |
|----------|-------|------|
| **CLI** | On first command needing the DB: connect if already running (discover via a lock/port file under data root), else spawn. | Leave running (shared) or stop if the CLI spawned it and `--ephemeral` is set. |
| **GUI (Tauri)** | Tauri backend spawns it at app launch. | Stop on app exit. |
| **Web server** | Spawn at server startup. | Stop on graceful shutdown (SIGINT/SIGTERM). |

Discovery: write a small `duckdb-server.json` (port + token + pid) under the data root so any
frontend can find an already-running server instead of starting a second one.

## Concurrency rules

- **Writes** (sync upserts, schema create) must be serialized — route them through the single server;
  within the server, DuckDB handles transactions. Do not run two concurrent syncs against the same
  project DB.
- **Reads** (SQL analytics) can run concurrently.
- If a write is in progress, reads still succeed (DuckDB MVCC), but document any blocking behavior found
  in task 2 in `74-implementation-pitfalls.md`.

## Security

- Localhost binding + per-process bearer token (never `0.0.0.0` by default).
- User-supplied SQL is executed as-is for the SQL-analytics feature, but is **read-oriented**: document
  and (where feasible) enforce that the analytics endpoint rejects DDL/DML. Internal queries that embed
  user filter values MUST escape/parameterize them (`74-implementation-pitfalls.md`).

## Failure handling

- If the server is unreachable: retry with backoff; surface a clear error ("DuckDB server not available").
- If a query fails: return the DuckDB error message verbatim to the caller (CLI/SSE/API).
- WAL/corruption: if a project DB fails to open, surface the error; recovery strategy (discard WAL,
  reopen) is defined in `74-implementation-pitfalls.md`.

## Open items to resolve in task 2 (and update this doc)

- Exact `httpserver` start command and request/response JSON schema for the pinned extension version.
- ATTACH-vs-open-per-request decision.
- Result type mapping (DuckDB types → Rust/JSON types) — feed into `30-domain-models.md`.
