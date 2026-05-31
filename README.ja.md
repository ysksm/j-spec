# go-jira-rs

go-jira-rs は **React-TS + Rust** で構築された Jira 同期・分析ツールで、**CLI**、**Tauri GUI**、
**Web server** として提供されます。Jira Cloud のデータをローカルの **DuckDB** ストアに同期し
（DuckDB の HTTP サーバー経由でアクセス — ネイティブリンクなし）、それに対する **SQL analytics**
（SQL 分析）を提供します。

> 本リポジトリには現在、AI 支援による実装を駆動する **仕様ドキュメント** が含まれています。
> まず **[docs/ja/AGENTS.md](docs/ja/AGENTS.md)** から、続いて **[docs/ja/README.md](docs/ja/README.md)** を読んでください。

## ステータス

- **フェーズ v1（仕様策定中）:** 設定、プロジェクト、Jira 同期、課題ブラウジング、DuckDB ローカルストア、SQL analytics。
- 後続フェーズ: スナップショット、スプリント、可視化、Git、プロセスランナー、AI/MCP。

## 中核的な決定

- **DuckDB は HTTP 経由のみ** — Rust は `libduckdb` をリンクしない（ビルドを高速に保つ）。`docs/22` を参照。
- **本プロジェクト専用に設計された形式** — オンディスク形式とワイヤ形式。
- **1 つの共有 Rust `core`** と **1 つの共有 React-TS フロントエンド** を CLI / GUI / Web で共有。

## 各要素の配置場所

```
crates/core        shared domain + services + infrastructure
crates/cli         CLI binary
crates/web-server  HTTP API + SSE + SPA hosting
crates/tauri-app   desktop app backend
frontend           React-TS SPA (web + GUI)
mock-jira          mock Jira server + fixtures (tests)
docs               specifications (read these first)
```

`docs/21-rust-workspace-layout.md` を参照してください。
