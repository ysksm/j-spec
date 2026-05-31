# 72 — Test Cases (v1 acceptance)

Format: **ID — Given / When / Then**. These are the acceptance criteria for v1. Map each feature in
`11-feature-list.md` to ≥1 case here.

## Config

- **TC-CFG-1** Given no settings file, When `config init --endpoint … --email … --api-token …`,
  Then `settings.json` is created with those values under the resolved data root.
- **TC-CFG-2** Given a settings file with a token, When `config show`, Then output shows config with the
  token redacted (e.g. `***`).
- **TC-CFG-3** Given a settings file, When `config set sync.marginMinutes 10`, Then the value is persisted.
- **TC-CFG-4** Given `--data-dir /tmp/x`, When any command runs, Then state is read/written under `/tmp/x`.

## Projects

- **TC-PRJ-1** Given mock Jira with 3 projects, When `project fetch`, Then all 3 appear in `project list`.
- **TC-PRJ-2** Given project ABC enabled, When `project fetch` again, Then ABC stays enabled (flag preserved).
- **TC-PRJ-3** When `project enable ABC` then `project disable ABC`, Then the enabled flag toggles and
  disabling does NOT delete ABC's local data.

## Sync

- **TC-SYNC-1** Given ABC enabled and mock fixtures, When `sync run --project ABC`, Then `issues`,
  `issue_change_history`, and metadata tables are populated; `sync_history` has a success row; `lastSynced`
  is set.
- **TC-SYNC-2 (idempotency)** When `sync run` is executed twice, Then issue row count is unchanged and no
  duplicate change-history rows exist.
- **TC-SYNC-3 (incremental)** Given a completed sync, When one fixture issue's `updated` advances and a
  second `sync run` occurs, Then only changed issues are fetched and the final DB state equals a full sync.
- **TC-SYNC-4 (force)** When `sync run --force`, Then all issues are re-fetched regardless of checkpoint,
  with no duplication.
- **TC-SYNC-5 (flatten)** After sync, Then `issue_field_values` has rows for custom fields and resolved
  `story_points`/`sprint` appear on the `issues` row where present in fixtures.
- **TC-SYNC-6 (progress)** During `sync run`, Then SSE `sync.progress` emits events per phase ending with
  a `done`/outcome event.
- **TC-SYNC-7 (failure)** Given the mock returns 500 mid-sync (after retries), Then sync aborts, records a
  failure row, and leaves `lastSynced` unchanged.

## Issues (read)

- **TC-ISS-1** Given a synced ABC, When `issue search --project ABC --status "In Progress"`, Then only
  in-progress issues return, correctly paged with an accurate total.
- **TC-ISS-2** When `issue get ABC-1`, Then full field detail returns.
- **TC-ISS-3** When `issue history ABC-1`, Then change-history entries return in chronological order.
- **TC-ISS-4 (injection)** Given a filter value `' OR '1'='1`, When `issues.search`, Then it is treated as a
  literal (no rows leak) — parameterization/escaping holds.

## SQL analytics

- **TC-SQL-1** When `query exec "SELECT count(*) FROM issues" --project ABC`, Then the count matches the
  synced issue count.
- **TC-SQL-2** When `query schema --project ABC`, Then all v1 tables and their columns are listed.
- **TC-SQL-3** Given an invalid SQL string, When executed, Then the DuckDB error message is surfaced
  verbatim and the process/endpoint does not crash.
- **TC-SQL-4 (read-oriented)** When a write statement (e.g. `DROP TABLE issues`) is sent to `sql.execute`,
  Then it is rejected (or otherwise prevented) per the read-oriented guard.

## DuckDB HTTP server

- **TC-DDB-1** Given no running server, When a DB-using command runs, Then a server is started, health-checks
  green, and `duckdb-server.json` is written.
- **TC-DDB-2** Given a running server, When a second frontend starts, Then it discovers and reuses the
  existing server (no second process for the same data root).
- **TC-DDB-3** Given the server is killed, When a query runs, Then the client retries/reports a clear error.

## End-to-end (web/GUI)

- **TC-E2E-1** Full flow via the web UI: initialize config → fetch projects → enable a project → run sync
  (watch SSE progress) → search issues → run a SQL query → see results. All steps succeed against mock Jira.

## Cross-frontend parity

- **TC-PAR-1** The same `issue search` filter returns equivalent results via CLI and via the API/UI.
