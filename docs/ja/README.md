# go-jira-rs — ドキュメント索引

go-jira-rs を **React-TS + Rust**（CLI / GUI / Web server）で構築するための仕様一式で、
AI エージェントが読み、実行できるように設計されています。**まず `AGENTS.md` から始めて
ください。**
全フェーズを通した実装手順は **`90-implementation-plan.md`** を参照してください。

## 読む順序

1. [AGENTS.md](AGENTS.md) — このプロジェクトでの作業の進め方（最初に読む）
2. [00-overview.md](00-overview.md) — 何を作るのか
3. [01-glossary.md](01-glossary.md) — 共有する語彙

## 要件と機能

- [10-requirements.md](10-requirements.md) — 機能要件と非機能要件
- [11-feature-list.md](11-feature-list.md) — フェーズタグ付きの正式な機能一覧
- [12-user-stories.md](12-user-stories.md) — v1 のユーザーストーリー

## アーキテクチャ

- [20-architecture.md](20-architecture.md) — システムの形状とレイヤリング
- [21-rust-workspace-layout.md](21-rust-workspace-layout.md) — クレートとリポジトリのレイアウト
- [22-duckdb-http-interface.md](22-duckdb-http-interface.md) — **中核的な決定: DuckDB を HTTP 経由で**
- [23-storage-layout.md](23-storage-layout.md) — オンディスクレイアウトとデータルート

## データとスキーマ

- [30-domain-models.md](30-domain-models.md) — Rust/TS/DuckDB の型マッピング
- [31-db-schema.md](31-db-schema.md) — DuckDB DDL (v1)
- [32-migration-and-export.md](32-migration-and-export.md) — マイグレーションと CSV/DuckDB エクスポート

## 外部 API と内部 API

- [40-jira-api-integration.md](40-jira-api-integration.md) — Jira Cloud REST v3
- [41-sync-pipeline.md](41-sync-pipeline.md) — 同期フェーズ
- [50-http-api-spec.md](50-http-api-spec.md) — 内部 HTTP API（+ `50-openapi.yaml`）
- [51-cli-spec.md](51-cli-spec.md) — CLI コマンド
- [52-mcp-spec.md](52-mcp-spec.md) — MCP サーバー（Model Context Protocol、v5）

## UI

- [60-ui-spec.md](60-ui-spec.md) — React-TS SPA の画面（概要）
- [61-gui-tauri-spec.md](61-gui-tauri-spec.md) — Tauri デスクトップアプリ
- [62-screen-spec.md](62-screen-spec.md) — **詳細な画面仕様**（ボタン、フィールド、オプション、状態）

## タスク、テスト、ビルド

- [70-task-breakdown.md](70-task-breakdown.md) — v1 の実装タスク（DoD）
- [71-test-strategy.md](71-test-strategy.md) — テストレイヤーとモック Jira
- [72-test-cases.md](72-test-cases.md) — v1 の受け入れケース
- [73-coding-conventions.md](73-coding-conventions.md) — Rust/TS の規約
- [74-implementation-pitfalls.md](74-implementation-pitfalls.md) — 既知の落とし穴
- [75-build-and-ci.md](75-build-and-ci.md) — ビルドコマンドと CI

## 後続フェーズ（v2〜v5）

- [80-later-phases-roadmap.md](80-later-phases-roadmap.md) — v2〜v5 のロードマップと順序（最初に読む）
- [81-snapshots-and-daily-facts.md](81-snapshots-and-daily-facts.md) — 時系列スナップショットとデイリーファクト（v2）
- [82-sprints-and-analytics.md](82-sprints-and-analytics.md) — Agile ボード/スプリント同期と分析（v2）
- [83-visualization-and-saved-objects.md](83-visualization-and-saved-objects.md) — チャート、ダッシュボード、レポート、workspace DB（v3）
- [84-git-integration.md](84-git-integration.md) — Git ワークスペース、ブランチ、PR/MR（v4）
- [85-process-runner.md](85-process-runner.md) — ストリーミング出力付きのコマンド実行（v4）
- [86-ai-agents.md](86-ai-agents.md) — AI コーディングエージェントの起動とストリーミング（v5）
- [52-mcp-spec.md](52-mcp-spec.md) — MCP サーバー（エージェント向けのデータインターフェース、v5）

## 実装計画

- [90-implementation-plan.md](90-implementation-plan.md) — マスター実装計画: マイルストーン M0〜M5、
  タスク T1〜T40、依存関係、Exit gate、リリースチェックポイント（`70-task-breakdown` と `80`〜`86` を統合）

## 主要な決定（クイックリファレンス）

- **DuckDB は HTTP 経由のみ** — `libduckdb` のリンクなし（Rust のビルドを高速に保つ）。22 を参照。
- **本プロジェクト専用に設計された形式** — オンディスク形式とワイヤ形式。
- **フェーズ制** — v1 = 設定、プロジェクト、同期、課題の読み取り、DuckDB ストア、SQL analytics。
  v1 から除外: スナップショット、スプリント、可視化、Git、プロセスランナー、AI/MCP。
- **GUI = Tauri**。Web + GUI で 1 つの共有 React-TS フロントエンド、1 つの共有 Rust `core`。

## トレーサビリティのルール

すべての v1 機能は次の流れで現れます。`11-feature-list` →（`50-http-api-spec` および/または
`51-cli-spec`）→ `31-db-schema`（永続化する場合）→ `70-task-breakdown` → `72-test-cases`。
リンクが欠けている場合は、コーディングの前に仕様を修正してください。
