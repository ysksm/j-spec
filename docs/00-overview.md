# 00 — Product Overview

## Purpose

`go-jira-rs` is a local-first Jira sync and analytics tool. It mirrors selected Jira Cloud
projects into a local **DuckDB** database and lets users run **SQL** and structured queries
over that data — fast, offline, and without hitting Jira's rate limits repeatedly.

It is built on **Rust + React-TS**.

## Who it is for

- Engineers / PMs / analysts who want SQL-grade querying over their Jira data.
- Users who need offline access to issue data and change history.
- Teams who want a single local store they can analyze, export (CSV/DuckDB), and later visualize.

## The three delivery forms

| Form | Stack | Use case |
|------|-------|----------|
| **CLI** | Rust binary | Scripting, automation, headless sync, ad-hoc SQL |
| **GUI** | Tauri (Rust + React-TS) | Desktop app for interactive browsing & SQL |
| **Web server** | Rust HTTP + React-TS SPA | Shared/hosted access via browser |

All three share one **core** library and talk to the **same shared DuckDB HTTP server**.

## What v1 delivers

- Configuration management (Jira endpoint, auth, DB path).
- Project management (list from Jira, enable/disable sync).
- Jira sync pipeline (issues, metadata, custom-field flattening, integrity check, incremental).
- Issue browsing (search, get, change history).
- Local persistence in DuckDB (via the HTTP server).
- SQL analytics (arbitrary SQL, schema introspection, metadata access).

## What v1 explicitly does NOT do (later phases)

Time-series snapshots, sprint analytics, charts/dashboards/reports, Git integration,
process runner (command execution), AI/MCP embedding. See `11-feature-list.md` for phase tags.

## Non-goals

- Acting as a write-through Jira client (v1 is read/sync oriented; issue editing is out of v1 scope).
- Replicating every Jira feature. We sync the data needed for analytics, not the full Jira UI.
- Linking DuckDB natively into Rust (we use its HTTP server — see `22-duckdb-http-interface.md`).

## Key design decisions (summary)

- **DuckDB over HTTP** to avoid native linking and keep Rust builds fast.
- **Purpose-built on-disk and wire formats** designed for this project.
- **Phased delivery** so AI agents implement a coherent slice at a time.
- **Shared core crate** so CLI/GUI/Web never duplicate business logic.

See `01-glossary.md` for terminology, `20-architecture.md` for the system shape.
