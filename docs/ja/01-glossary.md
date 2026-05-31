# 01 — 用語集

共有する語彙。乖離を避けるため、コード・コメント・ドキュメントではこれらの用語を正確に
使用してください。

## Jira domain

| Term | Definition |
|------|------------|
| **Issue** | Jira の作業項目（story、bug、task、sub-task、epic）。`PROJ-123` のような **key** で識別される。 |
| **Issue key** | 人間が読める一意の id。`<PROJECT_KEY>-<number>`（例: `ABC-42`）。 |
| **Issue id** | Jira 内部の数値 id（数字の文字列）。リネームをまたいでも不変。 |
| **Project** | Jira のプロジェクト。**project key**（例: `ABC`）と数値の project id で識別される。 |
| **Status** | 課題のワークフロー状態（例: To Do、In Progress、Done）。**status category** を持つ。 |
| **Status category** | ステータスの粗いグルーピング: `new` / `indeterminate` / `done`。 |
| **Priority** | 課題の優先度（例: Highest…Lowest）。グローバル（プロジェクト単位ではない）。 |
| **Issue type** | Story / Bug / Task / Sub-task / Epic。**subtask** 型のこともある。 |
| **Component** | 課題が所属しうるプロジェクトのサブディビジョン。 |
| **Fix version** | 課題が対象とする、または修正されたリリース/バージョン。**released** のこともある。 |
| **Label** | 課題上の自由形式のタグ。複数課題にまたがる一意な集合として導出される。 |
| **Custom field** | Jira で定義された非標準フィールド（`customfield_NNNNN`）。例: story points、sprint、team。 |
| **Story points** | 数値の見積もり。カスタムフィールドから格納される。 |
| **Sprint** | Agile のタイムボックス。board に属する。（v2 スコープ） |
| **Board** | プロジェクトのスプリントをまとめる Agile ボード。（v2 スコープ） |
| **Changelog / change history** | フィールド単位の変更履歴（field、from、to、author、timestamp）。 |
| **JQL** | Jira Query Language — Jira から課題を取得する際に使用される。 |

## Our system

| Term | Definition |
|------|------------|
| **Core** | 共有 Rust クレート: ドメインモデル + サービス + インフラストラクチャ。 |
| **Sync** | Jira データをローカルの DuckDB ストアに取り込むパイプライン。 |
| **Incremental sync** | 直近の成功した同期以降に `updated` された課題のみを取得する同期（マージンを差し引く）。 |
| **Full sync** | チェックポイントを無視してすべてを再取得する同期（`--force`）。 |
| **Sync margin** | クロックスキューや境界での更新の取りこぼしを避けるため、`lastSynced` から差し引くバッファ時間。 |
| **Checkpoint** | プロジェクトごとに保存される `lastSynced` のタイムスタンプ。再開/増分同期に使用される。 |
| **Flattening** | 生の課題 JSON から各 Jira フィールドを抽出し、`issue_field_values` の行にすること。 |
| **Field resolver** | カスタムフィールド id を既知の概念（story points、sprint、team）にマッピングするコンポーネント。 |
| **Metadata** | ステータス、優先度、課題タイプ、コンポーネント、修正バージョン、ラベル、フィールドカタログ。 |
| **DuckDB HTTP server** | 共有の DuckDB `httpserver` プロセス。すべての SQL はその REST API を経由する。 |
| **Data root** | `settings` と `db/` フォルダを保持するベースディレクトリ。 |
| **Workspace DB** | 保存したクエリ/チャート/ダッシュボードを保持する、プロジェクト横断の DuckDB。（v3 スコープ） |
| **Snapshot** | ある時点における課題の過去の状態を再構築したもの。（v2 スコープ） |
| **Daily fact** | burndown/velocity に使われる日次の集計行。（v2 スコープ） |

## API conventions

| Term | Definition |
|------|------------|
| **RPC-style endpoint** | JSON ボディを伴う `POST /api/{domain}.{action}`（例: `/api/issues.search`）。 |
| **SSE** | Server-Sent Events。同期の進捗をストリーミングするために使用される。 |
| **DoD** | Definition of Done — `70-task-breakdown.md` におけるタスクの完了基準。 |
