# go-jira-rs — Documentation Index

Specification set for go-jira-rs in **React-TS + Rust** (CLI / GUI / Web server),
designed to be read and executed by AI agents. **Start with `AGENTS.md`.**
For the end-to-end build sequence across all phases, see **`90-implementation-plan.md`**.

## Reading order

1. [AGENTS.md](AGENTS.md) — how to work in this project (read first)
2. [00-overview.md](00-overview.md) — what we're building
3. [01-glossary.md](01-glossary.md) — shared vocabulary

## Requirements & features

- [10-requirements.md](10-requirements.md) — functional + non-functional requirements
- [11-feature-list.md](11-feature-list.md) — authoritative feature list with phase tags
- [12-user-stories.md](12-user-stories.md) — v1 user stories

## Architecture

- [20-architecture.md](20-architecture.md) — system shape & layering
- [21-rust-workspace-layout.md](21-rust-workspace-layout.md) — crates & repo layout
- [22-duckdb-http-interface.md](22-duckdb-http-interface.md) — **core decision: DuckDB over HTTP**
- [23-storage-layout.md](23-storage-layout.md) — on-disk layout & data root

## Data & schema

- [30-domain-models.md](30-domain-models.md) — Rust/TS/DuckDB type mapping
- [31-db-schema.md](31-db-schema.md) — DuckDB DDL (v1)
- [32-migration-and-export.md](32-migration-and-export.md) — migrations & CSV/DuckDB export

## External & internal APIs

- [40-jira-api-integration.md](40-jira-api-integration.md) — Jira Cloud REST v3
- [41-sync-pipeline.md](41-sync-pipeline.md) — sync phases
- [50-http-api-spec.md](50-http-api-spec.md) — internal HTTP API (+ `50-openapi.yaml`)
- [51-cli-spec.md](51-cli-spec.md) — CLI commands
- [52-mcp-spec.md](52-mcp-spec.md) — MCP server (Model Context Protocol; v5)

## UI

- [60-ui-spec.md](60-ui-spec.md) — React-TS SPA screens (overview)
- [61-gui-tauri-spec.md](61-gui-tauri-spec.md) — Tauri desktop app
- [62-screen-spec.md](62-screen-spec.md) — **detailed screen spec** (buttons, fields, options, states)

## Tasks, tests, build

- [70-task-breakdown.md](70-task-breakdown.md) — v1 implementation tasks (DoD)
- [71-test-strategy.md](71-test-strategy.md) — test layers & mock Jira
- [72-test-cases.md](72-test-cases.md) — v1 acceptance cases
- [73-coding-conventions.md](73-coding-conventions.md) — Rust/TS conventions
- [74-implementation-pitfalls.md](74-implementation-pitfalls.md) — known gotchas
- [75-build-and-ci.md](75-build-and-ci.md) — build commands & CI

## Later phases (v2–v5)

- [80-later-phases-roadmap.md](80-later-phases-roadmap.md) — roadmap & sequencing for v2–v5 (read first)
- [81-snapshots-and-daily-facts.md](81-snapshots-and-daily-facts.md) — time-travel snapshots & daily facts (v2)
- [82-sprints-and-analytics.md](82-sprints-and-analytics.md) — Agile board/sprint sync & analytics (v2)
- [83-visualization-and-saved-objects.md](83-visualization-and-saved-objects.md) — charts, dashboards, reports, workspace DB (v3)
- [84-git-integration.md](84-git-integration.md) — Git workspaces, branches, PR/MR (v4)
- [85-process-runner.md](85-process-runner.md) — command execution with streamed output (v4)
- [86-ai-agents.md](86-ai-agents.md) — launch & stream AI coding agents (v5)
- [52-mcp-spec.md](52-mcp-spec.md) — MCP server (data interface for agents; v5)

## Implementation plan

- [90-implementation-plan.md](90-implementation-plan.md) — master build plan: milestones M0–M5, tasks
  T1–T40, dependencies, exit gates, release checkpoints (ties together `70-task-breakdown` and `80`–`86`)

## Key decisions (quick reference)

- **DuckDB over HTTP only** — no `libduckdb` linking (fast Rust builds). See 22.
- **Purpose-built formats** — on-disk and wire formats designed for this project.
- **Phased** — v1 = config, projects, sync, issue read, DuckDB store, SQL analytics.
  Excluded from v1: snapshots, sprints, visualization, Git, process runner, AI/MCP.
- **GUI = Tauri**; one shared React-TS frontend for Web + GUI; one shared Rust `core`.

## Traceability rule

Every v1 feature appears in: `11-feature-list` → (`50-http-api-spec` and/or `51-cli-spec`) →
`31-db-schema` (if it persists) → `70-task-breakdown` → `72-test-cases`. If a link is missing, fix the
specs before coding.
