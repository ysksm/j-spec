# 31 — データベーススキーマ（DuckDB、プロジェクトごと）

プロジェクトごとに 1 つの DuckDB データベースを `<data_root>/db/<PROJECT_KEY>/data.duckdb` に置く。
DDL は、DuckDB HTTP サーバーを通じて、コード駆動のマイグレーション（`32-migration-and-export.md`）で適用する。
型は `30-domain-models.md` に対応する。

## v1 のテーブル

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

### メタデータテーブル
```sql
CREATE TABLE IF NOT EXISTS statuses    (project_id VARCHAR, name VARCHAR, category VARCHAR);
CREATE TABLE IF NOT EXISTS priorities  (name VARCHAR);
CREATE TABLE IF NOT EXISTS issue_types (project_id VARCHAR, name VARCHAR, subtask BOOLEAN);
CREATE TABLE IF NOT EXISTS components  (id VARCHAR, name VARCHAR);
CREATE TABLE IF NOT EXISTS fix_versions(id VARCHAR, name VARCHAR, released BOOLEAN);
CREATE TABLE IF NOT EXISTS labels      (name VARCHAR);
CREATE TABLE IF NOT EXISTS jira_fields (field_id VARCHAR, display_name VARCHAR, custom_type VARCHAR);
```

### issue_field_values（カスタムフィールドのフラット化）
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

### sync_history（監査証跡）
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

### schema_migrations（マイグレーション追跡）
```sql
CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TIMESTAMPTZ);
```

## JSON カラムの取り扱い

- 配列フィールド（`labels`、`components`、`fix_versions`）と `raw_data` は、VARCHAR に JSON テキストとして保存する。
- 読み取り時: `CAST(col AS VARCHAR)` は有効な JSON テキストを返す。Rust クライアントがこれを `Vec<_>` / `Value` にパースする。
- SQL 分析では、これらのカラムに対して DuckDB の JSON 関数（`json_extract` など）を使用できる。

## アップサートのパターン

`issues` の DuckDB アップサート（冪等な同期）: 一致する id を `DELETE` してから `INSERT` する、あるいは
固定された DuckDB バージョンがクリーンにサポートしていれば `INSERT ... ON CONFLICT (id) DO UPDATE` を使う。
タスク 5 で決定し、その選択をここに記録すること。変更履歴は issue ごとに置き換える（`issue_id` で削除し、再挿入する）。

## 将来のテーブル（v1 には含まれない — トレーサビリティのために列挙）

- `issue_snapshots`（v2）: `valid_from` / `valid_to` を持つタイムトラベル再構成。
- `sprints`（v2）: `raw_data` を持つ Agile スプリント。
- `daily_facts`（v2）: バーンダウン／ベロシティ用の日次集計。
- ワイドビュー（`issue_fields_wide*`）（v2/v3）: 非正規化したカスタムフィールドビュー。
- ワークスペース DB テーブル（`saved_queries`、`charts`、`dashboards`）（v3）は別の DB に置く。
