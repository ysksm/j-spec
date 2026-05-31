# 11 — 機能一覧

階層構造: **カテゴリ → 機能**。各機能には**フェーズ**タグと**優先度**（P0 が最高）が付与されている。
これがスコープの正式な一覧である。アクティブなフェーズの機能のみを実装すること。

## フェーズの凡例

- **v1** — core + SQL 分析（現在のターゲット）
- **v2** — 時系列スナップショット、スプリント/分析
- **v3** — 可視化と保存オブジェクト
- **v4** — Git 連携、プロセスランナー
- **v5** — AI / MCP

---

## カテゴリ: Configuration  (v1)

| 機能 | フェーズ | 優先度 | 備考 |
|---------|-------|-----|-------|
| 設定の初期化 | v1 | P0 | endpoint、email、API token、データディレクトリ |
| 設定の表示 | v1 | P0 | 出力時にシークレットをマスクする |
| 設定の更新 | v1 | P1 | 部分更新。同期設定（マージン、増分の有効/無効） |

## カテゴリ: Projects  (v1)

| 機能 | フェーズ | 優先度 | 備考 |
|---------|-------|-----|-------|
| プロジェクト一覧 | v1 | P0 | ローカル設定 + 同期ステータスから |
| Jira からプロジェクトを取得 | v1 | P0 | マージし、enabled フラグを保持する |
| プロジェクトの有効化 / 無効化 | v1 | P0 | 無効化してもローカルデータは保持する |

## カテゴリ: Jira Sync  (v1)

| 機能 | フェーズ | 優先度 | 備考 |
|---------|-------|-----|-------|
| イシュー取得（ページング、changelog 付き） | v1 | P0 | JQL、バッチ約 100 件 |
| イシュー + 変更履歴の upsert | v1 | P0 | 冪等 |
| メタデータの同期 | v1 | P0 | statuses/priorities/types/components/versions/labels/fields |
| カスタムフィールドのフラット化 | v1 | P1 | `issue_field_values` へ |
| 増分同期（マージン/チェックポイント） | v1 | P0 | `updated >= lastSynced - margin` |
| フル同期（`--force`） | v1 | P1 | チェックポイントを無視する |
| 整合性検証（件数比較） | v1 | P2 | 致命的でない警告 |
| 同期履歴の記録 | v1 | P1 | `sync_history` テーブル |
| 進捗報告（web/GUI 向け SSE） | v1 | P1 | フェーズ + 件数 |

## カテゴリ: Issues (read)  (v1)

| 機能 | フェーズ | 優先度 | 備考 |
|---------|-------|-----|-------|
| イシュー検索（フィルター + ページング） | v1 | P0 | status/assignee/priority/type/labels による |
| 単一イシューの取得 | v1 | P0 | 全フィールドセット |
| 変更履歴の取得 | v1 | P1 | field/from/to/author/time |

## カテゴリ: Local Storage  (v1)

| 機能 | フェーズ | 優先度 | 備考 |
|---------|-------|-----|-------|
| プロジェクトごとの DuckDB | v1 | P0 | HTTP サーバー経由 |
| スキーマの作成 / マイグレーション | v1 | P0 | コード駆動のマイグレーション |
| データルートの解決（OS 考慮） | v1 | P0 | flag > env > OS 設定ディレクトリ |

## カテゴリ: SQL Analytics  (v1)

| 機能 | フェーズ | 優先度 | 備考 |
|---------|-------|-----|-------|
| 任意の SQL の実行 | v1 | P0 | 行数制限。読み取り指向 |
| スキーマの取得（テーブル + カラム） | v1 | P0 | イントロスペクション |
| メタデータの取得 | v1 | P1 | メタデータテーブルに対する便宜的機能 |

---

## 後続フェーズ（v1 ではない — トレーサビリティのために記載）

各後続フェーズには詳細仕様があります。順序は `80-later-phases-roadmap.md` を参照。

| カテゴリ | 機能 | フェーズ | 仕様 |
|----------|---------|-------|------|
| Snapshots | issue_snapshots（タイムトラベル） | v2 | `81-snapshots-and-daily-facts.md` |
| Snapshots | daily_facts（バーンダウン/ベロシティ） | v2 | `81-snapshots-and-daily-facts.md` |
| Sprints | board + sprint の同期、スプリント分析 | v2 | `82-sprints-and-analytics.md` |
| Visualization | チャート、ダッシュボード、レポート | v3 | `83-visualization-and-saved-objects.md` |
| Saved objects | 保存クエリ、ワークスペース DB | v3 | `83-visualization-and-saved-objects.md` |
| Git | ワークスペース、ブランチ、コミット、PR/MR | v4 | `84-git-integration.md` |
| Process runner | コマンド実行（PTY、ストリーミング） | v4 | `85-process-runner.md` |
| AI / MCP | MCP サーバー | v5 | `52-mcp-spec.md` |
| AI / agents | AI コーディングエージェントの起動とストリーミング | v5 | `86-ai-agents.md` |
| Data migration | CSV / DuckDB エクスポート | 必要に応じて | `32-migration-and-export.md` |
