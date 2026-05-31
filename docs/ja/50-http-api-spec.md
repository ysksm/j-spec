# 50 — 内部 HTTP API 仕様

React-TS フロントエンドと Rust バックエンド（web-server、および Tauri のローカルサーバ）の間の API。
RPC スタイル: JSON ボディを伴う `POST /api/{domain}.{action}`、JSON レスポンス。
進捗ストリームには SSE を使用します。機械可読な契約（contract）は `50-openapi.yaml` に維持されるべきです
（本ドキュメントと併せて作成し、そこから TS クライアントを生成します）。

## 規約

- SSE ストリーム（`GET`）を除き、すべてのエンドポイントは `POST` で `application/json` を受け付け／返します。
- 成功: HTTP 200 と以下のレスポンスボディ。
- エラー: 2xx 以外と `{ "error": { "code": "<CODE>", "message": "<human readable>" } }`。
- API トークン（Jira）は **決して** 返しません。秘匿（redact）します。

## Config

### `POST /api/config.get` → `{ config: ConfigSettings }`（トークンは秘匿済み）
### `POST /api/config.update`
ボディ: 部分的な `ConfigSettings`。→ `{ config: ConfigSettings }`
### `POST /api/config.initialize`
ボディ: `{ endpoint, email, apiToken, dataDir? }` → `{ config: ConfigSettings }`

## Projects

### `POST /api/projects.list` → `{ projects: Project[] }`（同期ステータス付き）
### `POST /api/projects.fetch` → `{ projects: Project[] }`（Jira から取得し、マージ）
### `POST /api/projects.enable`  ボディ: `{ key }` → `{ project: Project }`
### `POST /api/projects.disable` ボディ: `{ key }` → `{ project: Project }`

## Sync

### `POST /api/sync.run`
ボディ: `{ project?: string, force?: boolean }`（project を省略 = 有効なすべて）→ `{ outcome: SyncOutcome[] }`
### `POST /api/sync.status`
ボディ: `{ project?: string }` → `{ status: { project, lastSynced, running, lastOutcome }[] }`
### `GET /api/sync.progress`  （SSE）
`SyncProgress` イベントをストリーミングします: `event: progress\ndata: {json}\n\n`。`done` イベントで終了します。

## Issues

### `POST /api/issues.search`
ボディ: `{ project, filters?: { status?, assignee?, priority?, type?, labels?[] }, limit?, offset? }`
→ `{ issues: Issue[], total: number }`
### `POST /api/issues.get`
ボディ: `{ key }` → `{ issue: Issue }`
### `POST /api/issues.history`
ボディ: `{ key }` → `{ history: ChangeHistoryEntry[] }`

## Metadata

### `POST /api/metadata.get`
ボディ: `{ project }` → `{ statuses, priorities, issueTypes, components, fixVersions, labels }`

## SQL

### `POST /api/sql.execute`
ボディ: `{ project, sql, limit? }` → `{ result: ResultSet }`  （読み取り志向。安全性の注記を参照）
### `POST /api/sql.get-schema`
ボディ: `{ project }` → `{ tables: { name, columns: { name, type }[] }[] }`

## Static / SPA

- `GET /` および `/api` 以外のマッチしないルートは React-TS SPA を配信します（`web-server` のみ）。

## 安全性

- `sql.execute` はユーザ SQL を DuckDB HTTP サーバ経由で実行します。これは読み取り志向でなければなりません。可能な範囲で DDL/DML を
  拒否します（`74-implementation-pitfalls.md`）。内部のフィルタ値（issues.search）は
  パラメータ化／エスケープされ、生のユーザ入力を文字列連結することは決してありません。

## この契約のバージョニング

- `50-openapi.yaml` を本ファイルと歩調を合わせて維持します。フロントエンドの TS 型はそこから生成されるため、
  ここでの変更はクライアントの再生成を必要とします（`60-ui-spec.md`）。

## v1 のスコープ外

`issues.update`（書き戻し）、analytics/sprint/charts/dashboards/git/process/agent/mcp の各エンドポイント。
