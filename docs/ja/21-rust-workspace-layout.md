# 21 — Rust ワークスペース & リポジトリレイアウト

## モノレポレイアウト

```
go-jira-rs/
├── Cargo.toml                 # [workspace]
├── crates/
│   ├── core/                  # shared library crate
│   │   ├── src/
│   │   │   ├── domain/        # models + repository traits + errors
│   │   │   ├── service/       # sync, issue, query, project, config, metadata
│   │   │   └── infrastructure/# jira client, duckdb-http client, config store
│   │   └── Cargo.toml
│   ├── cli/                   # binary: go-jira-rs
│   │   ├── src/ (clap commands)
│   │   └── Cargo.toml
│   ├── web-server/            # binary: HTTP API + SSE + static SPA
│   │   ├── src/ (axum handlers, router, sse)
│   │   └── Cargo.toml
│   └── tauri-app/             # Tauri backend (src-tauri)
│       ├── src/ (tauri commands)
│       └── Cargo.toml
├── frontend/                  # React-TS SPA (shared by web-server & tauri)
│   ├── src/
│   ├── package.json
│   └── vite.config.ts
├── mock-jira/                 # mock Jira server + fixtures (test asset)
├── pnpm-workspace.yaml
└── docs/                      # this folder
```

## ワークスペースの `Cargo.toml`

```toml
[workspace]
members = ["crates/core", "crates/cli", "crates/web-server", "crates/tauri-app"]
resolver = "2"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
thiserror = "2"
tracing = "0.1"
# NOTE: no duckdb crate. DuckDB is accessed over HTTP via reqwest.
```

## クレートの責務

| クレート | 責務 | 依存先 |
|-------|----------------|------------|
| `core` | domain、サービス、infra（Jira REST クライアント、DuckDB-HTTP クライアント、設定ストア） | 外部ライブラリのみ |
| `cli` | clap ベースのコマンド。core サービスを直接呼び出す | core |
| `web-server` | axum ルーター、`/api/*` ハンドラー、SSE、静的ファイル配信 | core |
| `tauri-app` | React フロントエンドと core を橋渡しする Tauri コマンド。DuckDB プロセスのライフサイクルを管理する | core |

## フロントエンドの共有

- `frontend/` は単一の React-TS アプリであり、`web-server`（静的アセットとして配信）と
  `tauri-app`（WebView 内に読み込み）の**両方**で利用される。
- フロントエンドは両方のケースで**同じ内部 HTTP API** 経由でバックエンドと通信するため、
  バックエンドに依存しない状態を保つ。（Tauri は API をローカルで配信し、web-server はネットワーク経由で配信する。）
- 型を同期させるため、TS API クライアントは `50-openapi.yaml` から生成する（`60-ui-spec.md` を参照）。

## 規約

- リポジトリ **trait** は `core/domain/repository` に置く。実装は `core/infrastructure` に置く。
- サービスは trait オブジェクトを受け取る（依存性注入）ため、フェイクを用いてユニットテストできる。
- ライブラリコードでは `unwrap()` を使わない。`core` のエラー型で `Result` を返す（`30-domain-models.md`）。

## なぜ DuckDB クレートを使わないか

`libduckdb` のリンクは Rust のビルド時間を支配的に占め、クロスコンパイルを複雑にする。
DuckDB HTTP サーバーと `reqwest` 経由で通信することで、そのコストを完全に取り除ける。`22-duckdb-http-interface.md` を参照。
