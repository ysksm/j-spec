# AGENTS.md — AI エージェント向け実装ガイド

> **このファイルを最初に読んでください。** 本プロジェクトにおけるすべての実装タスクの
> エントリーポイントです。
> 英語の原本は `docs/` 配下に、日本語版は `docs/ja/` 配下にあります（本ファイルは日本語版です）。

## このプロジェクトとは

**React-TS + Rust** で構築された Jira 同期・分析プラットフォームです。次の 3 つの形態で
提供されます。

- **CLI** — Rust バイナリ。
- **GUI** — Tauri デスクトップアプリ（Rust バックエンド + React-TS WebView）。
- **Web server** — Rust HTTP サーバー + React-TS SPA。

中核となる機能は、**Jira Cloud REST v3** からデータを取得し、それをローカルの **DuckDB**
に保存し、オフラインで **SQL analytics**（SQL 分析）を実行することです。

## 厳守すべき制約（違反禁止）

1. **DuckDB へのアクセスは、その HTTP サーバー（REST）経由でのみ行います。**
   DuckDB の `httpserver` 拡張を共有・長寿命なプロセスとして実行し、REST 経由で通信します。
   **Rust は `libduckdb` をリンクしてはいけません。** これは意図的なものであり、Rust の
   コンパイル時間を短く保つためです。
   `22-duckdb-http-interface.md` を参照してください。
2. **この仕様に従って新規に設計する。** この仕様に合わせて実装を構築してください。
   オンディスク形式および HTTP ワイヤ形式は、本プロジェクト専用に設計します。
3. **フェーズのスコープを尊重すること。** 現在のフェーズが対象とするものだけを実装して
   ください（`11-feature-list.md` を参照）。
   依頼されていない限り、後続フェーズの機能を追加しないでください。
4. **トレーサビリティ。** 実装するすべての機能は、`11-feature-list.md` にすでに存在し、
   該当する API/CLI 仕様にエントリがあり、データを永続化する場合は DB スキーマのエントリが
   あり、`70-task-breakdown.md` にタスクがあり、`72-test-cases.md` に少なくとも 1 つの
   テストケースがある必要があります。リンクが欠けている場合は、即興で進めずに、作業を止めて
   その旨を報告してください。

## 読む順序

作業に取りかかる際は、次の順序でドキュメントを読んでください。

1. `AGENTS.md`（このファイル）
2. `00-overview.md`, `01-glossary.md`
3. `11-feature-list.md` — 自分の機能とそのフェーズタグを探す
4. `20-architecture.md`, `22-duckdb-http-interface.md`
5. `30-domain-models.md`, `31-db-schema.md`
6. `40-jira-api-integration.md`, `41-sync-pipeline.md`
7. `50-http-api-spec.md`, `51-cli-spec.md`
8. `60-ui-spec.md`, `62-screen-spec.md`（フロントエンド作業の場合）
9. `70-task-breakdown.md`（自分のタスクの DoD）, `72-test-cases.md`
9. `73-coding-conventions.md`, `74-implementation-pitfalls.md`

## タスクの進め方

1. `70-task-breakdown.md` を開き、タスクを見つけます。その **Definition of Done (DoD)**、
   **dependencies**（依存関係）、**referenced docs**（参照ドキュメント）、
   **expected output files**（期待される出力ファイル）を読みます。
2. すべての依存タスクが完了していることを確認します。
3. 仕様に沿って実装します。既存のクレート/モジュールを再利用し、ロジックを重複させないで
   ください。
4. `72-test-cases.md` に指定されているとおりにテストを書きます。統合テストにはモック Jira
   サーバーを使用します（`71-test-strategy.md`）。
5. 完了を報告する前に、`cargo test` / `pnpm test` および該当する lint/typecheck を実行します。

## プロジェクトレイアウト（目標）

```
go-jira-rs/
├── docs/                     # specification documents (this folder)
├── crates/
│   ├── core/                 # domain + service + infrastructure (shared)
│   ├── cli/                  # CLI binary
│   ├── web-server/           # HTTP server + SSE
│   └── tauri-app/            # Tauri backend
├── frontend/                 # React-TS SPA (shared by web + GUI)
├── mock-jira/                # mock Jira server + fixtures (test asset)
└── Cargo.toml                # workspace
```

## 成果物と報告

- コードは、タスクの「expected output files」で指定されたクレート/ディレクトリの配下に
  配置してください。
- 完了したら、次を報告してください。どのタスクか、どのファイルを変更したか、テスト結果
  （成否と出力）、そして曖昧だった点やスコープ外だった点。
- 失敗は正直に報告してください。テストが失敗した場合やステップを飛ばした場合に、タスクが
  完了したと主張してはいけません。

## 禁止事項

- いずれかの Rust クレートに `libduckdb` をリンクすること。
- アクティブなフェーズを超えてスコープを拡大すること。
- 仕様に存在しないスキーマ/API 形状を勝手に作り出すこと — まず仕様を更新してください
  （そしてその旨を報告してください）。
