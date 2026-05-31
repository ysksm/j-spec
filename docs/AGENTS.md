# AGENTS.md — Implementation Guide for AI Agents

> **Read this file first.** It is the entry point for every implementation task in this project.
> All other documents live under `docs/` and are written in English.

## What this project is

A Jira sync & analytics platform built with **React-TS + Rust**. It ships in three forms:

- **CLI** — Rust binary.
- **GUI** — Tauri desktop app (Rust backend + React-TS WebView).
- **Web server** — Rust HTTP server + React-TS SPA.

The core capability: pull data from **Jira Cloud REST v3**, store it locally in **DuckDB**,
and run **SQL analytics** on it offline.

## Hard constraints (do not violate)

1. **DuckDB is accessed only over its HTTP server (REST).**
   We run the DuckDB `httpserver` extension as a shared, long-lived process and talk to it via REST.
   **Rust must NOT link `libduckdb`.** This is deliberate — it keeps Rust compile times low.
   See `22-duckdb-http-interface.md`.
2. **Design fresh per these specs.** Build the implementation to match these specifications.
   On-disk and HTTP-wire formats are designed for this project.
3. **Respect the phase scope.** Only implement what the current phase covers (see `11-feature-list.md`).
   Do not add features from later phases without being asked.
4. **Traceability.** Every feature you implement must already exist in `11-feature-list.md`,
   have an entry in the relevant API/CLI spec, a DB-schema entry if it persists data, a task in
   `70-task-breakdown.md`, and at least one test case in `72-test-cases.md`. If a link is missing,
   stop and flag it rather than improvising.

## Reading order

When picking up work, read documents in this order:

1. `AGENTS.md` (this file)
2. `00-overview.md`, `01-glossary.md`
3. `11-feature-list.md` — find your feature and its phase tag
4. `20-architecture.md`, `22-duckdb-http-interface.md`
5. `30-domain-models.md`, `31-db-schema.md`
6. `40-jira-api-integration.md`, `41-sync-pipeline.md`
7. `50-http-api-spec.md`, `51-cli-spec.md`
8. `60-ui-spec.md`, `62-screen-spec.md` (for frontend work)
9. `70-task-breakdown.md` (your task's DoD), `72-test-cases.md`
9. `73-coding-conventions.md`, `74-implementation-pitfalls.md`

## How to work a task

1. Open `70-task-breakdown.md`, find the task. Read its **Definition of Done (DoD)**,
   **dependencies**, **referenced docs**, and **expected output files**.
2. Confirm all dependency tasks are complete.
3. Implement against the specs. Reuse existing crates/modules; do not duplicate logic.
4. Write tests as specified in `72-test-cases.md`. Use the mock Jira server for integration tests
   (`71-test-strategy.md`).
5. Run `cargo test` / `pnpm test` and the relevant lint/typecheck before reporting done.

## Project layout (target)

```
go-jira-rs/
├── docs/                     # specification documents (this folder)
├── crates/
│   ├── core/                 # domain + service + infrastructure (shared)
│   ├── cli/                  # CLI binary
│   ├── web-server/           # HTTP server + SSE
│   └── tauri-app/            # Tauri backend
├── frontend/                 # React-TS SPA (shared by web + GUI)
├── mock-jira/                # mock Jira server + fixtures (test asset)
└── Cargo.toml                # workspace
```

## Output & reporting

- Place code under the crate/dir named in the task's "expected output files".
- When done, report: which task, which files changed, test results (pass/fail with output),
  and anything that was ambiguous or out of scope.
- Report failures honestly. Do not claim a task is done if tests fail or a step was skipped.

## Forbidden

- Linking `libduckdb` into any Rust crate.
- Expanding scope beyond the active phase.
- Inventing schema/API shapes that aren't in the specs — update the spec first (and flag it).
