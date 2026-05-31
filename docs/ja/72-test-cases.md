# 72 — テストケース (v1 受け入れ)

形式: **ID — 前提(Given) / 操作(When) / 期待(Then)**。これらは v1 の受け入れ基準です。`11-feature-list.md` の各機能をここの 1 つ以上のケースに対応付けてください。

## Config

- **TC-CFG-1** 前提: 設定ファイルがない。操作: `config init --endpoint … --email … --api-token …`。期待: 解決されたデータルートの下にそれらの値で `settings.json` が作成される。
- **TC-CFG-2** 前提: トークンを含む設定ファイルがある。操作: `config show`。期待: 出力には設定が表示され、トークンは伏せ字になる(例: `***`)。
- **TC-CFG-3** 前提: 設定ファイルがある。操作: `config set sync.marginMinutes 10`。期待: 値が永続化される。
- **TC-CFG-4** 前提: `--data-dir /tmp/x`。操作: 任意のコマンドを実行。期待: 状態は `/tmp/x` の下で読み書きされる。

## Projects

- **TC-PRJ-1** 前提: 3 つのプロジェクトを持つモック Jira。操作: `project fetch`。期待: `project list` に 3 つすべてが表示される。
- **TC-PRJ-2** 前提: プロジェクト ABC が有効化済み。操作: 再度 `project fetch`。期待: ABC は有効化されたまま(フラグが保持される)。
- **TC-PRJ-3** 操作: `project enable ABC` の後 `project disable ABC`。期待: 有効化フラグが切り替わり、無効化しても ABC のローカルデータは削除されない。

## Sync

- **TC-SYNC-1** 前提: ABC が有効化済みでモックフィクスチャがある。操作: `sync run --project ABC`。期待: `issues`、`issue_change_history`、メタデータの各テーブルが投入される。`sync_history` に成功行がある。`lastSynced` が設定される。
- **TC-SYNC-2 (冪等性)** 操作: `sync run` を 2 回実行。期待: 課題の行数が変わらず、変更履歴の重複行が存在しない。
- **TC-SYNC-3 (差分)** 前提: 完了済みの同期がある。操作: 1 件のフィクスチャ課題の `updated` が進み、2 回目の `sync run` が発生。期待: 変更された課題のみが取得され、最終的な DB 状態がフル同期と等しくなる。
- **TC-SYNC-4 (force)** 操作: `sync run --force`。期待: チェックポイントに関係なくすべての課題が再取得され、重複が生じない。
- **TC-SYNC-5 (フラット化)** 同期後、期待: `issue_field_values` にカスタムフィールドの行があり、フィクスチャに存在する箇所では解決済みの `story_points`/`sprint` が `issues` の行に現れる。
- **TC-SYNC-6 (進捗)** `sync run` の最中、期待: SSE `sync.progress` がフェーズごとにイベントを発行し、`done`/結果イベントで終わる。
- **TC-SYNC-7 (失敗)** 前提: 同期の途中でモックが(リトライ後に)500 を返す。期待: 同期が中断され、失敗行が記録され、`lastSynced` は変更されないまま残る。

## Issues (読み取り)

- **TC-ISS-1** 前提: 同期済みの ABC。操作: `issue search --project ABC --status "In Progress"`。期待: 進行中の課題のみが返り、正確な合計とともに正しくページングされる。
- **TC-ISS-2** 操作: `issue get ABC-1`。期待: 完全なフィールド詳細が返る。
- **TC-ISS-3** 操作: `issue history ABC-1`。期待: 変更履歴のエントリが時系列順に返る。
- **TC-ISS-4 (インジェクション)** 前提: フィルタ値 `' OR '1'='1`。操作: `issues.search`。期待: リテラルとして扱われる(行が漏れない)— パラメータ化/エスケープが機能する。

## SQL 分析

- **TC-SQL-1** 操作: `query exec "SELECT count(*) FROM issues" --project ABC`。期待: カウントが同期された課題数と一致する。
- **TC-SQL-2** 操作: `query schema --project ABC`。期待: v1 の全テーブルとそのカラムが一覧表示される。
- **TC-SQL-3** 前提: 無効な SQL 文字列。操作: 実行。期待: DuckDB のエラーメッセージがそのまま表面化し、プロセス/エンドポイントがクラッシュしない。
- **TC-SQL-4 (読み取り指向)** 操作: 書き込み文(例: `DROP TABLE issues`)を `sql.execute` に送る。期待: 読み取り指向のガードに従って拒否される(またはそれ以外の方法で防止される)。

## DuckDB HTTP サーバ

- **TC-DDB-1** 前提: 実行中のサーバがない。操作: DB を使うコマンドを実行。期待: サーバが起動し、ヘルスチェックがグリーンになり、`duckdb-server.json` が書き込まれる。
- **TC-DDB-2** 前提: 実行中のサーバがある。操作: 2 つ目のフロントエンドが起動。期待: 既存のサーバを検出して再利用する(同じデータルートに対して 2 つ目のプロセスを起動しない)。
- **TC-DDB-3** 前提: サーバが kill される。操作: クエリを実行。期待: クライアントがリトライする/明確なエラーを報告する。

## エンドツーエンド (web/GUI)

- **TC-E2E-1** Web UI を通した完全なフロー: 設定の初期化 → プロジェクトの取得 → プロジェクトの有効化 → 同期の実行(SSE 進捗の確認)→ 課題の検索 → SQL クエリの実行 → 結果の確認。すべてのステップがモック Jira に対して成功する。

## フロントエンド間のパリティ

- **TC-PAR-1** 同一の `issue search` フィルタが、CLI 経由と API/UI 経由で同等の結果を返す。
