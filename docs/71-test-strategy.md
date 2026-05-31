# 71 — Test Strategy

## Layers

| Layer | Tooling | Scope |
|-------|---------|-------|
| Unit (Rust) | `cargo test` / `#[test]` | pure logic: mapping, JQL building, field resolution, escaping |
| Unit (TS) | Vitest | frontend utils, API client wiring |
| Integration (Rust) | `cargo test` + **mock Jira** + **DuckDB HTTP server** | services end-to-end against fakes |
| E2E | Playwright | full user flow through the web UI |

## Mock Jira server (key asset)

- Provide a `mock-jira/` server (Rust binary) that serves a
  **fixed fixture dataset** (~120 issues across types/statuses, with changelog and custom fields).
- The Jira client's base URL is injectable so integration tests point at the mock.
- The mock must support: search (paged + JQL filter on `project`/`updated`), get issue, projects,
  statuses, priorities, issue types, components, versions, fields.
- Use it for deterministic tests of sync, incremental sync, and field resolution.

## DuckDB in tests

- Integration tests start a real DuckDB HTTP server bound to an ephemeral localhost port against a
  temp data dir, then exercise repositories/services through the HTTP client (no native linking).
- Each test uses a fresh temp data root and tears it down after.

## What to test (priorities)

1. **Sync idempotency** — running sync twice yields identical DB state (no dupes).
2. **Incremental correctness** — incremental sync result == full sync result for the same data.
3. **Change history** — parsed correctly; replaced (not duplicated) on re-sync.
4. **Field flattening + resolution** — story points/sprint resolved; `issue_field_values` populated.
5. **Issue search filters + paging** — correct rows, correct totals, parameterized (injection-safe).
6. **SQL execute/schema** — round-trips through DuckDB HTTP; errors surfaced verbatim.
7. **Config** — round-trip save/load; token redaction.
8. **DuckDB server lifecycle** — discovery via `duckdb-server.json`; health-check retry.

See `72-test-cases.md` for concrete cases.

## CI

- CI runs: `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt --check`; `pnpm build`,
  `pnpm test` (Vitest), `pnpm typecheck`; Playwright E2E (with mock Jira) on the main flow.
- See `75-build-and-ci.md`.

## Coverage expectations (v1)

- All P0 features in `11-feature-list.md` have at least one integration test.
- The end-to-end flow (init → fetch → enable → sync → search → SQL) has an E2E test.
