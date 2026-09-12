//! Domain models (docs/30-domain-models.md).
//!
//! All structs serialize as `camelCase` JSON to match the TS frontend types.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A single Jira issue, flattened for analytics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub id: String,
    pub key: String,
    pub project_id: String,
    pub summary: String,
    #[serde(default)]
    pub description: Option<String>,
    pub status: String,
    #[serde(default)]
    pub status_category: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    pub issue_type: String,
    #[serde(default)]
    pub resolution: Option<String>,
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub reporter: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub components: Vec<String>,
    #[serde(default)]
    pub fix_versions: Vec<String>,
    #[serde(default)]
    pub parent_key: Option<String>,
    #[serde(default)]
    pub story_points: Option<f64>,
    #[serde(default)]
    pub sprint: Option<String>,
    #[serde(default)]
    pub due_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    /// Drives incremental sync.
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub resolved_at: Option<DateTime<Utc>>,
    /// Full Jira issue JSON, used for field flattening.
    #[serde(default)]
    pub raw: serde_json::Value,
}

/// One row of an issue's changelog.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChangeHistoryEntry {
    pub issue_id: String,
    #[serde(default)]
    pub issue_key: Option<String>,
    pub field: String,
    #[serde(default)]
    pub from_value: Option<String>,
    #[serde(default)]
    pub to_value: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    pub changed_at: DateTime<Utc>,
}

/// A Jira project tracked locally.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub key: String,
    pub id: String,
    pub name: String,
    pub enabled: bool,
    #[serde(default)]
    pub last_synced: Option<DateTime<Utc>>,
}

// --- Metadata types ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub project_id: String,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Priority {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IssueType {
    pub project_id: String,
    pub name: String,
    pub subtask: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Component {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FixVersion {
    pub id: String,
    pub name: String,
    pub released: bool,
}

/// Jira field catalog entry (`customfield_*` resolution).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JiraField {
    pub field_id: String,
    pub display_name: String,
    #[serde(default)]
    pub custom_type: Option<String>,
}

/// One flattened custom-field value for an issue.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IssueFieldValue {
    pub issue_id: String,
    #[serde(default)]
    pub issue_key: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
    pub field_id: String,
    #[serde(default)]
    pub field_name: Option<String>,
    #[serde(default)]
    pub value_text: Option<String>,
    #[serde(default)]
    pub value_json: Option<String>,
    #[serde(default)]
    pub value_type: Option<String>,
    pub synced_at: DateTime<Utc>,
}

/// All metadata for a project, returned together by `metadata.get`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMetadata {
    pub statuses: Vec<Status>,
    pub priorities: Vec<Priority>,
    pub issue_types: Vec<IssueType>,
    pub components: Vec<Component>,
    pub fix_versions: Vec<FixVersion>,
    pub labels: Vec<String>,
}

// --- Config types (docs/23, docs/30) ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct JiraConfig {
    pub endpoint: String,
    pub email: String,
    #[serde(default)]
    pub api_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncConfig {
    pub incremental_enabled: bool,
    pub margin_minutes: i64,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            incremental_enabled: true,
            margin_minutes: 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectConfig {
    pub key: String,
    pub name: String,
    pub id: String,
    pub enabled: bool,
    #[serde(default)]
    pub last_synced: Option<DateTime<Utc>>,
}

impl From<&ProjectConfig> for Project {
    fn from(p: &ProjectConfig) -> Self {
        Project {
            key: p.key.clone(),
            id: p.id.clone(),
            name: p.name.clone(),
            enabled: p.enabled,
            last_synced: p.last_synced,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConfigSettings {
    pub jira: JiraConfig,
    #[serde(default)]
    pub data_dir: Option<String>,
    #[serde(default)]
    pub sync: SyncConfig,
    #[serde(default)]
    pub projects: Vec<ProjectConfig>,
}

impl ConfigSettings {
    /// Returns a copy with the API token redacted, for display/API responses.
    pub fn redacted(&self) -> Self {
        let mut c = self.clone();
        if !c.jira.api_token.is_empty() {
            c.jira.api_token = "***".to_string();
        }
        c
    }
}

// --- Sync / result types ---

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SyncPhase {
    FetchIssues,
    Metadata,
    Flatten,
    Verify,
    Done,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProgress {
    pub project: String,
    pub phase: SyncPhase,
    pub processed: u64,
    #[serde(default)]
    pub total: Option<u64>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOutcome {
    pub project: String,
    pub success: bool,
    pub items_processed: u64,
    #[serde(default)]
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: DateTime<Utc>,
}

// --- SQL result types ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ColumnMeta {
    pub name: String,
    #[serde(rename = "type")]
    pub col_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ResultSet {
    pub columns: Vec<ColumnMeta>,
    pub rows: Vec<Vec<serde_json::Value>>,
}

/// Filters accepted by issue search (docs/50).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueFilters {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(rename = "type", default)]
    pub issue_type: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
}
