# 11 — Feature List

Hierarchy: **Category → Feature**. Each feature has a **phase** tag and **priority** (P0 highest).
This is the authoritative scope list. Implement only features in the active phase.

## Phase legend

- **v1** — core + SQL analytics (current target)
- **v2** — time-series snapshots, sprints/analytics
- **v3** — visualization & saved objects
- **v4** — Git integration, process runner
- **v5** — AI / MCP

---

## Category: Configuration  (v1)

| Feature | Phase | Pri | Notes |
|---------|-------|-----|-------|
| Initialize config | v1 | P0 | endpoint, email, API token, data dir |
| Show config | v1 | P0 | redact secrets in output |
| Update config | v1 | P1 | partial updates; sync settings (margin, incremental on/off) |

## Category: Projects  (v1)

| Feature | Phase | Pri | Notes |
|---------|-------|-----|-------|
| List projects | v1 | P0 | from local config + sync status |
| Fetch projects from Jira | v1 | P0 | merge, preserve enabled flag |
| Enable / disable project | v1 | P0 | disable keeps local data |

## Category: Jira Sync  (v1)

| Feature | Phase | Pri | Notes |
|---------|-------|-----|-------|
| Fetch issues (paged, with changelog) | v1 | P0 | JQL, batch ~100 |
| Upsert issues + change history | v1 | P0 | idempotent |
| Sync metadata | v1 | P0 | statuses/priorities/types/components/versions/labels/fields |
| Custom-field flattening | v1 | P1 | into `issue_field_values` |
| Incremental sync (margin/checkpoint) | v1 | P0 | `updated >= lastSynced - margin` |
| Full sync (`--force`) | v1 | P1 | ignore checkpoint |
| Integrity verify (count compare) | v1 | P2 | non-fatal warning |
| Record sync history | v1 | P1 | `sync_history` table |
| Progress reporting (SSE for web/GUI) | v1 | P1 | phase + counts |

## Category: Issues (read)  (v1)

| Feature | Phase | Pri | Notes |
|---------|-------|-----|-------|
| Search issues (filter + paging) | v1 | P0 | by status/assignee/priority/type/labels |
| Get single issue | v1 | P0 | full field set |
| Get change history | v1 | P1 | field/from/to/author/time |

## Category: Local Storage  (v1)

| Feature | Phase | Pri | Notes |
|---------|-------|-----|-------|
| Per-project DuckDB | v1 | P0 | via HTTP server |
| Schema create / migrate | v1 | P0 | code-driven migrations |
| Data-root resolution (OS-aware) | v1 | P0 | flag > env > OS config dir |

## Category: SQL Analytics  (v1)

| Feature | Phase | Pri | Notes |
|---------|-------|-----|-------|
| Execute arbitrary SQL | v1 | P0 | row limit; read-oriented |
| Get schema (tables + columns) | v1 | P0 | introspection |
| Get metadata | v1 | P1 | convenience over metadata tables |

---

## Later phases (not v1 — listed for traceability)

Each later phase has a detailed spec; see `80-later-phases-roadmap.md` for sequencing.

| Category | Feature | Phase | Spec |
|----------|---------|-------|------|
| Snapshots | issue_snapshots (time-travel) | v2 | `81-snapshots-and-daily-facts.md` |
| Snapshots | daily_facts (burndown/velocity) | v2 | `81-snapshots-and-daily-facts.md` |
| Sprints | board + sprint sync, sprint analytics | v2 | `82-sprints-and-analytics.md` |
| Visualization | charts, dashboards, reports | v3 | `83-visualization-and-saved-objects.md` |
| Saved objects | saved queries, workspace DB | v3 | `83-visualization-and-saved-objects.md` |
| Git | workspaces, branches, commits, PR/MR | v4 | `84-git-integration.md` |
| Process runner | command execution (PTY, streaming) | v4 | `85-process-runner.md` |
| AI / MCP | MCP server | v5 | `52-mcp-spec.md` |
| AI / agents | launch & stream AI coding agents | v5 | `86-ai-agents.md` |
| Data migration | CSV / DuckDB export | as needed | `32-migration-and-export.md` |
