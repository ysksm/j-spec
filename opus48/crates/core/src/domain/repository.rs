//! Repository traits — abstract persistence so services can be unit-tested with fakes (docs/21).
//!
//! Concrete implementations live in `infrastructure` and talk to DuckDB over HTTP.

use async_trait::async_trait;

use crate::domain::models::*;
use crate::error::Result;

/// Persistence for issues + change history within a single project DB.
#[async_trait]
pub trait IssueRepository: Send + Sync {
    /// Idempotent upsert of issues (docs/31 upsert pattern).
    async fn upsert_issues(&self, project_key: &str, issues: &[Issue]) -> Result<()>;

    /// Replace the changelog for a set of issues (delete-by-issue_id then insert).
    async fn replace_history(
        &self,
        project_key: &str,
        entries: &[ChangeHistoryEntry],
        issue_ids: &[String],
    ) -> Result<()>;

    async fn search(
        &self,
        project_key: &str,
        filters: &IssueFilters,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Issue>, i64)>;

    async fn get(&self, project_key: &str, key: &str) -> Result<Issue>;

    async fn history(&self, project_key: &str, key: &str) -> Result<Vec<ChangeHistoryEntry>>;

    async fn count(&self, project_key: &str) -> Result<i64>;
}

/// Persistence for project metadata + flattened field values.
#[async_trait]
pub trait MetadataRepository: Send + Sync {
    async fn replace_metadata(&self, project_key: &str, meta: &ProjectMetadata) -> Result<()>;
    async fn get_metadata(&self, project_key: &str) -> Result<ProjectMetadata>;
    async fn replace_field_values(
        &self,
        project_key: &str,
        values: &[IssueFieldValue],
        issue_ids: &[String],
    ) -> Result<()>;
}

/// Append-only sync audit trail.
#[async_trait]
pub trait SyncHistoryRepository: Send + Sync {
    async fn record(&self, project_key: &str, outcome: &SyncOutcome) -> Result<()>;
    async fn last(&self, project_key: &str) -> Result<Option<SyncOutcome>>;
}

/// Arbitrary read-oriented SQL execution + schema introspection.
#[async_trait]
pub trait QueryRepository: Send + Sync {
    async fn execute_sql(&self, project_key: &str, sql: &str, limit: i64) -> Result<ResultSet>;
    async fn schema(&self, project_key: &str) -> Result<Vec<TableSchema>>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableSchema {
    pub name: String,
    pub columns: Vec<ColumnMeta>,
}

/// The Jira REST client surface needed by services.
#[async_trait]
pub trait JiraGateway: Send + Sync {
    async fn list_projects(&self) -> Result<Vec<Project>>;
    /// Search issues with JQL, expanding changelog; returns all pages.
    async fn search_issues(&self, jql: &str) -> Result<Vec<Issue>>;
    async fn get_issue(&self, key: &str) -> Result<Issue>;
    async fn project_metadata(&self, project_key: &str) -> Result<ProjectMetadata>;
    async fn fields(&self) -> Result<Vec<JiraField>>;
    /// Total issue count for a project (integrity verify).
    async fn issue_count(&self, project_key: &str) -> Result<i64>;
}

/// Persistence for configuration (`settings.json`).
pub trait ConfigStore: Send + Sync {
    fn load(&self) -> Result<ConfigSettings>;
    fn save(&self, settings: &ConfigSettings) -> Result<()>;
}
