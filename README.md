# go-jira-rs

go-jira-rs is a Jira sync and analytics tool in **React-TS + Rust**, delivered as a **CLI**, a **Tauri GUI**,
and a **Web server**. It syncs Jira Cloud data into a local **DuckDB** store (accessed over DuckDB's
HTTP server — no native linking) and provides **SQL analytics** over it.

> This repository currently contains the **specification documents** that drive AI-assisted
> implementation. Start at **[docs/AGENTS.md](docs/AGENTS.md)**, then **[docs/README.md](docs/README.md)**.

## Status

- **Phase v1 (in spec):** config, projects, Jira sync, issue browsing, DuckDB local store, SQL analytics.
- Later phases: snapshots, sprints, visualization, Git, process runner, AI/MCP.

## Core decisions

- **DuckDB over HTTP only** — Rust does not link `libduckdb` (keeps builds fast). See `docs/22`.
- **Purpose-built formats** — on-disk and wire formats designed for this project.
- **One shared Rust `core`** and **one shared React-TS frontend** across CLI / GUI / Web.

## Where things will live

```
crates/core        shared domain + services + infrastructure
crates/cli         CLI binary
crates/web-server  HTTP API + SSE + SPA hosting
crates/tauri-app   desktop app backend
frontend           React-TS SPA (web + GUI)
mock-jira          mock Jira server + fixtures (tests)
docs               specifications (read these first)
```

See `docs/21-rust-workspace-layout.md`.
