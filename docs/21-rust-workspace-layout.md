# 21 — Rust Workspace & Repo Layout

## Monorepo layout

```
go-jira-rs/
├── Cargo.toml                 # [workspace]
├── crates/
│   ├── core/                  # shared library crate
│   │   ├── src/
│   │   │   ├── domain/        # models + repository traits + errors
│   │   │   ├── service/       # sync, issue, query, project, config, metadata
│   │   │   └── infrastructure/# jira client, duckdb-http client, config store
│   │   └── Cargo.toml
│   ├── cli/                   # binary: go-jira-rs
│   │   ├── src/ (clap commands)
│   │   └── Cargo.toml
│   ├── web-server/            # binary: HTTP API + SSE + static SPA
│   │   ├── src/ (axum handlers, router, sse)
│   │   └── Cargo.toml
│   └── tauri-app/             # Tauri backend (src-tauri)
│       ├── src/ (tauri commands)
│       └── Cargo.toml
├── frontend/                  # React-TS SPA (shared by web-server & tauri)
│   ├── src/
│   ├── package.json
│   └── vite.config.ts
├── mock-jira/                 # mock Jira server + fixtures (test asset)
├── pnpm-workspace.yaml
└── docs/                      # this folder
```

## Workspace `Cargo.toml`

```toml
[workspace]
members = ["crates/core", "crates/cli", "crates/web-server", "crates/tauri-app"]
resolver = "2"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
thiserror = "2"
tracing = "0.1"
# NOTE: no duckdb crate. DuckDB is accessed over HTTP via reqwest.
```

## Crate responsibilities

| Crate | Responsibility | Depends on |
|-------|----------------|------------|
| `core` | domain, services, infra (Jira REST client, DuckDB-HTTP client, config store) | external libs only |
| `cli` | clap-based commands; calls core services directly | core |
| `web-server` | axum router, `/api/*` handlers, SSE, static file serving | core |
| `tauri-app` | Tauri commands bridging React frontend to core; manages DuckDB process lifecycle | core |

## Frontend sharing

- `frontend/` is a single React-TS app consumed by **both** `web-server` (served as static assets)
  and `tauri-app` (loaded in the WebView).
- The frontend talks to the backend over the **same internal HTTP API** in both cases, so it stays
  backend-agnostic. (Tauri serves the API locally; web-server serves it over the network.)
- Generate the TS API client from `50-openapi.yaml` to keep types in sync (see `60-ui-spec.md`).

## Conventions

- Repository **traits** live in `core/domain/repository`; implementations in `core/infrastructure`.
- Services receive trait objects (dependency injection) so they can be unit-tested with fakes.
- No `unwrap()` in library code; return `Result` with `core` error types (`30-domain-models.md`).

## Why no DuckDB crate

Linking `libduckdb` dominates Rust build time and complicates cross-compilation. Talking to a
DuckDB HTTP server over `reqwest` removes that cost entirely. See `22-duckdb-http-interface.md`.
