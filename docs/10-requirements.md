# 10 — Requirements

## Functional requirements (v1)

- **FR-1 Config**: Initialize, view, and update configuration: Jira endpoint, auth (email + API token),
  data directory / DB path, sync settings.
- **FR-2 Projects**: List configured projects; fetch the project list from Jira; enable/disable sync per project.
- **FR-3 Sync**: Run a sync for one project or all enabled projects. Support full and incremental modes.
  Report progress. Record sync history.
- **FR-4 Issues**: Persist issues and their change history. Search issues with filters and paging;
  get a single issue; get an issue's change history.
- **FR-5 Metadata**: Persist and expose statuses, priorities, issue types, components, fix versions,
  labels, and the Jira field catalog.
- **FR-6 SQL**: Execute arbitrary SQL against a project's DuckDB and return rows; introspect the schema.
- **FR-7 Storage**: All persistence happens in DuckDB via the shared HTTP server. One database per project.

## Non-functional requirements

- **NFR-1 Build time**: Rust crates must NOT link `libduckdb`. DuckDB access is over HTTP only.
- **NFR-2 Offline**: After a sync, all browsing and SQL must work with no network to Jira.
- **NFR-3 Performance**: Sync of a typical project (a few thousand issues) completes without
  unbounded memory growth; issues are fetched in pages (batch ~100) and streamed into DuckDB.
- **NFR-4 Idempotency**: Re-running a sync produces the same final state (upserts, not duplicates).
- **NFR-5 Resilience**: A failed/interrupted sync can be resumed; partial progress is recorded.
- **NFR-6 Portability**: Runs on macOS, Linux, Windows. Data-root resolution is OS-aware.
- **NFR-7 Safety**: User-supplied SQL runs read-oriented; internal filter values are escaped/parameterized
  to avoid injection (see `74-implementation-pitfalls.md`).
- **NFR-8 Consistency**: CLI, GUI, and Web share one core; behavior must not diverge between them.

## Constraints / dependencies

- **Jira Cloud REST API v3** (Basic auth: email + API token).
- **DuckDB** with the `httpserver` community extension.
- **Rust** (stable toolchain) + **Cargo workspace**.
- **React-TS** + a bundler (Vite) for the frontend; **Tauri** for the desktop GUI.
- **pnpm** for the JS workspace.

## Assumptions

- One DuckDB HTTP server process is shared by all local frontends on the machine.
- The user has a Jira Cloud instance and a valid API token.
- v1 is read/sync-oriented; writing changes back to Jira is out of scope.

## Out of scope (v1)

Snapshots, sprints/analytics, visualization, Git, process runner, AI/MCP. (See `11-feature-list.md`.)
