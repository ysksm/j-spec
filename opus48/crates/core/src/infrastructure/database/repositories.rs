//! DuckDB-backed repository implementations (docs/31, docs/41).
//!
//! One `DuckdbRepository` serves all project DBs; each method resolves the per-project DB path
//! and routes SQL through the shared HTTP client.

use std::collections::HashMap;
use std::path::PathBuf;

use async_trait::async_trait;
use chrono::Utc;
use serde_json::Value;

use crate::domain::models::*;
use crate::domain::repository::{
    IssueRepository, MetadataRepository, QueryRepository, SyncHistoryRepository, TableSchema,
};
use crate::error::{Error, Result};
use crate::infrastructure::database::migrations;
use crate::infrastructure::database::sql;
use crate::infrastructure::duckdb::DuckdbHttpClient;
use crate::infrastructure::paths;

const ISSUE_COLUMNS: &str = "id, key, project_id, summary, description, status, status_category, \
priority, issue_type, resolution, assignee, reporter, labels, components, fix_versions, \
parent_key, story_points, sprint, due_date, created_date, updated_date, resolved_date, raw_data";

#[derive(Clone)]
pub struct DuckdbRepository {
    root: PathBuf,
    client: DuckdbHttpClient,
}

impl DuckdbRepository {
    pub fn new(root: PathBuf, client: DuckdbHttpClient) -> Self {
        Self { root, client }
    }

    fn db_path(&self, project_key: &str) -> String {
        paths::project_db_path(&self.root, project_key)
            .to_string_lossy()
            .into_owned()
    }

    /// Ensure the project DB exists and is migrated to the latest schema.
    pub async fn ensure_schema(&self, project_key: &str) -> Result<()> {
        let path = self.db_path(project_key);
        if let Some(parent) = PathBuf::from(&path).parent() {
            std::fs::create_dir_all(parent)?;
        }
        migrations::migrate(&self.client, &path).await
    }
}

// --- IssueRepository ---

#[async_trait]
impl IssueRepository for DuckdbRepository {
    async fn upsert_issues(&self, project_key: &str, issues: &[Issue]) -> Result<()> {
        if issues.is_empty() {
            return Ok(());
        }
        let path = self.db_path(project_key);
        // Idempotent upsert via DELETE-then-INSERT of the affected ids (docs/31).
        let ids: Vec<String> = issues.iter().map(|i| sql::quote(&i.id)).collect();
        self.client
            .execute_in_db(
                &path,
                &format!("DELETE FROM issues WHERE id IN ({});", ids.join(",")),
            )
            .await?;

        for chunk in issues.chunks(100) {
            let values: Vec<String> = chunk.iter().map(issue_values_tuple).collect();
            let stmt = format!(
                "INSERT INTO issues ({ISSUE_COLUMNS}) VALUES {};",
                values.join(",")
            );
            self.client.execute_in_db(&path, &stmt).await?;
        }
        Ok(())
    }

