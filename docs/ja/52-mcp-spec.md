# 52 — MCP サーバー仕様

> **フェーズ: v5。** MCP は後続フェーズの機能です（`11-feature-list.md` を参照）。後で契約を
> 決め直さずに実装できるよう、設計を今のうちに定義しておきます。いくつかのツールは先行フェーズで
> 提供される機能に依存します（SQL analytics = v1、保存オブジェクト/チャート/ダッシュボード = v3）。
> MCP を構築する時点（v5）には、それらの裏付けとなる機能は揃っています。

## 目的

go-jira-rs のデータと保存オブジェクトを **Model Context Protocol (MCP)** 経由で AI アシスタント/
エージェントに公開し、LLM がローカルの DuckDB ストアへのクエリ、スキーマの確認、保存クエリ/チャート/
ダッシュボードの管理をユーザーに代わって行えるようにします（データベースへの直接アクセスは与えません）。

MCP サーバーは薄いプロトコルアダプタです。ツール呼び出しを検証し、HTTP API や CLI が使うのと同じ
core サービスに委譲します。DuckDB との通信は DuckDB HTTP クライアント（`22-duckdb-http-interface.md`）
経由でのみ行います。

## トランスポートとプロトコル

- **プロトコル**: JSON-RPC 2.0（Model Context Protocol 仕様に準拠）。
- **トランスポート**: Streamable HTTP。Rust の web-server 上の単一エンドポイント **`POST /mcp`**
  （および `/mcp/*`）にマウント（デスクトップアプリでは Tauri の組み込みローカルサーバー上 —
  `61-gui-tauri-spec.md` を参照）。
- **ステートレス**: 各リクエストは自己完結。サーバーは接続ごとのセッション状態を必須としません
  （呼び出し元の識別はリクエストごとに伝搬 — 「呼び出し元の識別」を参照）。
- **プロトコルバージョン**: 実装時に特定の MCP プロトコルリビジョンを固定し、本書に記録すること。
- **コンテンツタイプ**: リクエスト/レスポンスは `application/json`。トランスポートが求める場合は
  レスポンスをストリーミングしてもよい。

## MCP ライフサイクルメソッド

標準的な MCP メソッドを実装します。

| メソッド | 目的 |
|--------|---------|
| `initialize` | ハンドシェイク。サーバー情報 + ケイパビリティ（`tools` を広告）を返す。 |
| `tools/list` | ツールカタログ（名前、説明、JSON-Schema 入力）を返す。 |
| `tools/call` | 名前と引数でツールを呼び出し、結果を返す。 |

v5 で広告するのは **tools** ケイパビリティのみ（後で追加しない限り resources/prompts は無し）。

## 認証とバインド

- サーバーはデフォルトで **localhost** にバインド（スタック全体と同じ信頼姿勢）。
- アクセスは **ベアラートークン**で制御。クライアントは `Authorization: Bearer <token>` を送信。
  トークンは設定（`settings.json` → `mcp.token`）から読み取る。設定で MCP が無効なら `/mcp` は
  404/無効を返す。
- デフォルトで `0.0.0.0` にバインドしないこと。リモート公開はリスクを明記した上での明示的なオプトインとして文書化する。

## ツールカタログ

すべてのツールは core サービスに委譲します。「Backing」=裏付けとなる機能を提供するフェーズ。
ツール自体はそれに関わらず v5 で提供。R = 読み取り専用、W = 保存オブジェクトを変更。

| ツール | R/W | Backing | 説明 |
|------|-----|---------|-------------|
| `projects_list` | R | v1 | 設定済みプロジェクトと同期状況の一覧。 |
| `schema_get` | R | v1 | プロジェクト DuckDB（および workspace DB）のテーブル + カラム。 |
| `data_query` | R | v1 | プロジェクト DB に対して **SELECT 専用** の SQL を実行。行数上限あり。`:param` バインドに対応。 |
| `data_summary` | R | v1 | 軽量な統計: テーブルごとの行数 / プロジェクトの単純な集計。 |
| `query_list` | R | v3 | 保存クエリの一覧（workspace DB）。 |
| `query_get` | R | v3 | id で保存クエリを1件取得。 |
| `query_save` | W | v3 | 保存クエリの作成/更新（name、description、`:param` 付き SQL）。 |
| `query_delete` | W | v3 | 保存クエリの削除。 |
| `chart_list` | R | v3 | 保存チャートの一覧。 |
| `chart_get` | R | v3 | チャートを1件取得（config + 紐づくクエリ）。 |
| `chart_save` | W | v3 | チャートの作成/更新。 |
| `chart_delete` | W | v3 | チャートの削除。 |
| `dashboard_list` | R | v3 | ダッシュボードの一覧。 |
| `dashboard_get` | R | v3 | ダッシュボードを1件取得（レイアウト）。 |
| `dashboard_save` | W | v3 | ダッシュボードの作成/更新。 |
| `dashboard_delete` | W | v3 | ダッシュボードの削除。 |
| `task_complete` | — | v5 | エージェントが作業単位を完了したことを UI/エージェントホストに通知。 |

> スコープ注記: 裏付け機能（例: 保存オブジェクト）がスコープから外れた場合は、500 を返すツールを
> 出すのではなく、該当ツールを削除し、縮小したカタログを `log`/文書化する。

## ツール詳細（代表例）

### `data_query`（読み取り専用 SQL）
- **入力**（JSON Schema）:
  ```json
  {
    "type": "object",
    "required": ["project", "sql"],
    "properties": {
      "project": { "type": "string", "description": "project key" },
      "sql":     { "type": "string", "description": "a single SELECT statement" },
      "params":  { "type": "object", "description": "named values for :param placeholders" },
      "limit":   { "type": "integer", "description": "max rows (default 1000, hard cap enforced)" }
    }
  }
  ```
