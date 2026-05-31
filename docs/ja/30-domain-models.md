# 30 — ドメインモデル

ドメイン型は `core/domain/models` で定義する。以下の各テーブルは、ある概念を
**Rust 型**、**TS 型**（フロントエンド）、**DuckDB カラム**（`31-db-schema.md`）にわたって対応付ける。
すべての Rust 構造体は `serde::{Serialize, Deserialize}` を derive し、JSON では `camelCase` を使う（TS に合わせる）。

## 規約

- タイムスタンプ: Rust `chrono::DateTime<Utc>` ⇄ JSON の ISO-8601 文字列 ⇄ DuckDB `TIMESTAMPTZ`。
- オプショナル値: Rust `Option<T>` ⇄ TS `T | null` ⇄ nullable な DuckDB カラム。
- JSON として保存されるリスト／配列フィールド: Rust `Vec<String>` ⇄ TS `string[]` ⇄ JSON を保持する DuckDB `VARCHAR`。

## Issue

| Field (Rust) | Type (Rust) | TS | DuckDB column | Notes |
|--------------|-------------|----|---------------|-------|
| `id` | `String` | `string` | `id` VARCHAR PK | 数値の Jira id を文字列として保持 |
| `key` | `String` | `string` | `key` VARCHAR | `PROJ-123` |
| `project_id` | `String` | `string` | `project_id` VARCHAR | |
| `summary` | `String` | `string` | `summary` VARCHAR | |
| `description` | `Option<String>` | `string\|null` | `description` VARCHAR | プレーン／Markdown テキスト |
| `status` | `String` | `string` | `status` VARCHAR | ステータス名 |
| `status_category` | `Option<String>` | `string\|null` | `status_category` VARCHAR | |
| `priority` | `Option<String>` | `string\|null` | `priority` VARCHAR | |
| `issue_type` | `String` | `string` | `issue_type` VARCHAR | |
| `resolution` | `Option<String>` | `string\|null` | `resolution` VARCHAR | |
| `assignee` | `Option<String>` | `string\|null` | `assignee` VARCHAR | 表示名 |
| `reporter` | `Option<String>` | `string\|null` | `reporter` VARCHAR | |
| `labels` | `Vec<String>` | `string[]` | `labels` VARCHAR (JSON) | |
| `components` | `Vec<String>` | `string[]` | `components` VARCHAR (JSON) | |
| `fix_versions` | `Vec<String>` | `string[]` | `fix_versions` VARCHAR (JSON) | |
| `parent_key` | `Option<String>` | `string\|null` | `parent_key` VARCHAR | |
| `story_points` | `Option<f64>` | `number\|null` | `story_points` DOUBLE | カスタムフィールド由来 |
| `sprint` | `Option<String>` | `string\|null` | `sprint` VARCHAR | スプリント名（v2 で拡充） |
| `due_date` | `Option<DateTime<Utc>>` | `string\|null` | `due_date` TIMESTAMPTZ | |
| `created_at` | `DateTime<Utc>` | `string` | `created_date` TIMESTAMPTZ | |
| `updated_at` | `DateTime<Utc>` | `string` | `updated_date` TIMESTAMPTZ | 増分同期の起点となる |
| `resolved_at` | `Option<DateTime<Utc>>` | `string\|null` | `resolved_date` TIMESTAMPTZ | |
| `raw` | `serde_json::Value` | `unknown` | `raw_data` VARCHAR (JSON) | フラット化用の Jira issue 完全 JSON |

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
| `key` | `String` | プロジェクトキー |
| `id` | `String` | 数値 id |
| `name` | `String` | |
| `enabled` | `bool` | 同期有効 |
| `last_synced` | `Option<DateTime<Utc>>` | チェックポイント |

## メタデータ型

- `Status { project_id: String, name: String, category: String }`
- `Priority { name: String }`
- `IssueType { project_id: String, name: String, subtask: bool }`
- `Component { id: String, name: String }`
- `FixVersion { id: String, name: String, released: bool }`
- `Label(String)`（重複排除して導出）
- `JiraField { field_id: String, display_name: String, custom_type: Option<String> }`
- `IssueFieldValue { issue_id, issue_key, project_id, field_id, field_name, value_text, value_json, value_type, synced_at }`

## 設定型

```rust
struct ConfigSettings {
    jira: JiraConfig,            // endpoint, email, api_token
    data_dir: Option<String>,
    sync: SyncConfig,            // incremental_enabled, margin_minutes
    projects: Vec<ProjectConfig>,// key, name, id, enabled, last_synced
}
```

## 同期／結果型

- `SyncProgress { project: String, phase: SyncPhase, processed: u64, total: Option<u64>, message: String }`
- `SyncPhase` enum: `FetchIssues | Metadata | Flatten | Verify | Done`
- `SyncOutcome { project, success, items_processed, error: Option<String>, started_at, finished_at }`
- `ResultSet { columns: Vec<ColumnMeta>, rows: Vec<Vec<serde_json::Value>> }`（SQL 結果）

## エラー

`core::Error`（`thiserror` 経由）のバリアント:
`Config`、`Jira(status, msg)`、`Duckdb(msg)`、`NotFound`、`Validation(msg)`、`Io`、`Serde`。
各シェルはこれらを自身の表現に対応付ける（CLI の終了コード、HTTP ステータス、Tauri のエラー）。
