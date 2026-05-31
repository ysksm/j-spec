# 30 — Domain Models

Domain types are defined in `core/domain/models`. Each table below maps a concept across
**Rust type**, **TS type** (frontend), and **DuckDB column(s)** (`31-db-schema.md`).
All Rust structs derive `serde::{Serialize, Deserialize}` and use `camelCase` in JSON (matching TS).

## Conventions

- Timestamps: Rust `chrono::DateTime<Utc>` ⇄ JSON ISO-8601 string ⇄ DuckDB `TIMESTAMPTZ`.
- Optional values: Rust `Option<T>` ⇄ TS `T | null` ⇄ nullable DuckDB column.
- List/array fields stored as JSON: Rust `Vec<String>` ⇄ TS `string[]` ⇄ DuckDB `VARCHAR` holding JSON.

## Issue

| Field (Rust) | Type (Rust) | TS | DuckDB column | Notes |
|--------------|-------------|----|---------------|-------|
| `id` | `String` | `string` | `id` VARCHAR PK | numeric Jira id as string |
| `key` | `String` | `string` | `key` VARCHAR | `PROJ-123` |
| `project_id` | `String` | `string` | `project_id` VARCHAR | |
| `summary` | `String` | `string` | `summary` VARCHAR | |
| `description` | `Option<String>` | `string\|null` | `description` VARCHAR | plain/markdown text |
| `status` | `String` | `string` | `status` VARCHAR | status name |
| `status_category` | `Option<String>` | `string\|null` | `status_category` VARCHAR | |
| `priority` | `Option<String>` | `string\|null` | `priority` VARCHAR | |
| `issue_type` | `String` | `string` | `issue_type` VARCHAR | |
| `resolution` | `Option<String>` | `string\|null` | `resolution` VARCHAR | |
| `assignee` | `Option<String>` | `string\|null` | `assignee` VARCHAR | display name |
| `reporter` | `Option<String>` | `string\|null` | `reporter` VARCHAR | |
| `labels` | `Vec<String>` | `string[]` | `labels` VARCHAR (JSON) | |
| `components` | `Vec<String>` | `string[]` | `components` VARCHAR (JSON) | |
| `fix_versions` | `Vec<String>` | `string[]` | `fix_versions` VARCHAR (JSON) | |
| `parent_key` | `Option<String>` | `string\|null` | `parent_key` VARCHAR | |
| `story_points` | `Option<f64>` | `number\|null` | `story_points` DOUBLE | from custom field |
| `sprint` | `Option<String>` | `string\|null` | `sprint` VARCHAR | sprint name (v2 enriches) |
| `due_date` | `Option<DateTime<Utc>>` | `string\|null` | `due_date` TIMESTAMPTZ | |
| `created_at` | `DateTime<Utc>` | `string` | `created_date` TIMESTAMPTZ | |
| `updated_at` | `DateTime<Utc>` | `string` | `updated_date` TIMESTAMPTZ | drives incremental sync |
| `resolved_at` | `Option<DateTime<Utc>>` | `string\|null` | `resolved_date` TIMESTAMPTZ | |
| `raw` | `serde_json::Value` | `unknown` | `raw_data` VARCHAR (JSON) | full Jira issue JSON for flattening |

## ChangeHistoryEntry

| Field | Rust | DuckDB column |
|-------|------|---------------|
| `issue_id` | `String` | `issue_id` |
| `field` | `String` | `field` |
| `from_value` | `Option<String>` | `from_value` |
| `to_value` | `Option<String>` | `to_value` |
| `author` | `Option<String>` | `author_display_name` |
| `changed_at` | `DateTime<Utc>` | `changed_at` |

## Project

| Field | Rust | Notes |
|-------|------|-------|
| `key` | `String` | project key |
| `id` | `String` | numeric id |
| `name` | `String` | |
| `enabled` | `bool` | sync enabled |
| `last_synced` | `Option<DateTime<Utc>>` | checkpoint |

## Metadata types

- `Status { project_id: String, name: String, category: String }`
- `Priority { name: String }`
- `IssueType { project_id: String, name: String, subtask: bool }`
- `Component { id: String, name: String }`
- `FixVersion { id: String, name: String, released: bool }`
- `Label(String)` (derived distinct)
- `JiraField { field_id: String, display_name: String, custom_type: Option<String> }`
- `IssueFieldValue { issue_id, issue_key, project_id, field_id, field_name, value_text, value_json, value_type, synced_at }`

## Config types

```rust
struct ConfigSettings {
    jira: JiraConfig,            // endpoint, email, api_token
    data_dir: Option<String>,
    sync: SyncConfig,            // incremental_enabled, margin_minutes
    projects: Vec<ProjectConfig>,// key, name, id, enabled, last_synced
}
```

## Sync/result types

- `SyncProgress { project: String, phase: SyncPhase, processed: u64, total: Option<u64>, message: String }`
- `SyncPhase` enum: `FetchIssues | Metadata | Flatten | Verify | Done`
- `SyncOutcome { project, success, items_processed, error: Option<String>, started_at, finished_at }`
- `ResultSet { columns: Vec<ColumnMeta>, rows: Vec<Vec<serde_json::Value>> }` (SQL results)

## Errors

`core::Error` (via `thiserror`) variants:
`Config`, `Jira(status, msg)`, `Duckdb(msg)`, `NotFound`, `Validation(msg)`, `Io`, `Serde`.
Each shell maps these to its own surface (CLI exit code, HTTP status, Tauri error).