    async fn replace_history(
        &self,
        project_key: &str,
        entries: &[ChangeHistoryEntry],
        issue_ids: &[String],
    ) -> Result<()> {
        let path = self.db_path(project_key);
        if !issue_ids.is_empty() {
            let ids: Vec<String> = issue_ids.iter().map(|i| sql::quote(i)).collect();
            self.client
                .execute_in_db(
                    &path,
                    &format!(
                        "DELETE FROM issue_change_history WHERE issue_id IN ({});",
                        ids.join(",")
                    ),
                )
                .await?;
        }
        for chunk in entries.chunks(200) {
            if chunk.is_empty() {
                continue;
            }
            let values: Vec<String> = chunk
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    format!(
                        "({}, {}, {}, {}, {}, {}, {}, {})",
                        i as i64,
                        sql::quote(&e.issue_id),
                        sql::quote_opt(e.issue_key.as_deref()),
                        sql::quote(&e.field),
                        sql::quote_opt(e.from_value.as_deref()),
                        sql::quote_opt(e.to_value.as_deref()),
                        sql::quote_opt(e.author.as_deref()),
                        sql::ts(e.changed_at),
                    )
                })
                .collect();
            let stmt = format!(
                "INSERT INTO issue_change_history (id, issue_id, issue_key, field, from_value, to_value, author_display_name, changed_at) VALUES {};",
                values.join(",")
            );
            self.client.execute_in_db(&path, &stmt).await?;
        }
        Ok(())
    }

    async fn search(
        &self,
        project_key: &str,
        filters: &IssueFilters,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Issue>, i64)> {
        let path = self.db_path(project_key);
        let mut where_clauses: Vec<String> = Vec::new();
        if let Some(s) = &filters.status {
            where_clauses.push(format!("status = {}", sql::quote(s)));
        }
        if let Some(a) = &filters.assignee {
            where_clauses.push(format!("assignee = {}", sql::quote(a)));
        }
        if let Some(p) = &filters.priority {
            where_clauses.push(format!("priority = {}", sql::quote(p)));
        }
        if let Some(t) = &filters.issue_type {
            where_clauses.push(format!("issue_type = {}", sql::quote(t)));
        }
        for label in &filters.labels {
            // labels is a JSON array string; match membership safely.
            where_clauses.push(format!(
                "labels LIKE {}",
                sql::quote(&format!("%\"{}\"%", label.replace('"', "")))
            ));
        }
        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        let count_rs = self
            .client
            .query_in_db(&path, &format!("SELECT COUNT(*) FROM issues {where_sql};"))
            .await?;
        let total = count_rs
            .rows
            .first()
            .and_then(|r| r.first())
            .and_then(Value::as_i64)
            .unwrap_or(0);

        let limit = limit.clamp(1, 1000);
        let offset = offset.max(0);
        let rs = self
            .client
            .query_in_db(
                &path,
                &format!(
                    "SELECT {ISSUE_COLUMNS} FROM issues {where_sql} ORDER BY updated_date DESC LIMIT {limit} OFFSET {offset};"
                ),
            )
            .await?;
        let issues = rows_to_issues(&rs)?;
        Ok((issues, total))
    }

    async fn get(&self, project_key: &str, key: &str) -> Result<Issue> {
        let path = self.db_path(project_key);
        let rs = self
            .client
            .query_in_db(
                &path,
                &format!(
                    "SELECT {ISSUE_COLUMNS} FROM issues WHERE key = {} LIMIT 1;",
                    sql::quote(key)
                ),
            )
            .await?;
        rows_to_issues(&rs)?
            .into_iter()
            .next()
            .ok_or(Error::NotFound)
    }

    async fn history(&self, project_key: &str, key: &str) -> Result<Vec<ChangeHistoryEntry>> {
        let path = self.db_path(project_key);
        let rs = self
            .client
            .query_in_db(
                &path,
                &format!(
                    "SELECT issue_id, issue_key, field, from_value, to_value, author_display_name, changed_at \
                     FROM issue_change_history WHERE issue_key = {} ORDER BY changed_at ASC;",
                    sql::quote(key)
                ),
            )
            .await?;
        let idx = column_index(&rs);
        let mut out = Vec::with_capacity(rs.rows.len());
        for row in &rs.rows {
            let g = |name: &str| idx.get(name).and_then(|i| row.get(*i));
            out.push(ChangeHistoryEntry {
                issue_id: g("issue_id").and_then(sql::as_str).unwrap_or_default(),
                issue_key: g("issue_key").and_then(sql::as_str),
                field: g("field").and_then(sql::as_str).unwrap_or_default(),
                from_value: g("from_value").and_then(sql::as_str),
                to_value: g("to_value").and_then(sql::as_str),
                author: g("author_display_name").and_then(sql::as_str),
                changed_at: g("changed_at")
                    .and_then(sql::as_datetime)
                    .unwrap_or_else(Utc::now),
            });
        }
        Ok(out)
    }

    async fn count(&self, project_key: &str) -> Result<i64> {
        let path = self.db_path(project_key);
        let rs = self
            .client
            .query_in_db(&path, "SELECT COUNT(*) FROM issues;")
            .await?;
        Ok(rs
            .rows
            .first()
            .and_then(|r| r.first())
            .and_then(Value::as_i64)
            .unwrap_or(0))
    }
}

