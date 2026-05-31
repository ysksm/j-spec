# 80 — Later Phases Roadmap (v2–v5)

This document is the master index for the post-v1 phases. Each feature area has its own detailed spec
(81–86, plus MCP at 52). v1 is specified across `00`–`75`; everything here builds on that foundation
(shared `core`, DuckDB-over-HTTP, the internal HTTP API, CLI, and React-TS frontend).

## Principle

Every later phase reuses the v1 architecture unchanged:
- All business logic stays in the shared `core` crate; CLI/GUI/Web remain thin shells.
- All SQL still goes through the DuckDB HTTP server (`22-duckdb-http-interface.md`) — no native linking.
- New endpoints follow the RPC-style `POST /api/{domain}.{action}` convention (`50-http-api-spec.md`)
  and are added to `50-openapi.yaml`.
- New persisted data is defined as schema additions/migrations (`31-db-schema.md`, `32-migration-and-export.md`).
- New features are added to `11-feature-list.md` and get tasks/tests like v1.

## Phases at a glance

| Phase | Theme | Feature specs | Depends on |
|-------|-------|---------------|------------|
| **v2** | Time-series & Agile | `81-snapshots-and-daily-facts.md`, `82-sprints-and-analytics.md` | v1 (issues, change history, sync) |
| **v3** | Visualization & saved objects | `83-visualization-and-saved-objects.md` | v1 (SQL), v2 (sprint/snapshot data enriches charts) |
| **v4** | Dev workflow | `84-git-integration.md`, `85-process-runner.md` | v1 (config, projects) |
| **v5** | AI | `52-mcp-spec.md`, `86-ai-agents.md` | v1 (SQL), v3 (saved objects exposed via MCP), v4 (process runner for agent launch) |

## Recommended sequencing

```
v1 ──► v2 (snapshots, sprints) ──► v3 (charts/dashboards/reports, saved objects)
                                        │
                                        ├──► v4 (git, process runner)
                                        └──► v5 (MCP, AI agents)
```

- v2 first: it deepens the data model (history → snapshots, sprints) that v3 visualizations exploit.
- v3 next: turns the data into charts/dashboards and introduces the **workspace DB** + saved objects,
  which v5/MCP then exposes to AI.
- v4 and v5 are largely independent of v3's visualization but v5's MCP saved-object tools need v3's
  workspace objects, and v5's agent launch (`86`) builds on v4's process runner (`85`).

## What each phase unlocks (summary)

- **v2 — Snapshots & daily facts** (`81`): reconstruct any issue's state at any past time; per-day
  aggregates for burndown/velocity.
- **v2 — Sprints & analytics** (`82`): pull Agile boards/sprints; sprint membership and basic analytics.
- **v3 — Visualization & saved objects** (`83`): charts (line/bar/pie/etc.), 12-column dashboards,
  self-contained HTML report export, saved queries with `:param`, and the cross-project workspace DB.
- **v4 — Git integration** (`84`): register repos under projects, branch/commit/push/pull, PR/MR create+list.
- **v4 — Process runner** (`85`): run npm/shell/scripts with streamed output (PTY), lifecycle control.
- **v5 — MCP** (`52`) & **AI agents** (`86`): expose data/saved objects to LLMs; launch coding agents
  with project context.

## Cross-cutting notes for all later phases

- **Storage**: new tables live in the per-project DB unless they are cross-project (charts/dashboards/
  saved queries → workspace DB at `db/_workspace/workspace.duckdb`). Add via migrations.
- **Safety**: keep the read-oriented SQL guard; any new write path is explicit and scoped.
- **Concurrency**: respect the single-writer rule on the DuckDB server; destructive Git/process actions
  guard against running while an agent holds the workspace (see `84`/`85`).
- **Tests**: extend the mock Jira fixtures for sprint/Agile data (v2); add integration tests per feature.

See each numbered spec for the detailed contract.
