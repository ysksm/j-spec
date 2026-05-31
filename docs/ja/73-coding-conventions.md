# 73 — コーディング規約

CLI/GUI/Web の一貫性を保つこと。編集時は周囲のコードのスタイルに合わせること。

## Rust

- エディション: 最新の安定版。`cargo fmt` と `cargo clippy` がクリーンであること(CI で強制)。
- **エラー**: ライブラリコードは `Result<T, core::Error>`(`thiserror`)を返す。ライブラリのパスでは `unwrap()`/`expect()` を使わない。テストおよび `main` のブートストラップで明確なメッセージを伴う場合にのみ許可される。
- **非同期**: `tokio`。HTTP は `reqwest` 経由。同期 I/O で非同期ランタイムをブロックしない。
- **レイヤリング**: ドメインは I/O を持たない。サービスはリポジトリの**トレイト**に依存する。インフラストラクチャがそれらを実装する。テスト容易性のために実装を注入する(コンストラクタ引数 / トレイトオブジェクト)。
- **命名**: 項目は `snake_case`、型は `CamelCase`、定数は `SCREAMING_CASE`。モジュールはドキュメントを反映する(`service::sync`、`infrastructure::jira`、`infrastructure::duckdb`)。
- **Serde**: ドメインの構造体は `#[serde(rename_all = "camelCase")]` 付きで `Serialize/Deserialize` を導出し、JSON が TS フロントエンドに一致するようにする。
- **ロギング**: `tracing`。ユーザー向けの進捗は Info を stdout へ。debug は `--verbose` の背後に。
- **DuckDB をリンクしない**: `duckdb` クレートを決して追加しない。SQL は `DuckdbHttpClient` を経由する。

## TypeScript / React

- 厳格な TS(`strict: true`)。明確に区切られた境界を除いて `any` を使わない。
- **API の型は生成される** — `50-openapi.yaml` から生成される。手動で重複定義しない。
- コンポーネント: 関数コンポーネント + フック。サーバ状態はクエリキャッシュに保持し、グローバル状態は最小限に。
- エラー: 共有のトースト/ハンドラ経由で `{error:{code,message}}` を表面化する。
- 命名: コンポーネントは `PascalCase`、関数/変数は `camelCase`、フックは `useX`。

## SQL

- ユーザー向けの分析 SQL はそのまま実行される(読み取り指向)。ユーザー値を含む**内部**クエリは、必ずパラメータ化またはエスケープすること(`74-implementation-pitfalls.md`)— 生の入力を決して文字列連結しない。
- INSERT では明示的なカラムリストを使う(テーブルへの `SELECT *` は使わない)。

## コミット / ブランチ

- Conventional Commit 形式のメッセージ(`feat:`、`fix:`、`docs:`、`test:`)。
- 実務上可能な限り、1 ブランチにつき 1 タスク(`70-task-breakdown.md` より)。

## ドキュメント

- コードが仕様から逸脱する場合は、**先に仕様を更新する**(または同じ変更内で)。そしてタスクレポートにそれを記載する。仕様が信頼できる情報源(source of truth)である。