// --- MetadataRepository ---

#[async_trait]
impl MetadataRepository for DuckdbRepository {
    async fn replace_metadata(&self, project_key: &str, meta: &ProjectMetadata) -> Result<()> {
        let path = self.db_path(project_key);
        // Fresh insert per sync (docs/41 phase 2).
        for table in [
            "statuses",
            "priorities",
            "issue_types",
            "components",
            "fix_versions",
            "labels",
            "jira_fields",
        ] {
            self.client
                .execute_in_db(&path, &format!("DELETE FROM {table};"))
                .await?;
        }

        for s in &meta.statuses {
            self.client
                .execute_in_db(
                    &path,
                    &format!(
                        "INSERT INTO statuses VALUES ({}, {}, {});",
                        sql::quote(&s.project_id),
                        sql::quote(&s.name),
                        sql::quote(&s.category)
                    ),
                )
                .await?;
        }
        for p in &meta.priorities {
            self.client
                .execute_in_db(
                    &path,
                    &format!("INSERT INTO priorities VALUES ({});", sql::quote(&p.name)),
                )
                .await?;
        }
        for t in &meta.issue_types {
            self.client
                .execute_in_db(
                    &path,
                    &format!(
                        "INSERT INTO issue_types VALUES ({}, {}, {});",
                        sql::quote(&t.project_id),
                        sql::quote(&t.name),
                        sql::boolean(t.subtask)
                    ),
                )
                .await?;
        }
        for c in &meta.components {
            self.client
                .execute_in_db(
                    &path,
                    &format!(
                        "INSERT INTO components VALUES ({}, {});",
                        sql::quote(&c.id),
                        sql::quote(&c.name)
                    ),
                )
                .await?;
        }
        for v in &meta.fix_versions {
            self.client
                .execute_in_db(
                    &path,
                    &format!(
                        "INSERT INTO fix_versions VALUES ({}, {}, {});",
                        sql::quote(&v.id),
                        sql::quote(&v.name),
                        sql::boolean(v.released)
                    ),
                )
                .await?;
        }
        for l in &meta.labels {
            self.client
                .execute_in_db(
                    &path,
                    &format!("INSERT INTO labels VALUES ({});", sql::quote(l)),
                )
                .await?;
        }
        Ok(())
    }

    async fn get_metadata(&self, project_key: &str) -> Result<ProjectMetadata> {
        let path = self.db_path(project_key);
        let mut meta = ProjectMetadata::default();

        let rs = self
            .client
            .query_in_db(&path, "SELECT project_id, name, category FROM statuses;")
            .await?;
        for row in &rs.rows {
            meta.statuses.push(Status {
                project_id: row.first().and_then(sql::as_str).unwrap_or_default(),
                name: row.get(1).and_then(sql::as_str).unwrap_or_default(),
                category: row.get(2).and_then(sql::as_str).unwrap_or_default(),
            });
        }

        let rs = self
            .client
            .query_in_db(&path, "SELECT name FROM priorities;")
            .await?;
        for row in &rs.rows {
            meta.priorities.push(Priority {
                name: row.first().and_then(sql::as_str).unwrap_or_default(),
            });
        }

        let rs = self
            .client
            .query_in_db(&path, "SELECT project_id, name, subtask FROM issue_types;")
            .await?;
        for row in &rs.rows {
            meta.issue_types.push(IssueType {
                project_id: row.first().and_then(sql::as_str).unwrap_or_default(),
                name: row.get(1).and_then(sql::as_str).unwrap_or_default(),
                subtask: row
                    .get(2)
                    .map(|v| v.as_bool().unwrap_or(false))
                    .unwrap_or(false),
            });
        }

        let rs = self
            .client
            .query_in_db(&path, "SELECT id, name FROM components;")
            .await?;
        for row in &rs.rows {
            meta.components.push(Component {
                id: row.first().and_then(sql::as_str).unwrap_or_default(),
                name: row.get(1).and_then(sql::as_str).unwrap_or_default(),
            });
        }

        let rs = self
            .client
            .query_in_db(&path, "SELECT id, name, released FROM fix_versions;")
            .await?;
        for row in &rs.rows {
            meta.fix_versions.push(FixVersion {
                id: row.first().and_then(sql::as_str).unwrap_or_default(),
                name: row.get(1).and_then(sql::as_str).unwrap_or_default(),
                released: row
                    .get(2)
                    .map(|v| v.as_bool().unwrap_or(false))
                    .unwrap_or(false),
            });
        }

        let rs = self
            .client
            .query_in_db(&path, "SELECT name FROM labels;")
            .await?;
        for row in &rs.rows {
            if let Some(name) = row.first().and_then(sql::as_str) {
                meta.labels.push(name);
            }
        }

        Ok(meta)
    }

