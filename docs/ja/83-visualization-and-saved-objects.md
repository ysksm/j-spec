# 83 — Visualization & Saved Objects (v3)

> **Phase: v3.** 同期したデータをチャート、ダッシュボード、レポートに変換し、保存済みクエリ／チャート／ダッシュボードを
> 備えたプロジェクト横断の **workspace DB** を導入します。v1 の SQL および v2 のスプリント／スナップショットデータの上に構築されます。

## Purpose

- 保存済み SQL クエリから **チャート** を作成し、それを **ダッシュボード** 上に配置し、ダッシュボードを
  自己完結型の HTML レポートとして **エクスポート** できるようにします。
- これらを単一のプロジェクト横断 **workspace DB** に **saved objects** として永続化します。

## Workspace DB

`<data_root>/db/_workspace/workspace.duckdb` に配置される独立した DuckDB データベースです（v1 で予約され、v3 で作成されます）。
同じ DuckDB HTTP サーバー（`22-duckdb-http-interface.md`）経由でアクセスします。

### Schema
```sql
CREATE TABLE IF NOT EXISTS saved_queries (
  id          VARCHAR PRIMARY KEY,
  name        VARCHAR NOT NULL,
  description VARCHAR,
  sql         VARCHAR NOT NULL,     -- may contain :param placeholders
  created_at  TIMESTAMPTZ,
  updated_at  TIMESTAMPTZ
);
CREATE TABLE IF NOT EXISTS charts (
  id          VARCHAR PRIMARY KEY,
  name        VARCHAR NOT NULL,
  query_id    VARCHAR,             -- FK -> saved_queries.id (or inline sql)
  kind        VARCHAR,             -- line | area | bar | grouped-bar | stacked-bar | scatter | pie | heatmap | kpi | table
  config_json VARCHAR,            -- encoding: axes, series, group-by, colors, etc.
  created_at  TIMESTAMPTZ,
  updated_at  TIMESTAMPTZ
);
CREATE TABLE IF NOT EXISTS dashboards (
  id          VARCHAR PRIMARY KEY,
  name        VARCHAR NOT NULL,
  layout_json VARCHAR,            -- 12-column grid: [{chartId, x, y, w, h}], filters, refresh
  created_at  TIMESTAMPTZ,
  updated_at  TIMESTAMPTZ
);
```

## Charts

- サポートする種類: line、area、bar、grouped-bar、stacked-bar、scatter、pie、heatmap、KPI タイル、table。
- チャートは保存済みクエリ（またはインライン SQL）に **encoding**（`config_json`）を加えたものに結び付きます。どの列を
  x/y/series/group/label/value にマッピングするか、集計、ソート、色などです。
- レンダリングライブラリ: いずれか 1 つ（例: uPlot／ECharts／ApexCharts）を選定し、その選択を記録します。バックエンドは
  `config_json` のみを保存し、フロントエンドがレンダリングします。
- データフロー: `chart.run` は結び付いたクエリを（パラメータ付きで）DuckDB HTTP サーバー経由で実行し、行を返します。
  フロントエンドは `config_json` に従ってレンダリングします。

## Dashboards

- ダッシュボードはチャートタイルからなる 12 カラムのレスポンシブグリッドです（`layout_json`: chartId + x/y/w/h）。
- 任意のダッシュボード **フィルターバー**（全タイルに適用される共有パラメータ）および **自動更新** 間隔。
- タイルのドリルダウン: タイルをクリックすると、基となる行またはフィルタ済みビューを開けます。

## Reports (export)

- ダッシュボードを **自己完結型の HTML** ファイルとしてエクスポートします。チャート設定、レンダリング用 JS／CSS、および
  **データのスナップショット**（エクスポート時点のクエリ結果）を埋め込み、サーバーなしでオフラインでファイルを開けるようにします。
- `dashboards.export` は HTML を返す（または書き出す）し、`dashboards.import` は以前にエクスポート／
  共有されたダッシュボード定義を取り込みます。

## Parameter binding (`:param`)

保存済みクエリは名前付きプレースホルダー `:name` をサポートします。ダッシュボード／チャートが（フィルターバーまたは
固定設定から）値を供給します。バインドはパラメータ化／エスケープされ、生の文字列連結は決して行いません（`74-implementation-pitfalls.md`）。

## API additions

Saved queries: `queries.list` / `.get` / `.save` / `.delete` / `.run`。
Charts: `charts.list` / `.get` / `.save` / `.delete` / `.run`。
Dashboards: `dashboards.list` / `.get` / `.save` / `.delete` / `.export` / `.import`。
Workspace SQL: `workspace.execute` / `workspace.get-schema`（workspace DB に対する任意の SQL）。

いずれも RPC スタイルの規約に従い、`50-openapi.yaml` に追加されます。

## CLI additions (optional)

- `query save|list|get|delete|run`、`dashboard export|import`。主たる UX は web/GUI です。

## UI additions

新しい画面（構築時にはこれらについて `62-screen-spec.md` を拡張します）:
- **Charts** — ビルダー: 保存済みクエリを選び、チャートの種類を選択し、encoding をマッピングし、プレビューして保存します。
- **Dashboards** — グリッドエディタ（タイルのドラッグ／リサイズ）、フィルターバー、自動更新、ビューモード。
- **Reports** — 現在のダッシュボードを自己完結型 HTML にエクスポート、およびインポート。
- **SQL screen** に「Save as query」アクションが追加され、保存済みクエリはチャートで再利用できます。

## Tests

- workspace DB における saved-object の CRUD ラウンドトリップ。
- `queries.run`／`charts.run` の `:param` バインド（インジェクション試行を含む）。
- 各チャートの種類: あるクエリ結果が与えられたとき、encoding が期待されるシリーズ構造を生成すること。
- ダッシュボードのエクスポートが、オフラインでレンダリングできる自己完結型 HTML（データ埋め込み）を生成すること。

## Out of scope

- ダッシュボードのリアルタイム共同編集。
- スケジュールされたレポート配信（メールなど）。
