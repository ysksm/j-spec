# 82 — スプリント & 分析（v2）

> **フェーズ: v2。** アジャイルのボード／スプリント同期と基本的なスプリント分析を追加します。`81`（日次ファクトが
> バーンダウン／ベロシティを支える）と対になります。

## 目的

同期済みプロジェクトについてアジャイルの**ボード**と**スプリント**を取得し、ユーザーがスプリント単位で作業を分析できるようにします。
すなわち、課題のスプリント所属、スプリントの状態／日付、基本的な分析（コミットメント、完了、ベロシティ）です。

## Jira 連携（Agile API）

v1 の REST エンドポイント（`40-jira-api-integration.md`）に加えて、v2 では Jira Agile API を使用します。

| 目的 | エンドポイント（Agile） | 備考 |
|---------|------------------|-------|
| プロジェクトのボード | `GET /rest/agile/1.0/board?projectKeyOrId={KEY}` | ページング |
| ボードのスプリント | `GET /rest/agile/1.0/board/{boardId}/sprint` | 状態: future/active/closed |
| （任意）スプリントの課題 | `GET /rest/agile/1.0/sprint/{sprintId}/issue` | カスタムフィールドから導出できない場合 |

- 課題のスプリント所属は通常カスタムフィールドに保持されています（v1 のフィールドリゾルバで解決、`40`）。
  これを優先し、必要に応じてスプリント課題エンドポイントにフォールバックします。
- v1 と同じ認証、ページング、リトライのルールを尊重します。

## データモデル — スキーマの追加

### sprints
```sql
CREATE TABLE IF NOT EXISTS sprints (
  sprint_id   VARCHAR PRIMARY KEY,
  board_id    VARCHAR,
  name        VARCHAR,
  state       VARCHAR,            -- future | active | closed
  start_date  TIMESTAMPTZ,
  end_date    TIMESTAMPTZ,
  complete_date TIMESTAMPTZ,
  goal        VARCHAR,
  raw_data    VARCHAR             -- full Agile JSON
);
```

課題はすでに `issues` テーブル上に `sprint`（名前）を保持しており、解決可能な場合は `sprint_id` も保持しています
（v1 のフィールド解決）。v2 では、解決済みのカスタムフィールドから `issues.sprint_id` が確実に設定されるようにします。

## 同期パイプラインへの統合

パイプライン（`41-sync-pipeline.md`）に、v2 向けのフェーズを追加します。
- **フェーズ — スプリント同期**: 有効化された各プロジェクトについて、ボード → スプリントを取得し、`sprints` へ upsert します
  （`sprint_id` で冪等、`raw_data` を保存）。バーンダウンがスプリントでグループ化できるよう、
  スナップショット／日次ファクトの生成より前に実行します。

`SyncPhase` を `Sprints` で拡張し、進捗を発行します。

## 分析

ほとんどの分析は `sprints` + `issues`/`issue_daily_facts` 上の SQL です。v3 のチャートが使う利便エンドポイントを提供します。

- `POST /api/analytics.sprints.list` — ボディ `{ project }` → 件数（課題、ポイント）付きのスプリント。
- `POST /api/analytics.sprint.summary` — ボディ `{ sprintId }` → コミット済み対完了ポイント、スコープ変更。
- `POST /api/analytics.velocity` — ボディ `{ project, lastNSprints? }` → クローズ済みスプリントごとの完了ポイント。
- バーンダウンは、`81` の `issue_daily_facts` 上の `analytics.burndown` から得られます。

## CLI の追加

- `sprint list --project <KEY>` — 状態／日付と課題／ポイント件数付きのスプリント。
- `sprint summary <SPRINT_ID>` — コミットメント／完了のサマリ。

## UI の追加（v3 がレンダリング）

- 課題画面でのスプリントセレクタ（スプリントでフィルタ）。
- 可視化レイヤー（`83`）でのスプリントサマリカード + ベロシティ／バーンダウンチャート。

## テスト

- スプリント同期の upsert 冪等性（再同期 → スプリントの重複なし）。
- カスタムフィールドからのスプリント所属解決が、モック上の Agile スプリント課題エンドポイントと一致すること。
- フィクスチャのスプリントから計算したベロシティ／サマリが期待値と一致すること。
- モック Jira サーバを Agile のボード／スプリントエンドポイント + フィクスチャで拡張します。

## スコープ外

- スプリントの編集／スプリント間での課題の移動（読み取り／同期のみ）。
- ボード → スプリント一覧を超える非 Scrum ボードの細部（カンバン専用ボードにはスプリントがありません）。
