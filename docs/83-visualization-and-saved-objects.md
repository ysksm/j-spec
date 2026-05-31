# 83 — Visualization & Saved Objects (v3)

> **Phase: v3.** Turns synced data into charts, dashboards, and reports, and introduces the cross-project
> **workspace DB** with saved queries/charts/dashboards. Builds on v1 SQL and v2 sprint/snapshot data.

## Purpose

- Let users build **charts** from saved SQL queries, arrange them on **dashboards**, and **export** a
  dashboard as a self-contained HTML report.
- Persist these as **saved objects** in a single cross-project **workspace DB**.

## Workspace DB

A separate DuckDB database at `<data_root>/db/_workspace/workspace.duckdb` (reserved in v1, created in v3).
Accessed via the same DuckDB HTTP server (`22-duckdb-http-interface.md`).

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

- Supported kinds: line, area, bar, grouped-bar, stacked-bar, scatter, pie, heatmap, KPI tile, table.
- A chart binds to a saved query (or inline SQL) plus an **encoding** (`config_json`): which columns map
  to x/y/series/group/label/value, aggregation, sort, color.
- Rendering library: pick one (e.g. uPlot/ECharts/ApexCharts) and record the choice; the backend stores
  only `config_json`, the frontend renders.
- Data flow: `chart.run` executes the bound query (with params) via the DuckDB HTTP server and returns
  rows; the frontend renders per `config_json`.

## Dashboards

- A dashboard is a 12-column responsive grid of chart tiles (`layout_json`: chartId + x/y/w/h).
- Optional dashboard **filter bar** (shared params applied to all tiles) and **auto-refresh** interval.
- Tile drill-down: clicking a tile can open the underlying rows / a filtered view.

## Reports (export)

- Export a dashboard as a **self-contained HTML** file: embed the chart configs, the rendering JS/CSS, and
  a **snapshot of the data** (query results at export time) so the file opens offline with no server.
- `dashboards.export` returns (or writes) the HTML; `dashboards.import` ingests a previously exported/
  shared dashboard definition.

## Parameter binding (`:param`)

Saved queries support named placeholders `:name`. Dashboards/charts supply values (from the filter bar or
fixed config). Binding is parameterized/escaped — never raw concatenation (`74-implementation-pitfalls.md`).

## API additions

Saved queries: `queries.list` / `.get` / `.save` / `.delete` / `.run`.
Charts: `charts.list` / `.get` / `.save` / `.delete` / `.run`.
Dashboards: `dashboards.list` / `.get` / `.save` / `.delete` / `.export` / `.import`.
Workspace SQL: `workspace.execute` / `workspace.get-schema` (arbitrary SQL over the workspace DB).

All follow the RPC-style convention and are added to `50-openapi.yaml`.

## CLI additions (optional)

- `query save|list|get|delete|run`, `dashboard export|import`. Primary UX is the web/GUI.

## UI additions

New screens (extend `62-screen-spec.md` for these when built):
- **Charts** — builder: pick a saved query, choose chart kind, map encodings, preview, save.
- **Dashboards** — grid editor (drag/resize tiles), filter bar, auto-refresh, view mode.
- **Reports** — export current dashboard to self-contained HTML; import.
- **SQL screen** gains a "Save as query" action; saved queries are reusable in charts.

## Tests

- Saved-object CRUD round-trips in the workspace DB.
- `:param` binding (incl. injection attempts) for `queries.run`/`charts.run`.
- Each chart kind: given a query result, the encoding produces the expected series structure.
- Dashboard export produces a self-contained HTML that renders offline (data embedded).

## Out of scope

- Real-time collaborative editing of dashboards.
- Scheduled report delivery (email, etc.).
