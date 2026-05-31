# 32 — Migrations & Data Export

## Schema migrations

- **Code-driven migrations** (no standalone `.sql` files required). A `migrations` module in
  `core/infrastructure/database` holds an ordered list of migration steps, each with a version number
  and the DDL/DML to run.
- On DB open/first use, the service:
  1. ensures `schema_migrations` exists,
  2. reads the highest applied `version`,
  3. applies each pending migration in order (via the DuckDB HTTP server),
  4. records the new version with `applied_at`.
- Migrations are **idempotent** where possible (`CREATE TABLE IF NOT EXISTS`, guarded `ALTER`).
- Migrations run inside the single-writer DuckDB process; do not run them concurrently for the same DB.

### Migration step shape (Rust)

```rust
struct Migration { version: u32, name: &'static str, statements: Vec<String> }
```

The list is the source of truth; `31-db-schema.md` documents the resulting schema.

## Data export (CSV / DuckDB)

Goal (per project): let users get their data out for external analysis or backup.

- **CSV export**: `COPY (SELECT * FROM <table>) TO '<path>.csv' (HEADER, DELIMITER ',')` per table,
  or a single combined export. Driven via the DuckDB HTTP server.
- **DuckDB export**: copy/snapshot the project `data.duckdb` file, or `EXPORT DATABASE '<dir>'`
  (which writes schema + parquet/CSV) for a portable dump.
- Expose as a CLI command (`export`) and an API/Tauri action in the phase that needs it
  (not strictly v1; keep schema export-friendly now).

## Importing from an existing DuckDB store (optional, future)

Importing from a pre-existing DuckDB file is optional. If needed:
- ATTACH the existing `data.duckdb`, map its columns → this schema with `INSERT ... SELECT`.
- Document any column/type differences encountered.

## Guidance to keep export easy

- Prefer typed columns over opaque blobs where a real type exists.
- Keep `raw_data` (full Jira JSON) so nothing is lost and re-flattening is always possible.
