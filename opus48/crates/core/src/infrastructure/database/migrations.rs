//! Code-driven migrations for a per-project DuckDB database (docs/31, docs/32).
//!
//! Migrations are ordered and tracked in `schema_migrations`. Never edit a shipped migration;
//! add a new one. All DDL is applied through the DuckDB HTTP server.

use crate::error::Result;
use crate::infrastructure::duckdb::DuckdbHttpClient;

/// `(version, sql)` pairs applied in order. `sql` may contain multiple statements.
pub const MIGRATIONS: &[(i32, &str)] = &[(
    1,
    r#"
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
  labels          VARCHAR,
  components      VARCHAR,
  fix_versions    VARCHAR,
  parent_key      VARCHAR,
  story_points    DOUBLE,
  sprint          VARCHAR,
  due_date        TIMESTAMPTZ,
  created_date    TIMESTAMPTZ,
  updated_date    TIMESTAMPTZ,
  resolved_date   TIMESTAMPTZ,
  raw_data        VARCHAR
);
CREATE INDEX IF NOT EXISTS idx_issues_key     ON issues(key);
CREATE INDEX IF NOT EXISTS idx_issues_status  ON issues(status);
CREATE INDEX IF NOT EXISTS idx_issues_updated ON issues(updated_date);

CREATE TABLE IF NOT EXISTS issue_change_history (
  id                  BIGINT,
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

CREATE TABLE IF NOT EXISTS statuses    (project_id VARCHAR, name VARCHAR, category VARCHAR);
CREATE TABLE IF NOT EXISTS priorities  (name VARCHAR);
CREATE TABLE IF NOT EXISTS issue_types (project_id VARCHAR, name VARCHAR, subtask BOOLEAN);
CREATE TABLE IF NOT EXISTS components  (id VARCHAR, name VARCHAR);
CREATE TABLE IF NOT EXISTS fix_versions(id VARCHAR, name VARCHAR, released BOOLEAN);
CREATE TABLE IF NOT EXISTS labels      (name VARCHAR);
CREATE TABLE IF NOT EXISTS jira_fields (field_id VARCHAR, display_name VARCHAR, custom_type VARCHAR);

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

CREATE TABLE IF NOT EXISTS sync_history (
  id              BIGINT,
  project_id      VARCHAR,
  started_at      TIMESTAMPTZ,
  finished_at     TIMESTAMPTZ,
  success         BOOLEAN,
  error_message   VARCHAR,
  items_processed BIGINT
);
"#,
)];

/// Apply any migrations newer than what's recorded in `schema_migrations`.
pub async fn migrate(client: &DuckdbHttpClient, db_path: &str) -> Result<()> {
    client
        .execute_in_db(
            db_path,
            "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TIMESTAMPTZ);",
        )
        .await?;

    let current = current_version(client, db_path).await?;
    for (version, sql) in MIGRATIONS {
        if *version > current {
            client.execute_in_db(db_path, sql).await?;
            client
                .execute_in_db(
                    db_path,
                    &format!(
                        "INSERT INTO schema_migrations (version, applied_at) VALUES ({version}, now());"
                    ),
                )
                .await?;
        }
    }
    Ok(())
}

async fn current_version(client: &DuckdbHttpClient, db_path: &str) -> Result<i32> {
    let rs = client
        .query_in_db(
            db_path,
            "SELECT COALESCE(MAX(version), 0) AS v FROM schema_migrations;",
        )
        .await?;
    let v = rs
        .rows
        .first()
        .and_then(|r| r.first())
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    Ok(v as i32)
}