    async fn replace_field_values(
        &self,
        project_key: &str,
        values: &[IssueFieldValue],
        issue_ids: &[String],
    ) -> Result<()> {
        let path = self.db_path(project_key);
        if !issue_ids.is_empty() {
            let ids: Vec<String> = issue_ids.iter().map(|i| sql::quote(i)).collect();
            self.client
                .execute_in_db(
                    &path,
                    &format!(
                        "DELETE FROM issue_field_values WHERE issue_id IN ({});",
                        ids.join(",")
                    ),
                )
                .await?;
        }
        for chunk in values.chunks(200) {
            if chunk.is_empty() {
                continue;
            }
            let rows: Vec<String> = chunk
                .iter()
                .map(|v| {
                    format!(
                        "({}, {}, {}, {}, {}, {}, {}, {}, {})",
                        sql::quote(&v.issue_id),
                        sql::quote_opt(v.issue_key.as_deref()),
                        sql::quote_opt(v.project_id.as_deref()),
                        sql::quote(&v.field_id),
                        sql::quote_opt(v.field_name.as_deref()),
                        sql::quote_opt(v.value_text.as_deref()),
                        sql::quote_opt(v.value_json.as_deref()),
                        sql::quote_opt(v.value_type.as_deref()),
                        sql::ts(v.synced_at),
                    )
                })
                .collect();
            let stmt = format!(
                "INSERT INTO issue_field_values (issue_id, issue_key, project_id, field_id, field_name, value_text, value_json, value_type, synced_at) VALUES {};",
                rows.join(",")
            );
            self.client.execute_in_db(&path, &stmt).await?;
        }
        Ok(())
    }
}

// --- SyncHistoryRepository ---

#[async_trait]
impl SyncHistoryRepository for DuckdbRepository {
    async fn record(&self, project_key: &str, outcome: &SyncOutcome) -> Result<()> {
        let path = self.db_path(project_key);
        let stmt = format!(
            "INSERT INTO sync_history (id, project_id, started_at, finished_at, success, error_message, items_processed) \
             VALUES (epoch_ms(now())::BIGINT, {}, {}, {}, {}, {}, {});",
            sql::quote(project_key),
            sql::ts(outcome.started_at),
            sql::ts(outcome.finished_at),
            sql::boolean(outcome.success),
            sql::quote_opt(outcome.error.as_deref()),
            outcome.items_processed,
        );
        self.client.execute_in_db(&path, &stmt).await
    }

    async fn last(&self, project_key: &str) -> Result<Option<SyncOutcome>> {
        let path = self.db_path(project_key);
        let rs = self
            .client
            .query_in_db(
                &path,
                "SELECT project_id, started_at, finished_at, success, error_message, items_processed \
                 FROM sync_history ORDER BY finished_at DESC LIMIT 1;",
            )
            .await?;
        let Some(row) = rs.rows.first() else {
            return Ok(None);
        };
        Ok(Some(SyncOutcome {
            project: row.first().and_then(sql::as_str).unwrap_or_default(),
            started_at: row
                .get(1)
                .and_then(sql::as_datetime)
                .unwrap_or_else(Utc::now),
            finished_at: row
                .get(2)
                .and_then(sql::as_datetime)
                .unwrap_or_else(Utc::now),
            success: row
                .get(3)
                .map(|v| v.as_bool().unwrap_or(false))
                .unwrap_or(false),
            error: row.get(4).and_then(sql::as_str),
            items_processed: row.get(5).and_then(Value::as_i64).unwrap_or(0) as u64,
        }))
    }
}

