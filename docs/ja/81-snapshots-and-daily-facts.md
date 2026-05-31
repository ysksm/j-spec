# 81 — スナップショット & 日次ファクト（v2）

> **フェーズ: v2。** v1 の課題 + 変更履歴の上に構築します。タイムトラベルスナップショットと日次集計を追加します。

## 目的

- **スナップショット**: すべての課題について、変更が起きたあらゆる時点の完全な状態を再構築し、ユーザーが
  「この課題／プロジェクト全体は日付 X の時点でどのような状態だったか?」を照会できるようにします。
- **日次ファクト**: 事前に集計された日単位の行で、バーンダウン、ベロシティ、トレンドチャートを安価にします
  （v3 の可視化で多用されます）。

いずれも、v1 ですでに同期済みのデータ（`issues` + `issue_change_history`）からローカルで導出されます —
スナップショットに追加の Jira 呼び出しは不要です。日次ファクトはスナップショットから計算されます。

## データモデル — スキーマの追加

### issue_snapshots
（課題, バージョン）ごとに 1 行。バージョンとは、課題のフィールドが一定であった連続した時間区間のことです。
`valid_from`/`valid_to` がその区間を境界付けます（`valid_to` が NULL = 現在）。

```sql
CREATE TABLE IF NOT EXISTS issue_snapshots (
  issue_id     VARCHAR NOT NULL,
  issue_key    VARCHAR,
  version      INTEGER NOT NULL,       -- 1..N in chronological order
  valid_from   TIMESTAMPTZ NOT NULL,
  valid_to     TIMESTAMPTZ,           -- NULL for the current version
  -- the same issue-shaped columns as `issues` (status, priority, assignee, story_points, sprint, ...)
  status          VARCHAR,
  status_category VARCHAR,
  priority        VARCHAR,
  assignee        VARCHAR,
  issue_type      VARCHAR,
  resolution      VARCHAR,
  story_points    DOUBLE,
  sprint          VARCHAR,
  labels          VARCHAR,            -- JSON
  -- ...remaining issue columns as needed for analysis...
);
CREATE INDEX IF NOT EXISTS idx_snap_issue  ON issue_snapshots(issue_id);
CREATE INDEX IF NOT EXISTS idx_snap_window ON issue_snapshots(valid_from, valid_to);
```
DB レベルの PK はありません。`(issue_id, version)` の一意性はサービスが強制します。

### issue_daily_facts
（課題, 日）ごとに 1 行 — バーンダウン向けには（スプリント, 日）ごとに 1 行 — その日の終了時点における課題の状態を記録します。

```sql
CREATE TABLE IF NOT EXISTS issue_daily_facts (
  date         DATE NOT NULL,
  issue_id     VARCHAR NOT NULL,
  issue_key    VARCHAR,
  sprint_id    VARCHAR,
  status       VARCHAR,
  status_category VARCHAR,
  story_points DOUBLE,
  assignee     VARCHAR,
  is_done      BOOLEAN
);
CREATE INDEX IF NOT EXISTS idx_facts_date   ON issue_daily_facts(date);
CREATE INDEX IF NOT EXISTS idx_facts_sprint ON issue_daily_facts(sprint_id, date);
```

スナップショット／ファクトの生成を増分的に行えるよう、プロジェクトごとに生成チェックポイント（例: `settings.json`
内の `snapshotCheckpoint`）を追加します。

## 生成アルゴリズム

### スナップショット
各課題について:
1. **現在**のフィールドセット（`issues` から）を起点とします。
2. その課題の `issue_change_history` エントリを `changed_at` の降順で読み込みます。
3. 各変更を**逆適用**（フィールドを `from_value` に戻す）して時間を遡り、
   各変更の境界でスナップショットバージョンを発行します。
4. 最も古いバージョンの `valid_from` は課題の `created_at` であり、最新バージョンの `valid_to` は NULL です。
5. バージョンを前向きに `1..N` で番号付けし、`valid_from`/`valid_to` の区間とともに永続化します。

備考:
- 変更履歴で追跡されているフィールドのみが再構築可能です。追跡されていないフィールドは現在値を持ち越します
  （この制限を文書化すること）。
- 再生成は冪等でなければなりません。再生成時には課題のすべてのスナップショットを置き換えます。

### 日次ファクト
1. 各課題および `[created_date, today]`（またはスプリント期間）内の各日について、その日の終了時点を含む区間を持つ
   スナップショットバージョンを選びます。
2. その日のステータス／ポイント／担当者と `is_done`（status_category = done）を持つ `issue_daily_facts` の行を発行します。
3. バーンダウンでは、`sprint_id` + `date` でグループ化し、残ストーリーポイント（未完了のポイント）を合計します。

生成を安価に保つため日付範囲を限定し、チェックポイントから増分的に行えるようにします。

## 同期パイプラインへの統合

v1 のパイプライン（`41-sync-pipeline.md`）の後に、v2 向けに 2 つのフェーズを追加します。
- **フェーズ 5 — スナップショット生成**（メタデータ／フラット化の後）: スナップショットチェックポイント以降に
  変更された課題のスナップショットを再生成します。
- **フェーズ 6 — 日次ファクト**（スナップショットの後）: 影響を受ける日付範囲のファクトを再計算します。

両方について `SyncProgress` イベントを発行します（`SyncPhase` を `Snapshots`、`DailyFacts` で拡張します）。

## API の追加

- `POST /api/issues.snapshots` — ボディ `{ key, at?: datetime }` → `at` 時点の課題状態（または全バージョン）。
- `POST /api/analytics.burndown` — ボディ `{ project, sprintId }` → 日次の残ポイント系列。
- `POST /api/analytics.velocity` — ボディ `{ project, lastNSprints? }` → スプリントごとの完了ポイント。

（あるいは `issue_snapshots`/`issue_daily_facts` 上の SQL のみで公開することもできます — これらのテーブルは
v1 の SQL 画面で新しいエンドポイントなしに照会可能です。利便のためのエンドポイントは v3 のチャート向けに提供します。）

## CLI の追加

- `issue snapshots <KEY> [--at <ISO>] [--json]` — バージョン、または指定時点の状態を表示します。
- `analytics burndown --project <KEY> --sprint <ID>` / `analytics velocity --project <KEY>`。

## UI の追加（v3 がこれらを利用）

- 課題詳細の「Timeline」ビュー（時間軸上のバージョン）。
- 可視化レイヤー（`83`）でのバーンダウン／ベロシティチャート。

## テスト

- スナップショット再構築の正しさ: 既知の変更履歴フィクスチャからスナップショットを構築し、
  選んだタイムスタンプにおける状態をアサートします。
- 冪等性: スナップショット／ファクトを 2 回再生成 → 同一の行になること。
- 日次ファクトのバーンダウン: あるフィクスチャのスプリントが期待される残ポイント曲線を生成すること。

## スコープ外／制限事項

- Jira の changelog に存在しないフィールドは、過去にさかのぼって再構築できません（現在値を持ち越します）。
- コメント／作業ログの履歴は、v2 ではスナップショット化しません。
