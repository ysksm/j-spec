# 51 — CLI 仕様

バイナリ: `go-jira-rs`（Rust、`clap` ベース）。CLI は **コアサービスを直接呼び出します**（HTTP API を
経由しません）。ただしストレージには共有の DuckDB HTTP サーバを使用します。

## グローバルフラグ

| フラグ | 効果 |
|------|--------|
| `--data-dir <path>` | データルートを上書き（`23-storage-layout.md` を参照） |
| `-v, --verbose` | デバッグレベルのロギング |
| `-q, --quiet` | エラーのみ |

終了コード: `0` 成功、`1` 一般的なエラー、`2` 使用方法のエラー、`3` Jira エラー、`4` DuckDB エラー。

## コマンド（v1）

### config
- `config init --endpoint <URL> --email <EMAIL> --api-token <TOKEN> [--data-dir <PATH>]`
  設定を作成／上書きします。
- `config show` — 設定を JSON として出力します（トークンは秘匿済み）。
- `config set <key> <value>` — 単一の設定を更新します（例: `sync.marginMinutes 10`）。

### project
- `project list` — テーブル: key、name、enabled、last synced。
- `project fetch` — Jira から取得し、マージし、enabled フラグを保持します。
- `project enable <KEY>`
- `project disable <KEY>`

### sync
- `sync run [--project <KEY>] [--force] [--quiet|--verbose]`
  `--project` なし ⇒ 有効なすべてのプロジェクト。フェーズの進捗を出力します。
- `sync status [--project <KEY>]` — 最終同期時刻、チェックポイント、直近の結果。

### issue
- `issue search --project <KEY> [--status <S>] [--assignee <A>] [--type <T>] [--label <L>]... [--limit N] [--offset N]`
  デフォルトはテーブル出力。`--json` で JSON。
- `issue get <KEY> [--json]` — 課題の詳細全体。
- `issue history <KEY> [--json]` — 変更履歴テーブル。

### query
- `query exec "<SQL>" --project <KEY> [--limit N] [--format table|json|csv]`
  DuckDB HTTP サーバ経由で SQL を実行します。デフォルトの limit は 500。
- `query schema --project <KEY>` — テーブルとカラムを一覧表示します。

### version
- `version` — バージョンを出力します（ビルド時に埋め込み）。

## 出力規約

- デフォルトの人間向け出力は整列されたテーブルを使用します。`--json`（提供される場合）は機械可読な JSON を出力します。
- `query exec --format csv` はパイプ用に CSV をストリーミングします。
- エラーは stderr へ、データは stdout へ出力します。

## DuckDB サーバとのやり取り

- DB を必要とする最初のコマンドで、CLI は `duckdb-server.json` 経由で稼働中の共有サーバを検出するか、
  サーバを起動します（`22-duckdb-http-interface.md` を参照）。`--ephemeral`（オプション）は、CLI が起動した
  サーバを終了時に停止します。

## v1 のスコープ外

`git`、`process/run`、agent、mcp の各サブコマンド。`query exec` の書き込みステートメント（読み取り志向のみ）。
