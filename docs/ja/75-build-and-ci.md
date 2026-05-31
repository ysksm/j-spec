# 75 — ビルド & CI

## 前提条件

- Rust(stable)+ Cargo。
- Node + pnpm。
- `httpserver` コミュニティ拡張付きの DuckDB(実行時にインストール/利用可能であること。バージョンを固定する)。
- GUI ビルド用の Tauri の前提条件(プラットフォームの WebView 依存物)。

## よく使うコマンド

```bash
# Rust
cargo build                  # build all crates
cargo test                   # run Rust tests (unit + integration)
cargo clippy --all-targets   # lint
cargo fmt --check            # format check

# CLI
cargo run -p cli -- <args>   # run the CLI

# Web server
cargo run -p web-server      # start the HTTP API + SPA

# Frontend
pnpm install
pnpm --filter frontend dev   # vite dev server
pnpm --filter frontend build # production build
pnpm --filter frontend test  # vitest
pnpm --filter frontend typecheck

# GUI (Tauri)
pnpm tauri dev               # run desktop app
pnpm tauri build             # bundle desktop app

# E2E
pnpm test:e2e                # Playwright (boots mock Jira + server)
```

(正確なタスク名は T1 で確定する。このドキュメントを同期させ続けること。)

## CI/開発における DuckDB 拡張

- DB を必要とするテストの前に、`httpserver` 拡張をインストール/ロードするセットアップ手順を用意する。
- テストは一時データディレクトリに対してエフェメラルな DuckDB HTTP サーバを起動する(`71-test-strategy.md`)。

## CI パイプライン (GitHub Actions)

ジョブ(PR + main への push で実行):

1. **rust** — `cargo fmt --check`、`cargo clippy`、`cargo build`、`cargo test`(DuckDB 拡張が利用可能な状態で)。
2. **web** — `pnpm install`、`pnpm typecheck`、`pnpm test`(Vitest)、`pnpm --filter frontend build`。
3. **e2e** — モック Jira + web-server を起動し、コアフローに対して Playwright を実行する。
4. **gui-build**(任意 / タグ時)— 少なくとも 1 つの OS で `pnpm tauri build`。

マージ前に CI がグリーンでなければならない。エンドツーエンドフローのテスト(TC-E2E-1)がリリースのゲートとなる。

## リリース

- バージョンはビルド時に埋め込む(CLI の `version` コマンド、GUI の about ボックス)。
- OS ごとの CLI バイナリ、web-server バイナリ、Tauri バンドルをビルドする。
- DuckDB 拡張の配布方法の選択(バンドル vs 初回起動時インストール)をアーティファクトごとに文書化する。

## モック Jira

- `mock-jira/` は独自のバイナリとしてビルドされる。CI とローカル E2E は、フィクスチャデータセットを使ってそれを起動する(`71-test-strategy.md`)。
