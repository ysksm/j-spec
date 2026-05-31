# 70 — タスク分解 (v1)

タスクは依存関係の順に並んでいます。各タスクには **完了条件(DoD)**、**依存(Deps)**、**参照(Refs)**(読むべきドキュメント)、**成果物(Outputs)**(コードの配置先)があります。実装者には一度に1タスクずつ渡してください。フェーズタグは `11-feature-list.md` に基づきます。

---

## T1 — リポジトリ & ワークスペースの足場
- **完了条件(DoD)**: Cargo ワークスペースが、空の `core`、`cli`、`web-server`、`tauri-app` クレートを含む状態でビルド(`cargo build`)できる。`frontend/` の Vite アプリが起動する。`pnpm install` が動作する。CI が push 時に build と lint を実行する。
- **依存(Deps)**: なし
- **参照(Refs)**: `21-rust-workspace-layout.md`、`75-build-and-ci.md`
- **成果物(Outputs)**: `Cargo.toml`、`crates/*/Cargo.toml`、`frontend/`、`.github/workflows/ci.yml`、`pnpm-workspace.yaml`

## T2 — DuckDB HTTP インターフェース
- **完了条件(DoD)**: `DuckdbServer` マネージャが DuckDB httpserver を起動/検出してヘルスチェックできる。`DuckdbHttpClient` が `query`/`execute` を実行し、型付きの `ResultSet` を返す。統合テストで `SELECT 1` と `CREATE/INSERT/SELECT` のラウンドトリップを実行する。**`duckdb` クレートはリンクしない。** `22` のこのドキュメントの未解決項目が解消され、実際のリクエスト/レスポンス形状でドキュメントが更新される。
- **依存(Deps)**: T1
- **参照(Refs)**: `22-duckdb-http-interface.md`、`30-domain-models.md`(ResultSet)
- **成果物(Outputs)**: `crates/core/src/infrastructure/duckdb/`

## T3 — Config ドメイン + ストア + CLI/API
- **完了条件(DoD)**: `ConfigSettings` モデル。OS に応じたデータルートで `settings.json` への load/save。`config init/show/set` CLI が動作する(`show` ではトークンが伏せ字になる)。`config.get/update/initialize` API が動作する。
- **依存(Deps)**: T1
- **参照(Refs)**: `23-storage-layout.md`、`30-domain-models.md`、`50-http-api-spec.md`、`51-cli-spec.md`
- **成果物(Outputs)**: `crates/core/src/{domain,service,infrastructure/config}/`、`crates/cli`、`crates/web-server`

## T4 — Jira クライアント
- **完了条件(DoD)**: リトライ/ページング付きの認証済み REST クライアント。検索(ページング、変更履歴)、課題取得、プロジェクト・ステータス・優先度・課題タイプ・コンポーネント・バージョン・フィールドの一覧取得のためのメソッド。フィールドリゾルバがストーリーポイント/スプリント/チームをマッピングする。すべて**モック Jira サーバ**に対するテストでカバーされる。
- **依存(Deps)**: T1
- **参照(Refs)**: `40-jira-api-integration.md`、`30-domain-models.md`、`71-test-strategy.md`
- **成果物(Outputs)**: `crates/core/src/infrastructure/jira/`

## T5 — DB スキーマ + マイグレーション + リポジトリ
- **完了条件(DoD)**: コード駆動のマイグレーションが、DuckDB HTTP クライアント経由で v1 の全テーブル(`31-db-schema.md`)を作成する。課題、変更履歴、メタデータ、フィールド値、同期履歴のリポジトリが冪等な upsert を行う。ユニット/統合テストで作成 + upsert の冪等性を検証する。
- **依存(Deps)**: T2
- **参照(Refs)**: `31-db-schema.md`、`32-migration-and-export.md`、`30-domain-models.md`
- **成果物(Outputs)**: `crates/core/src/infrastructure/database/`

