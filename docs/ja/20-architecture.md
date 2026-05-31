# 20 — アーキテクチャ

## システム概要

```
            ┌──────────┐   ┌──────────────┐   ┌──────────────┐
            │   CLI    │   │  GUI (Tauri) │   │  Web server  │
            │  (Rust)  │   │ Rust+React   │   │ Rust+React   │
            └────┬─────┘   └──────┬───────┘   └──────┬───────┘
                 │                │                  │
                 └────────────────┼──────────────────┘
                                  │  (in-process calls)
                          ┌───────▼────────┐
                          │   core crate   │
                          │ domain/service/│
                          │ infrastructure │
                          └───┬────────┬───┘
                              │        │
                  HTTP (REST) │        │ HTTPS (Basic auth)
                              │        │
                   ┌──────────▼──┐  ┌──▼───────────────┐
                   │  DuckDB     │  │  Jira Cloud      │
                   │ HTTP server │  │  REST API v3     │
                   │ (shared)    │  └──────────────────┘
                   └─────────────┘
                          │
                   per-project *.duckdb files on disk
```

要点:

- **1 つの共有 core クレート**がすべてのビジネスロジックを保持する。CLI/GUI/Web はその上の薄いシェルである。
- **DuckDB へはその HTTP サーバー（REST）経由でのみアクセスする**。ネイティブリンクは行わない。`22-duckdb-http-interface.md` を参照。
- **Jira** へは REST v3 で Basic 認証を用いてアクセスする。
- **web server** と **GUI** はさらに、内部 HTTP API（`/api/...`）をそれぞれの
  React-TS フロントエンドに公開する。**CLI** は core を直接呼び出す。

## レイヤリング（依存は内側を向く）

```
domain   <-  service  <-  infrastructure  <-  (cli / web-server / tauri shells)
```

- **domain** — 純粋なデータ型と trait（インターフェース）定義。I/O なし、serde 以外の外部クレートなし。
- **service** — オーケストレーション / ビジネスロジック（同期パイプライン、イシュークエリ、SQL 実行）。
  domain + リポジトリ trait に依存する。
- **infrastructure** — 具体的な実装: Jira REST クライアント、DuckDB-HTTP クライアント（リポジトリ）、
  設定ファイルストア。domain の trait を実装する。
- **shells** — CLI コマンド、web HTTP ハンドラー、Tauri コマンド。ユーザー入力をサービスに接続する。

このレイヤリングでは、Rust のイディオム（リポジトリ用の trait、
実装のコンストラクタインジェクション）を用いている。

## 2 つの内部コントラクト

1. **内部 HTTP API**（`50-http-api-spec.md`）— React-TS フロントエンドと Rust サーバー/Tauri の間。
   RPC スタイルの `POST /api/{domain}.{action}` + 進捗用の SSE。
2. **DuckDB HTTP インターフェース**（`22-duckdb-http-interface.md`）— Rust の infrastructure 層と
   DuckDB プロセスの間。SQL が実行される唯一の経路である。

## データフロー: 同期

`shell → SyncService.run(project) → JiraClient (REST) → map/flatten → DuckdbRepository (HTTP) → tables`
進捗イベントはサービスから発行され、CLI の stdout または SSE を通じて表面化する。

## データフロー: クエリ

`shell → QueryService.exec(sql) → DuckdbHttpClient.query(sql) → rows → response`

## プロセス / ライフサイクルモデル

- **DuckDB HTTP サーバー**は、共有された長寿命のプロセスである。誰が起動するか:
  - **CLI**: まだ起動していなければオンデマンドで起動する（起動済みなら接続する）。
  - **GUI (Tauri)**: Tauri バックエンドがアプリ起動時に起動し、終了時に停止する。
  - **Web server**: サーバー起動時に起動する。
  正確なライフサイクルと接続共有のルールについては `22-duckdb-http-interface.md` を参照。
- グレースフルシャットダウン: シェルは処理中の作業をフラッシュし、DuckDB 接続を解放する。

## クレートレイアウト

`21-rust-workspace-layout.md` を参照。