// --- QueryRepository (SQL analytics) ---

#[async_trait]
impl QueryRepository for DuckdbRepository {
    async fn execute_sql(
        &self,
        project_key: &str,
        sql_text: &str,
        limit: i64,
    ) -> Result<ResultSet> {
        guard_read_only(sql_text)?;
        let path = self.db_path(project_key);
        let limited = apply_limit(sql_text, limit);
        self.client.query_in_db(&path, &limited).await
    }

    async fn schema(&self, project_key: &str) -> Result<Vec<TableSchema>> {
        let path = self.db_path(project_key);
        let rs = self
            .client
            .query_in_db(
                &path,
                "SELECT table_name, column_name, data_type FROM information_schema.columns \
                 WHERE table_catalog = 'proj' ORDER BY table_name, ordinal_position;",
            )
            .await?;
        let mut tables: HashMap<String, Vec<ColumnMeta>> = HashMap::new();
        let mut order: Vec<String> = Vec::new();
        for row in &rs.rows {
            let table = row.first().and_then(sql::as_str).unwrap_or_default();
            let col = row.get(1).and_then(sql::as_str).unwrap_or_default();
            let ty = row.get(2).and_then(sql::as_str).unwrap_or_default();
            if !tables.contains_key(&table) {
                order.push(table.clone());
            }
            tables.entry(table).or_default().push(ColumnMeta {
                name: col,
                col_type: ty,
            });
        }
        Ok(order
            .into_iter()
            .map(|name| TableSchema {
                columns: tables.remove(&name).unwrap_or_default(),
                name,
            })
            .collect())
    }
}

// --- helpers ---

fn issue_values_tuple(i: &Issue) -> String {
    let raw = serde_json::to_string(&i.raw).unwrap_or_else(|_| "{}".into());
    format!(
        "({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
        sql::quote(&i.id),
        sql::quote(&i.key),
        sql::quote(&i.project_id),
        sql::quote(&i.summary),
        sql::quote_opt(i.description.as_deref()),
        sql::quote(&i.status),
        sql::quote_opt(i.status_category.as_deref()),
        sql::quote_opt(i.priority.as_deref()),
        sql::quote(&i.issue_type),
        sql::quote_opt(i.resolution.as_deref()),
        sql::quote_opt(i.assignee.as_deref()),
        sql::quote_opt(i.reporter.as_deref()),
        sql::json_array(&i.labels),
        sql::json_array(&i.components),
        sql::json_array(&i.fix_versions),
        sql::quote_opt(i.parent_key.as_deref()),
        sql::num_opt(i.story_points),
        sql::quote_opt(i.sprint.as_deref()),
        sql::ts_opt(i.due_date),
        sql::ts(i.created_at),
        sql::ts(i.updated_at),
        sql::ts_opt(i.resolved_at),
        sql::quote(&raw),
    )
}

fn column_index(rs: &ResultSet) -> HashMap<String, usize> {
    rs.columns
        .iter()
        .enumerate()
        .map(|(i, c)| (c.name.clone(), i))
        .collect()
}

