# 70 — Task Breakdown (v1)

Tasks are ordered by dependency. Each has a **DoD**, **deps**, **refs** (docs to read), and
**outputs** (where code goes). Hand one task at a time to an implementer. Phase tags from `11-feature-list.md`.

---

## T1 — Repo & workspace scaffold
- **DoD**: Cargo workspace builds (`cargo build`) with empty `core`, `cli`, `web-server`, `tauri-app`
  crates; `frontend/` Vite app boots; `pnpm install` works; CI runs build + lint on push.
- **Deps**: none
- **Refs**: `21-rust-workspace-layout.md`, `75-build-and-ci.md`
- **Outputs**: `Cargo.toml`, `crates/*/Cargo.toml`, `frontend/`, `.github/workflows/ci.yml`, `pnpm-workspace.yaml`

## T2 — DuckDB HTTP interface
- **DoD**: A `DuckdbServer` manager can start/discover the DuckDB httpserver and health-check it;
  a `DuckdbHttpClient` runs `query`/`execute` and returns a typed `ResultSet`; integration test runs
  `SELECT 1` and a `CREATE/INSERT/SELECT` round-trip. **No `duckdb` crate linked.** This doc's open
  items in `22` are resolved and the doc updated with the real request/response shape.
- **Deps**: T1
- **Refs**: `22-duckdb-http-interface.md`, `30-domain-models.md` (ResultSet)
- **Outputs**: `crates/core/src/infrastructure/duckdb/`

## T3 — Config domain + store + CLI/API
- **DoD**: `ConfigSettings` model; load/save to `settings.json` with OS-aware data root; `config init/show/set`
  CLI works (token redacted in `show`); `config.get/update/initialize` API works.
- **Deps**: T1
- **Refs**: `23-storage-layout.md`, `30-domain-models.md`, `50-http-api-spec.md`, `51-cli-spec.md`
- **Outputs**: `crates/core/src/{domain,service,infrastructure/config}/`, `crates/cli`, `crates/web-server`

## T4 — Jira client
- **DoD**: Authenticated REST client with retry/paging; methods for search (paged, changelog), get issue,
  list projects, statuses, priorities, issue types, components, versions, fields; field resolver maps
  story points/sprint/team; all covered by tests against the **mock Jira server**.
- **Deps**: T1
- **Refs**: `40-jira-api-integration.md`, `30-domain-models.md`, `71-test-strategy.md`
- **Outputs**: `crates/core/src/infrastructure/jira/`

## T5 — DB schema + migrations + repositories
- **DoD**: Code-driven migrations create all v1 tables (`31-db-schema.md`) via the DuckDB HTTP client;
  repositories for issues, change history, metadata, field values, sync history with idempotent upserts;
  unit/integration tests verify create + upsert idempotency.
- **Deps**: T2
- **Refs**: `31-db-schema.md`, `32-migration-and-export.md`, `30-domain-models.md`
- **Outputs**: `crates/core/src/infrastructure/database/`

## T6 — Project service + CLI/API
- **DoD**: `project list/fetch/enable/disable` in core, CLI, and API; fetch merges Jira projects while
  preserving the enabled flag; tests with mock Jira.
- **Deps**: T3, T4
- **Refs**: `11-feature-list.md`, `50-http-api-spec.md`, `51-cli-spec.md`
- **Outputs**: `crates/core/src/service/project*.rs`, CLI + web-server handlers

## T7 — Sync pipeline + CLI/API + SSE
- **DoD**: `SyncService.run` implements phases 1–4 (fetch+history, metadata, flatten, verify), incremental
  + `--force`, checkpoint update, `sync_history` row; `sync run/status` CLI; `sync.run/status` API and
  SSE `sync.progress`; idempotency + incremental tests pass against mock Jira.
- **Deps**: T4, T5
- **Refs**: `41-sync-pipeline.md`, `40-jira-api-integration.md`, `50/51`
- **Outputs**: `crates/core/src/service/sync*.rs`, CLI + web-server + SSE

## T8 — Issue read service + CLI/API
- **DoD**: search (filter+paging), get, history in core/CLI/API with parameterized SQL (no injection);
  `metadata.get`; tests over seeded DB.
- **Deps**: T5
- **Refs**: `50/51`, `30-domain-models.md`, `74-implementation-pitfalls.md`
- **Outputs**: `crates/core/src/service/issue*.rs`, handlers

## T9 — SQL analytics service + CLI/API
- **DoD**: `query exec`/`query schema` (CLI) and `sql.execute`/`sql.get-schema` (API) run via DuckDB HTTP
  client; row limit enforced; read-oriented guard; results as `ResultSet`; CSV/json output in CLI.
- **Deps**: T2, T5
- **Refs**: `22-duckdb-http-interface.md`, `50/51`, `74`
- **Outputs**: `crates/core/src/service/query*.rs`, handlers

## T10 — Frontend (React-TS) v1 screens
- **DoD**: Dashboard, Projects, Sync (live SSE), Issues (search+detail+history), SQL screens working
  against the API; typed client generated from `50-openapi.yaml`; basic error/loading/empty states.
- **Deps**: T6, T7, T8, T9 (API available)
- **Refs**: `60-ui-spec.md`, `62-screen-spec.md` (per-screen controls/options/states), `50-http-api-spec.md`
- **Outputs**: `frontend/src/`

## T11 — Tauri GUI integration
- **DoD**: Tauri app launches, manages DuckDB server lifecycle, serves the SPA + API locally (Option A),
  first-run config flow; `tauri build` produces a bundle on at least one OS.
- **Deps**: T10
- **Refs**: `61-gui-tauri-spec.md`, `22-duckdb-http-interface.md`
- **Outputs**: `crates/tauri-app/`

## T12 — Test pass & acceptance
- **DoD**: All `72-test-cases.md` v1 cases pass; `cargo test` + `pnpm test` green in CI; Playwright E2E for
  the core flow (init → fetch → enable → sync → search → SQL) passes against mock Jira.
- **Deps**: T1–T11
- **Refs**: `71-test-strategy.md`, `72-test-cases.md`, `75-build-and-ci.md`
- **Outputs**: tests across crates + `frontend/tests/`

---

## Suggested order

`T1 → T2 → T3 → T4 → T5 → T6 → T7 → T8 → T9 → T10 → T11 → T12`
(T2/T3/T4 can overlap after T1; T8 and T9 can overlap after T5.)
