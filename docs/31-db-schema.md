# 31 — Database Schema (DuckDB, per project)

One DuckDB database per project at `<data_root>/db/<PROJECT_KEY>/data.duckdb`.
DDL is applied via code-driven migrations (`32-migration-and-export.md`) through the DuckDB HTTP server.
Types map to `30-domain-models.md`.

## v1 tables

### issues
```sql
CREATE TABLE IF NOT EXISTS issues (
  id              VARCHAR PRIMARY KEY,
  key             VARCHAR NOT NULL,
  project_id      VARCHAR NOT NULL,
  summary         VARCHAR,
  description     VARCHAR,
  status          VARCHAR,
  status_category VARCHAR,
  priority        VARCHAR,
  issue_type      VARCHAR,
  resolution      VARCHAR,
  assignee        VARCHAR,
  reporter        VARCHAR,
  labels          VARCHAR,        -- JSON array
  components      VARCHAR,        -- JSON array
  fix_versions    VARCHAR,        -- JSON array
  parent_key      VARCHAR,
  story_points    DOUBLE,
  sprint          VARCHAR,
  due_date        TIMESTAMPTZ,
  created_date    TIMESTAMPTZ,
  updated_date    TIMESTAMPTZ,
  resolved_date   TIMESTAMPTZ,
  raw_data        VARCHAR         -- full Jira issue JSON
);
CREATE INDEX IF NOT EXISTS idx_issues_key     ON issues(key);
CREATE INDEX IF NOT EXISTS idx_issues_status  ON issues(status);
CREATE INDEX IF NOT EXISTS idx_issues_updated ON issues(updated_date);
```

### issue_change_history
```sql
CREATE TABLE IF NOT EXISTS issue_change_history (
  id                  BIGINT,        -- sequence; app-assigned or rowid
  issue_id            VARCHAR NOT NULL,
  issue_key           VARCHAR,
  field               VARCHAR NOT NULL,
  from_value          VARCHAR,
  to_value            VARCHAR,
  author_display_name VARCHAR,
  changed_at          TIMESTAMPTZ NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_hist_issue ON issue_change_history(issue_id);
CREATE INDEX IF NOT EXISTS idx_hist_field ON issue_change_history(field);
```

### Metadata tables
```sql
CREATE TABLE IF NOT EXISTS statuses    (project_id VARCHAR, name VARCHAR, category VARCHAR);
CREATE TABLE IF NOT EXISTS priorities  (name VARCHAR);
CREATE TABLE IF NOT EXISTS issue_types (project_id VARCHAR, name VARCHAR, subtask BOOLEAN);
CREATE TABLE IF NOT EXISTS components  (id VARCHAR, name VARCHAR);
CREATE TABLE IF NOT EXISTS fix_versions(id VARCHAR, name VARCHAR, released BOOLEAN);
CREATE TABLE IF NOT EXISTS labels      (name VARCHAR);
CREATE TABLE IF NOT EXISTS jira_fields (field_id VARCHAR, display_name VARCHAR, custom_type VARCHAR);
```

### issue_field_values (custom-field flattening)
```sql
CREATE TABLE IF NOT EXISTS issue_field_values (
  issue_id   VARCHAR NOT NULL,
  issue_key  VARCHAR,
  project_id VARCHAR,
  field_id   VARCHAR NOT NULL,
  field_name VARCHAR,
  value_text VARCHAR,
  value_json VARCHAR,
  value_type VARCHAR,
  synced_at  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_ifv_issue ON issue_field_values(issue_id);
CREATE INDEX IF NOT EXISTS idx_ifv_field ON issue_field_values(field_id);
```

### sync_history (audit trail)
```sql
CREATE TABLE IF NOT EXISTS sync_history (
  id              BIGINT,
  project_id      VARCHAR,
  started_at      TIMESTAMPTZ,
  finished_at     TIMESTAMPTZ,
  success         BOOLEAN,
  error_message   VARCHAR,
  items_processed BIGINT
);
```

### schema_migrations (migration tracking)
```sql
CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TIMESTAMPTZ);
```

## JSON column handling

- Array fields (`labels`, `components`, `fix_versions`) and `raw_data` are stored as JSON text in VARCHAR.
- On read: `CAST(col AS VARCHAR)` returns valid JSON text; the Rust client parses it into `Vec<_>` / `Value`.
- DuckDB JSON functions (`json_extract`, etc.) may be used in SQL analytics over these columns.

## Upsert pattern

DuckDB upsert for `issues` (idempotent sync): `DELETE` matching ids then `INSERT`, or use
`INSERT ... ON CONFLICT (id) DO UPDATE` if the pinned DuckDB version supports it cleanly. Decide in
task 5 and record the choice here. Change history is replaced per issue (delete-by-`issue_id`, re-insert).

## Future tables (NOT in v1 — listed for traceability)

- `issue_snapshots` (v2): time-travel reconstructions with `valid_from` / `valid_to`.
- `sprints` (v2): Agile sprints with `raw_data`.
- `daily_facts` (v2): per-day aggregates for burndown/velocity.
- Wide views (`issue_fields_wide*`) (v2/v3): denormalized custom-field views.
- Workspace DB tables (`saved_queries`, `charts`, `dashboards`) (v3) live in a separate DB.
