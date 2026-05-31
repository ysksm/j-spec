# 20 — Architecture

## System overview

```
            ┌──────────┐   ┌──────────────┐   ┌──────────────┐
            │   CLI    │   │  GUI (Tauri) │   │  Web server  │
            │  (Rust)  │   │ Rust+React   │   │ Rust+React   │
            └────┬─────┘   └──────┬───────┘   └──────┬───────┘
                 │                │                  │
                 └────────────────┼──────────────────┘
                                  │  (in-process calls)
                          ┌───────▼────────┐
                          │   core crate   │
                          │ domain/service/│
                          │ infrastructure │
                          └───┬────────┬───┘
                              │        │
                  HTTP (REST) │        │ HTTPS (Basic auth)
                              │        │
                   ┌──────────▼──┐  ┌──▼───────────────┐
                   │  DuckDB     │  │  Jira Cloud      │
                   │ HTTP server │  │  REST API v3     │
                   │ (shared)    │  └──────────────────┘
                   └─────────────┘
                          │
                   per-project *.duckdb files on disk
```

Key points:

- **One shared core crate** holds all business logic. CLI/GUI/Web are thin shells over it.
- **DuckDB is reached only via its HTTP server** (REST). No native linking. See `22-duckdb-http-interface.md`.
- **Jira** is reached via REST v3 with Basic auth.
- The **web server** and **GUI** additionally expose an internal HTTP API (`/api/...`) to their
  React-TS frontends; the **CLI** calls core directly.

## Layering (dependencies point inward)

```
domain   <-  service  <-  infrastructure  <-  (cli / web-server / tauri shells)
```

- **domain** — pure data types and trait (interface) definitions. No I/O, no external crates beyond serde.
- **service** — orchestration / business logic (sync pipeline, issue queries, SQL execution).
  Depends on domain + repository traits.
- **infrastructure** — concrete implementations: Jira REST client, DuckDB-HTTP client (repositories),
  config file store. Implements domain traits.
- **shells** — CLI commands, web HTTP handlers, Tauri commands. Wire user input to services.

The layering uses Rust idioms (traits for repositories,
constructor injection of implementations).

## Two internal contracts

1. **Internal HTTP API** (`50-http-api-spec.md`) — between React-TS frontend and the Rust server/Tauri.
   RPC-style `POST /api/{domain}.{action}` + SSE for progress.
2. **DuckDB HTTP interface** (`22-duckdb-http-interface.md`) — between the Rust infrastructure layer
   and the DuckDB process. This is the only way SQL is executed.

## Data flow: sync

`shell → SyncService.run(project) → JiraClient (REST) → map/flatten → DuckdbRepository (HTTP) → tables`
Progress events are emitted by the service and surfaced via CLI stdout or SSE.

## Data flow: query

`shell → QueryService.exec(sql) → DuckdbHttpClient.query(sql) → rows → response`

## Process / lifecycle model

- The **DuckDB HTTP server** is a shared, long-lived process. Who starts it:
  - **CLI**: starts it on demand if not already running (or connects if it is).
  - **GUI (Tauri)**: Tauri backend starts it at app launch and stops it on exit.
  - **Web server**: starts it at server startup.
  See `22-duckdb-http-interface.md` for the exact lifecycle and connection-sharing rules.
- Graceful shutdown: shells flush in-flight work and release the DuckDB connection.

## Crate layout

See `21-rust-workspace-layout.md`.
