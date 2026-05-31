# 74 — Implementation Pitfalls

Known gotchas for the Rust + DuckDB-HTTP + Tauri architecture. Update this file as new ones are found
(note them in task reports).

## DuckDB over HTTP

- **Don't link `libduckdb`.** It's the whole point of the HTTP approach. Any `duckdb` crate dependency
  is a bug.
- **Single writer.** Route all writes through the one DuckDB server and never run two concurrent syncs
  against the same project DB. Concurrent reads are fine.
- **Pin the request/response shape.** The `httpserver` extension's API/flags can vary by version. Pin a
  version in T2 and document the exact contract in `22-duckdb-http-interface.md`; don't assume.
- **Server discovery races.** Two frontends starting at once could each spawn a server. Use a lock or
  atomic create of `duckdb-server.json` to elect a single owner.
- **Error passthrough.** Return DuckDB error text verbatim; don't swallow it — users debug SQL with it.

## SQL safety

- **Injection in internal filters.** `issues.search` builds WHERE clauses from user input. Parameterize,
  or escape single quotes consistently via one helper. Never concatenate raw strings. (TC-ISS-4.)
- **Read-oriented analytics.** `sql.execute` is for SELECTs. Guard against DDL/DML (reject or run in a
  read-only context) so a stray `DROP`/`DELETE` can't wipe synced data. (TC-SQL-4.)

## Jira sync

- **Incremental boundary loss.** Without the margin (`updated >= lastSynced - margin`) you can miss
  updates that landed during the previous sync. Keep the margin; rely on upserts for the overlap.
- **Idempotency.** Re-running sync must not duplicate issues or history. Use delete+insert or
  `ON CONFLICT`. (TC-SYNC-2.)
- **Changelog completeness.** Search results may include only partial changelog. For full history use the
  issue endpoint / dedicated changelog endpoint. Verify in T4.
- **Custom field instance-specificity.** The `customfield_NNNNN` for story points/sprint differs per Jira
  instance. Resolve by the field catalog (name/type), not a hardcoded id; allow config override later.
- **Timestamp formats.** Jira's accepted JQL date format and the API's returned timestamps differ; convert
  carefully and store as `TIMESTAMPTZ`.
- **Pagination drift.** Use a stable `ORDER BY updated ASC, key ASC` so paging and incremental windows are
  deterministic.

## JSON in DuckDB

- Array/`raw_data` columns are JSON text in VARCHAR. On read, `CAST(col AS VARCHAR)` then parse. Don't
  assume DuckDB returns them pre-parsed.

## Config / storage

- **Token leakage.** Redact `jira.apiToken` in `config show` and every API response.
- **Data-root precedence.** Flag > env > OS dir. Resolve once at startup and pass it down; don't re-resolve
  inconsistently across CLI/Web/GUI.

## Tauri

- **DuckDB lifecycle.** GUI owns start/stop of the DuckDB server; ensure it stops on exit (no orphan
  processes). Reuse a CLI-started server via `duckdb-server.json` to avoid duplicates.
- **Frontend transport parity.** If embedding the web-server (Option A), the SPA needs no Tauri-specific
  code; keep it that way to avoid GUI/Web divergence.
- **Extension availability.** The `httpserver` extension must be installable/available in the bundled app;
  decide bundle-vs-install-on-first-run and test offline.

## Cross-frontend

- **Behavior parity.** All business logic lives in `core`. If CLI and Web differ, logic leaked into a
  shell — move it back to a service.
