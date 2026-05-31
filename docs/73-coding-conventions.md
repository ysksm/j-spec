# 73 — Coding Conventions

Keep CLI/GUI/Web consistent. Match surrounding code's style when editing.

## Rust

- Edition: latest stable. `cargo fmt` and `cargo clippy` clean (CI enforces).
- **Errors**: library code returns `Result<T, core::Error>` (`thiserror`). No `unwrap()`/`expect()` in
  library paths; allowed only in tests and `main` bootstrap with a clear message.
- **Async**: `tokio`. HTTP via `reqwest`. Don't block the async runtime with sync I/O.
- **Layering**: domain has no I/O; services depend on repository **traits**; infrastructure implements them.
  Inject implementations (constructor args / trait objects) for testability.
- **Naming**: `snake_case` items, `CamelCase` types, `SCREAMING_CASE` consts. Modules mirror docs
  (`service::sync`, `infrastructure::jira`, `infrastructure::duckdb`).
- **Serde**: domain structs derive `Serialize/Deserialize` with `#[serde(rename_all = "camelCase")]`
  so JSON matches the TS frontend.
- **Logging**: `tracing`. Info to stdout for user-facing progress; debug behind `--verbose`.
- **No DuckDB linking**: never add the `duckdb` crate. SQL goes through `DuckdbHttpClient`.

## TypeScript / React

- Strict TS (`strict: true`). No `any` except at clearly-marked boundaries.
- **API types are generated** from `50-openapi.yaml` — do not hand-duplicate them.
- Components: function components + hooks. Keep server state in the query cache; minimal global state.
- Errors: surface `{error:{code,message}}` via a shared toast/handler.
- Naming: `PascalCase` components, `camelCase` functions/vars, `useX` hooks.

## SQL

- User-facing analytics SQL runs as-is (read-oriented). **Internal** queries that include user values
  MUST parameterize or escape them (`74-implementation-pitfalls.md`) — never string-concatenate raw input.
- Use explicit column lists in INSERTs (no `SELECT *` into tables).

## Commits / branches

- Conventional-commit style messages (`feat:`, `fix:`, `docs:`, `test:`).
- One task (from `70-task-breakdown.md`) per branch where practical.

## Documentation

- When code diverges from a spec, **update the spec first** (or in the same change) and note it in the
  task report. Specs are the source of truth.