## T6 — Project サービス + CLI/API
- **完了条件(DoD)**: core、CLI、API における `project list/fetch/enable/disable`。fetch は有効化フラグを保持したまま Jira のプロジェクトをマージする。モック Jira を使ったテスト。
- **依存(Deps)**: T3、T4
- **参照(Refs)**: `11-feature-list.md`、`50-http-api-spec.md`、`51-cli-spec.md`
- **成果物(Outputs)**: `crates/core/src/service/project*.rs`、CLI + web-server ハンドラ

## T7 — 同期パイプライン + CLI/API + SSE
- **完了条件(DoD)**: `SyncService.run` がフェーズ 1〜4(取得+履歴、メタデータ、フラット化、検証)を実装する。差分同期 + `--force`、チェックポイント更新、`sync_history` 行の記録。`sync run/status` CLI。`sync.run/status` API と SSE `sync.progress`。冪等性 + 差分のテストがモック Jira に対してパスする。
- **依存(Deps)**: T4、T5
- **参照(Refs)**: `41-sync-pipeline.md`、`40-jira-api-integration.md`、`50/51`
- **成果物(Outputs)**: `crates/core/src/service/sync*.rs`、CLI + web-server + SSE

## T8 — Issue 読み取りサービス + CLI/API
- **完了条件(DoD)**: パラメータ化された SQL(インジェクションなし)による core/CLI/API での検索(フィルタ+ページング)、取得、履歴。`metadata.get`。シードした DB に対するテスト。
- **依存(Deps)**: T5
- **参照(Refs)**: `50/51`、`30-domain-models.md`、`74-implementation-pitfalls.md`
- **成果物(Outputs)**: `crates/core/src/service/issue*.rs`、ハンドラ

## T9 — SQL 分析サービス + CLI/API
- **完了条件(DoD)**: `query exec`/`query schema`(CLI)と `sql.execute`/`sql.get-schema`(API)が DuckDB HTTP クライアント経由で実行される。行数上限の適用、読み取り指向のガード、`ResultSet` としての結果、CLI での CSV/json 出力。
- **依存(Deps)**: T2、T5
- **参照(Refs)**: `22-duckdb-http-interface.md`、`50/51`、`74`
- **成果物(Outputs)**: `crates/core/src/service/query*.rs`、ハンドラ

## T10 — フロントエンド (React-TS) v1 画面
- **完了条件(DoD)**: ダッシュボード、Projects、Sync(ライブ SSE)、Issues(検索+詳細+履歴)、SQL の各画面が API に対して動作する。`50-openapi.yaml` から生成された型付きクライアント。基本的なエラー/ローディング/空状態。
- **依存(Deps)**: T6、T7、T8、T9(API が利用可能)
- **参照(Refs)**: `60-ui-spec.md`、`62-screen-spec.md`(画面ごとのコントロール/オプション/状態)、`50-http-api-spec.md`
- **成果物(Outputs)**: `frontend/src/`

## T11 — Tauri GUI 統合
- **完了条件(DoD)**: Tauri アプリが起動し、DuckDB サーバのライフサイクルを管理し、SPA + API をローカルで提供する(オプション A)。初回起動時の設定フロー。`tauri build` が少なくとも1つの OS でバンドルを生成する。
- **依存(Deps)**: T10
- **参照(Refs)**: `61-gui-tauri-spec.md`、`22-duckdb-http-interface.md`
- **成果物(Outputs)**: `crates/tauri-app/`

## T12 — テスト実施 & 受け入れ
- **完了条件(DoD)**: `72-test-cases.md` の v1 ケースがすべてパスする。CI で `cargo test` + `pnpm test` がグリーン。コアフロー(init → fetch → enable → sync → search → SQL)の Playwright E2E がモック Jira に対してパスする。
- **依存(Deps)**: T1〜T11
- **参照(Refs)**: `71-test-strategy.md`、`72-test-cases.md`、`75-build-and-ci.md`
- **成果物(Outputs)**: 各クレートのテスト + `frontend/tests/`

---

## 推奨される順序

`T1 → T2 → T3 → T4 → T5 → T6 → T7 → T8 → T9 → T10 → T11 → T12`
(T2/T3/T4 は T1 の後に並行可能。T8 と T9 は T5 の後に並行可能。)
