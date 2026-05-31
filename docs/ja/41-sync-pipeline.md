# 41 — 同期パイプライン

`SyncService.run(project_key, force)` は、Jira データをプロジェクトの DuckDB に取り込む処理を統括します。
v1 のフェーズは逐次実行され、各フェーズの後に進捗が発行されます。

## フェーズ（v1）

### フェーズ 1 — 課題の取得
1. JQL を構築する（フル vs 増分 — `40-jira-api-integration.md` を参照）。
2. 結果をページングする（バッチ約 100）、`expand=changelog`。
3. 各課題について: `Issue` ドメインモデルにマッピングし、カスタムフィールド（story points、sprint、team）を解決する。
4. `issues` へ **Upsert** する（冪等 — `31-db-schema.md` を参照）。
5. 課題ごとに変更履歴を置き換える: `issue_id` の `issue_change_history` を削除し、パース済みエントリを挿入する。
6. 進捗のために `processed` / `total` を追跡する。

### フェーズ 2 — メタデータ同期
- ステータス、優先度、課題タイプ、コンポーネント、バージョン、およびフィールドカタログを取得する。
- 対応するメタデータテーブルを置き換える（同期ごとに新規挿入）。
- `labels` を `issues` 全体にわたるラベルの DISTINCT 集合として導出する。

### フェーズ 3 — フィールドのフラット化
- 同期した各課題について、`raw_data` JSON をパースし、フィールドごとに 1 行を `issue_field_values`
  （`field_id`、`field_name`、`value_text`、`value_json`、`value_type`、`synced_at`）に書き込む。
- その課題の以前の行を置き換える（`issue_id` で削除し、再挿入）。

### フェーズ 4 — 整合性検証（致命的ではない）
- Jira が報告するプロジェクトの課題数と、ローカルの行数を比較する。
- 不一致の場合: 警告をログに記録し、結果（outcome）に含める。同期を失敗させては **ならない**。

### 完了
- 成功時: `settings.json` 内のプロジェクトの `last_synced` チェックポイントを更新する。
- 常に: `sync_history` に 1 行を追記する（started/finished、success、items_processed、error）。

## 増分同期

- `sync.incrementalEnabled` と `sync.marginMinutes`（デフォルト 5）によって制御されます。
- 増分 JQL は `updated >= (lastSynced - margin)` を使用し、境界付近の更新の取りこぼしを防ぎます。
- `--force`（または `force=true`）は、チェックポイントを無視してフル同期を行います。
- マージンのオーバーラップにより一部の課題が再取得されますが、upsert によりこれは安全です（冪等）。

## 進捗レポート

- サービスは各ステップの後に `SyncProgress { project, phase, processed, total, message }` を発行します。
- **CLI**: stdout にレンダリングします（フェーズ + カウント）、`--quiet` で抑制、`--verbose` で詳細化します。
- **Web/GUI**: `GET /api/sync.progress` で **SSE** 経由でイベントを転送します（`50-http-api-spec.md` を参照）。

## 並行性と安全性

- **同一**プロジェクトに対して 2 つの同期を同時に実行しないでください（単一ライタールール、`22-duckdb-http-interface.md`）。
- 異なるプロジェクトの同時同期は許容されます（DB ファイルが別々のため）が、v1 ではシンプルに保ちます
  （特に指示がない限り、有効なプロジェクトは逐次同期します）。

## 失敗時の処理

- フェーズのエラーは同期を中止し、`sync_history` に失敗を記録し、チェックポイントは変更しないままにします。
  そのため次回の実行で同じウィンドウを再試行します。
- ネットワーク／Jira エラーは、中止する前に Jira クライアントのポリシーに従ってリトライされます。

## v1 のスコープ外（後続）

- スナップショット生成（`issue_snapshots`）と日次ファクト（v2）。
- Board/sprint 同期（v2）。