- **挙動**: 文が読み取り専用（SELECT/CTE のみ。DDL/DML は拒否 — Safety を参照）であることを検証し、
  `:param` 値をバインドし、DuckDB HTTP クライアント経由で実行、最大 `limit` 行を返す。
- **出力**: `{ columns: [{name,type}], rows: [[...]], rowCount, truncated: bool }`。

### `schema_get`
- **入力**: `{ project: string, includeWorkspace?: boolean }`。
- **出力**: `{ tables: [{ name, columns: [{name, type}] }] }`。`sql.get-schema`（`50-http-api-spec.md`）と同じ。

### `data_summary`
- **入力**: `{ project: string, tables?: string[] }`。
- **出力**: テーブルごとの `{ name, rowCount }` と、いくつかの安価な集計（例: ステータス別の issue 件数）。
  上限付き SELECT として実装。フルスキャンのダンプは絶対に行わない。

### `projects_list`
- **入力**: `{}` → **出力**: `{ projects: Project[] }`（`projects.list` と同じ形）。

### 保存オブジェクト CRUD（`query_*`, `chart_*`, `dashboard_*`）
- HTTP API（`50-http-api-spec.md`、v3 エンドポイント）で使う workspace サービスに 1:1 で委譲。
- `*_save` の入力はオブジェクト本体（name、description、SQL/config/layout）。`*_get`/`*_delete` は
  `id` を取り、`*_list` は `{}` を取る。

### `task_complete`
- **入力**: `{ message?: string, status?: "success" | "error", detail?: object }`。
- **挙動**: イベントバスにイベントを発行し、UI/エージェントホストが反応できるようにする。データ変更なし。

## パラメータバインド（`:param`）

- 保存クエリと `data_query` は名前付きプレースホルダ `:name` に対応。
- サーバーは `params` の値を安全にバインド（パラメータ化/適切なエスケープ）する。呼び出し元入力を
  SQL に生の文字列連結することは禁止（`74-implementation-pitfalls.md`）。

## Safety（安全性）

- **読み取り専用データアクセス**: `data_query`/`data_summary` は SELECT/CTE のみ受け付け、
  `INSERT/UPDATE/DELETE/DROP/ALTER/CREATE/ATTACH/COPY ... TO` 等は拒否。権威ある（最終的な）ガードは
  サーバーサイド。
- **行数上限**: 要求された `limit` に関わらず、ハードな最大行数（デフォルト 1000）を強制。上限に達した
  場合は `truncated: true` を設定。
- **localhost + ベアラートークン**: 前述のとおり。
- **保存オブジェクトの書き込み**（`*_save`/`*_delete`）は唯一の変更系ツールで、workspace DB のみに触れ、
  issue/同期データには触れない。
- **エラーのパススルー**: DuckDB/サービスのエラーは明確なメッセージとともに MCP ツールエラーとして返す。
  ベアラートークンやシークレットは決して漏らさない。

## 呼び出し元の識別

- 各呼び出しは、リクエストメタデータ経由で呼び出し元の識別子（例: `source` = エージェント/セッション id、
  および `sessionId`）を伴ってよい。サーバーは監査/ログのために記録するが、サーバーサイドのセッション
  状態は要求しない（ステートレストランスポート）。

## システム全体との関係

```
AI agent ──MCP (JSON-RPC/HTTP)──> /mcp handler ──> core services ──DuckDB HTTP──> DuckDB
                                                  └─> workspace service (saved objects)
```

- `/mcp` ハンドラは `crates/web-server` の `/api/*` ハンドラと兄弟関係（`crates/tauri-app` にも同等のものを用意）。
  まったく同じ core サービスを再利用 — クエリロジックの重複なし。
- DuckDB HTTP クライアントのみを使う（`22-duckdb-http-interface.md`）。DuckDB はリンクしない。

## 設定（`settings.json`）

```jsonc
{
  "mcp": {
    "enabled": false,        // デフォルト無効。/mcp を公開するには有効化
    "token": "***"           // ベアラートークン。config.get / config show では伏字
  }
}
```

- `enabled` が false のとき、`/mcp` はマウントされない（または無効を返す）。
- `mcp.token` はシークレット。設定が表示されるあらゆる場所で伏字にする（`jira.apiToken` と同じルール）。

## テスト

- 単体: ツール入力スキーマの検証。読み取り専用 SQL ガード（SELECT/CTE は許可、DDL/DML は拒否）。
  インジェクション試行を含む `:param` バインド。
- 統合: シード済み DuckDB（DuckDB HTTP サーバー経由）とモックデータに対し、HTTP 越しに
  `initialize` → `tools/list` → `tools/call` を実行。`data_query` の行数上限と `schema_get` の出力を検証。
- 認証: ベアラートークン無し/誤りのリクエストは拒否される。設定が無効 → `/mcp` は利用不可。

## スコープ外（v5 時点でも、後で追加しない限り）

- MCP の resources/prompts ケイパビリティ（v5 では `tools` のみ）。
- MCP 経由での Jira への書き戻し。
- 外部エージェントプロセスの起動（これは別機能のプロセスランナー/エージェント機能、v4 以降）。

## トレーサビリティ

本機能は `11-feature-list.md` の `AI / MCP` 行（v5）。データツールは `sql.execute`/`sql.get-schema`
のセマンティクス（`50-http-api-spec.md`）を再利用し、保存オブジェクトツールは v3 の workspace
エンドポイントを再利用。ストレージ/SQL は `22-duckdb-http-interface.md` を経由。