fn rows_to_issues(rs: &ResultSet) -> Result<Vec<Issue>> {
    let idx = column_index(rs);
    let mut out = Vec::with_capacity(rs.rows.len());
    for row in &rs.rows {
        let g = |name: &str| idx.get(name).and_then(|i| row.get(*i));
        out.push(Issue {
            id: g("id").and_then(sql::as_str).unwrap_or_default(),
            key: g("key").and_then(sql::as_str).unwrap_or_default(),
            project_id: g("project_id").and_then(sql::as_str).unwrap_or_default(),
            summary: g("summary").and_then(sql::as_str).unwrap_or_default(),
            description: g("description").and_then(sql::as_str),
            status: g("status").and_then(sql::as_str).unwrap_or_default(),
            status_category: g("status_category").and_then(sql::as_str),
            priority: g("priority").and_then(sql::as_str),
            issue_type: g("issue_type").and_then(sql::as_str).unwrap_or_default(),
            resolution: g("resolution").and_then(sql::as_str),
            assignee: g("assignee").and_then(sql::as_str),
            reporter: g("reporter").and_then(sql::as_str),
            labels: g("labels").map(sql::parse_json_array).unwrap_or_default(),
            components: g("components")
                .map(sql::parse_json_array)
                .unwrap_or_default(),
            fix_versions: g("fix_versions")
                .map(sql::parse_json_array)
                .unwrap_or_default(),
            parent_key: g("parent_key").and_then(sql::as_str),
            story_points: g("story_points").and_then(sql::as_f64),
            sprint: g("sprint").and_then(sql::as_str),
            due_date: g("due_date").and_then(sql::as_datetime),
            created_at: g("created_date")
                .and_then(sql::as_datetime)
                .unwrap_or_else(Utc::now),
            updated_at: g("updated_date")
                .and_then(sql::as_datetime)
                .unwrap_or_else(Utc::now),
            resolved_at: g("resolved_date").and_then(sql::as_datetime),
            raw: g("raw_data")
                .and_then(sql::as_str)
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or(Value::Null),
        });
    }
    Ok(out)
}

/// Reject non-read statements for the SQL-analytics endpoint (docs/22 security).
fn guard_read_only(sql_text: &str) -> Result<()> {
    let lowered = sql_text.trim_start().to_lowercase();
    const FORBIDDEN: &[&str] = &[
        "insert ", "update ", "delete ", "drop ", "alter ", "create ", "attach", "detach", "copy ",
        "install", "load ", "pragma", "truncate", "replace ",
    ];
    // Allow leading WITH/SELECT/EXPLAIN/SHOW/DESCRIBE only.
    let allowed_start = [
        "select",
        "with",
        "explain",
        "show",
        "describe",
        "table",
        "from",
        "pivot",
        "summarize",
    ]
    .iter()
    .any(|p| lowered.starts_with(p));
    if !allowed_start {
        return Err(Error::Validation(
            "only read-oriented SQL (SELECT/WITH/EXPLAIN/SHOW/DESCRIBE) is permitted".into(),
        ));
    }
    for kw in FORBIDDEN {
        if lowered.contains(kw) {
            return Err(Error::Validation(format!(
                "statement keyword '{}' is not allowed in read-oriented SQL",
                kw.trim()
            )));
        }
    }
    if lowered.contains(';') && lowered.trim_end_matches(';').contains(';') {
        return Err(Error::Validation(
            "multiple statements are not allowed".into(),
        ));
    }
    Ok(())
}

/// Wrap a query so a row limit is always enforced for the analytics surface (docs/51 default 500).
fn apply_limit(sql_text: &str, limit: i64) -> String {
    let trimmed = sql_text.trim().trim_end_matches(';');
    let limit = limit.clamp(1, 10_000);
    if trimmed.to_lowercase().contains(" limit ") {
        format!("{trimmed};")
    } else {
        format!("SELECT * FROM ({trimmed}) AS _q LIMIT {limit};")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_guard_blocks_writes() {
        assert!(guard_read_only("DELETE FROM issues").is_err());
        assert!(guard_read_only("DROP TABLE issues").is_err());
        assert!(guard_read_only("SELECT 1; DELETE FROM x").is_err());
        assert!(guard_read_only("SELECT * FROM issues").is_ok());
        assert!(guard_read_only("  WITH t AS (SELECT 1) SELECT * FROM t").is_ok());
    }

    #[test]
    fn limit_is_applied_when_absent() {
        let s = apply_limit("SELECT * FROM issues", 500);
        assert!(s.contains("LIMIT 500"));
        let s2 = apply_limit("SELECT * FROM issues LIMIT 5", 500);
        assert!(!s2.contains("LIMIT 500"));
    }
}
