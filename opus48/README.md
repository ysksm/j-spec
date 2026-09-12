# go-jira-rs (opus48 — Windows-targeted implementation)

A local-first Jira sync & analytics tool implemented from the specs in [`../docs`](../docs).
It mirrors selected Jira Cloud projects into local **DuckDB** databases and lets you run **SQL**
and structured queries over that data — fast, offline, and without repeatedly hitting Jira's rate
limits.

This implementation under `opus48/` targets **Windows first** (data root under `%APPDATA%`,
DuckDB discovered as `duckdb.exe`), while remaining cross-platform for development.

## What is implemented (Milestones M0 + M1 / v1)

| Area | Status | Spec |
|------|--------|------|
| Cargo workspace (`core` / `cli` / `web-server`) + React-TS frontend | ✅ | docs/21 |
| DuckDB-over-HTTP client + server manager (no `libduckdb` linking) | ✅ | docs/22 |
| Config domain + `settings.json` store (OS-aware data root) | ✅ | docs/23, docs/30 |
| Jira REST v3 client (auth, retry/paging, changelog, field resolver) | ✅ | docs/40 |
| DuckDB schema + code-driven migrations + repositories | ✅ | docs/31, docs/32 |
| Project service (list/fetch/enable/disable) | ✅ | docs/11 |
| Sync pipeline (fetch → metadata → flatten → verify) + progress/SSE | ✅ | docs/41 |
| Issue read (search/get/history) + metadata | ✅ | docs/50, docs/51 |
| SQL analytics (read-oriented guard, row limit) | ✅ | docs/22, docs/50 |
| CLI (`go-jira-rs`) + Web API (`POST /api/{domain}.{action}`) | ✅ | docs/50, docs/51 |
| React-TS SPA (Projects + SQL screens, typed API client, SSE) | ✅ | docs/60, docs/62 |

> Later phases (snapshots, sprints, charts/dashboards, Git, process runner, MCP/agents) are out of
> v1 scope — see `docs/80-later-phases-roadmap.md`.

## Architecture (one shared core)

```
CLI ─┐
     ├─► core (domain ◄ service ◄ infrastructure) ─┬─► DuckDB HTTP server (shared)
Web ─┘                                             └─► Jira Cloud REST v3
```

All business logic lives in `crates/core`; the CLI and web-server are thin shells.

## Prerequisites (Windows)

1. **Rust** (stable) — https://rustup.rs
2. **Node 22 + pnpm** — for the frontend.
3. **DuckDB CLI** with the `httpserver` community extension, available as `duckdb.exe` on `PATH`
   (or point `DUCKDB_BIN` at it). The server is started on demand with:
   ```sql
   INSTALL httpserver FROM community; LOAD httpserver;
   SELECT httpserver_start('127.0.0.1', <port>, '<token>');
   ```

## Build & test

```powershell
cd opus48

# Rust
cargo build
cargo test                         # unit + mapping tests (DuckDB integration test is #[ignore]d)
cargo clippy --all-targets -- -D warnings
cargo fmt --check

# DuckDB round-trip integration test (needs duckdb.exe)
$env:DUCKDB_BIN="C:\tools\duckdb\duckdb.exe"
cargo test -p gjrs-core --test duckdb_roundtrip -- --ignored

# Frontend
cd frontend
pnpm install
pnpm typecheck
pnpm test
pnpm build
```

## CLI usage (`go-jira-rs`)

```powershell
# 1. Configure (token is redacted in `config show`)
cargo run -p cli -- config init `
  --endpoint https://your.atlassian.net `
  --email you@example.com `
  --api-token <API_TOKEN>

# 2. Fetch the project list from Jira and enable one
cargo run -p cli -- project fetch
cargo run -p cli -- project enable ABC

# 3. Sync (incremental by default; --force for a full sync)
cargo run -p cli -- sync run --project ABC

# 4. Browse
cargo run -p cli -- issue search --project ABC --status "In Progress"
cargo run -p cli -- issue get ABC-123
cargo run -p cli -- issue history ABC-123

# 5. SQL analytics (read-oriented)
cargo run -p cli -- query exec "SELECT status, COUNT(*) FROM issues GROUP BY status" --project ABC
cargo run -p cli -- query schema --project ABC
```

Global flags: `--data-dir <path>`, `-v/--verbose`, `-q/--quiet`.
Exit codes: `0` ok, `1` generic, `2` usage/validation, `3` Jira, `4` DuckDB.

## Web server + frontend

```powershell
# Terminal 1 — Rust API (serves frontend/dist if present, else use Vite dev proxy)
cargo run -p web-server          # http://127.0.0.1:8787

# Terminal 2 — Vite dev server (proxies /api → 8787)
cd frontend; pnpm dev
```

The frontend talks to the backend over the internal HTTP API in both web and (future) Tauri modes,
so it stays backend-agnostic.

## Storage layout (docs/23)

```
%APPDATA%\go-jira-rs\
├── settings.json            # config (apiToken stored locally, redacted on display)
├── duckdb-server.json       # running-server discovery { port, token, pid }
└── db\<PROJECT_KEY>\data.duckdb
```

Data-root resolution priority: `--data-dir` flag → `GO_JIRA_RS_HOME` env → `%APPDATA%\go-jira-rs`.

## Layout

```
opus48/
├── Cargo.toml                     # workspace
├── crates/
│   ├── core/                      # domain + service + infrastructure (all logic)
│   ├── cli/                       # go-jira-rs binary (clap)
│   └── web-server/                # axum HTTP API + SSE + static SPA
├── frontend/                      # React-TS SPA (Vite)
└── .github/workflows/ci.yml       # Rust (windows) + frontend jobs
```

## Notes & deviations from the spec

- **No `duckdb` crate.** SQL is executed only over the DuckDB `httpserver` HTTP interface
  (docs/22). The client tolerates the `{meta,data}` and array-of-objects response shapes.
- **Crate name.** The shared library is the Cargo package `gjrs-core` (lib `gjrs_core`) rather than
  literally `core`, to avoid shadowing Rust's standard `core` crate in the shell binaries.
- **Read-oriented SQL guard.** `query exec` / `sql.execute` reject DDL/DML and multi-statements and
  always enforce a row limit (default 500).
