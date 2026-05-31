# 90 — Implementation Plan (master)

The end-to-end build plan for go-jira-rs across all phases. It sequences the v1 task breakdown
(`70-task-breakdown.md`) and the later-phase specs (`80-later-phases-roadmap.md`, `81`–`86`, `52`)
into **milestones** with entry/exit gates, dependencies, and parallelization notes.

Use this as the top-level execution guide; each task points to the spec(s) that define its contract.

## How to read this plan

- **Milestone Mn** ≈ one phase (M0 scaffolding, M1 = v1, M2 = v2, …).
- Each milestone lists **tasks** (`Tnn`) with: one-line goal, **deps**, **refs** (specs), **DoD gate**.
- v1 tasks (T1–T12) are specified in detail in `70-task-breakdown.md`; this file references them and
  adds the later-phase tasks (T13+).
- A milestone is "done" only when its **exit gate** (tests + acceptance) is green.

## Guiding rules (apply to every task)

- All logic lives in the shared `core` crate; CLI/GUI/Web stay thin (`20-architecture.md`).
- SQL only via the DuckDB HTTP server — never link `libduckdb` (`22-duckdb-http-interface.md`).
- New endpoints follow `POST /api/{domain}.{action}` and are added to `50-openapi.yaml`.
- New persisted data = a migration (`32-migration-and-export.md`) + schema entry (`31-db-schema.md`).
- Every feature is traceable: feature-list → API/CLI spec → schema → task → test case.
- Ship behind the phase scope; don't pull later-phase work forward.

---

## Milestone M0 — Foundation

Goal: a building, testable monorepo skeleton.

| Task | Goal | Deps | Refs | DoD gate |
|------|------|------|------|----------|
| **T1** | Cargo workspace + pnpm + frontend skeleton + CI | — | `21`, `75` | `cargo build` + `pnpm build` green in CI |
| **T2** | DuckDB HTTP interface (server manager + client) | T1 | `22`, `30` | `SELECT 1` + CRUD round-trip test; **no `duckdb` crate** |

**Exit gate M0**: CI builds all crates + frontend; DuckDB HTTP client passes its integration test; the
open items in `22-duckdb-http-interface.md` are resolved and the doc updated.

---

## Milestone M1 — v1 Core (config → sync → query)

Goal: usable CLI + Web/GUI that sync a project and run SQL. Tasks **T3–T12** are detailed in
`70-task-breakdown.md`; summarized here for sequencing.

| Task | Goal | Deps | Refs |
|------|------|------|------|
| **T3** | Config domain + store + CLI/API | T1 | `23`, `30`, `50`, `51` |
| **T4** | Jira client (search/issue/projects/metadata/fields) + field resolver | T1 | `40`, `30`, `71` |
| **T5** | DB schema + migrations + repositories | T2 | `31`, `32`, `30` |
| **T6** | Project service + CLI/API | T3, T4 | `11`, `50`, `51` |
| **T7** | Sync pipeline + CLI/API + SSE | T4, T5 | `41`, `40` |
| **T8** | Issue read (search/get/history) + CLI/API | T5 | `50`, `51`, `74` |
| **T9** | SQL analytics (execute/schema) + CLI/API | T2, T5 | `22`, `50`, `51` |
| **T10** | Frontend v1 screens (dashboard/projects/sync/issues/SQL) | T6–T9 | `60`, `62`, `50` |
| **T11** | Tauri GUI integration (lifecycle, embed server) | T10 | `61`, `22` |
| **T12** | Test pass & acceptance (incl. E2E core flow) | T1–T11 | `71`, `72`, `75` |

Suggested order: `T3 → T4 → T5 → T6 → T7 → T8 → T9 → T10 → T11 → T12` (T3/T4 overlap after T1;
T8/T9 overlap after T5).

**Exit gate M1 (v1 acceptance)**: all v1 cases in `72-test-cases.md` pass; E2E flow
(init → fetch → enable → sync → search → SQL) green. **This is the first shippable release.**

---

## Milestone M2 — v2 Time-series & Agile

Goal: snapshots, daily facts, sprint sync + analytics.

| Task | Goal | Deps | Refs | DoD |
|------|------|------|------|-----|
| **T13** | Snapshot schema + generation (reverse-apply changelog) | M1 | `81`, `31` | versions reconstructed; idempotent regen |
| **T14** | Daily facts generation (incremental, checkpointed) | T13 | `81` | facts match snapshots; burndown curve correct |
| **T15** | Sprint sync (Agile API: boards→sprints) + `sprints` table | M1, T4 | `82`, `40` | upsert idempotent; membership resolved |
| **T16** | Analytics endpoints (burndown/velocity/sprint summary) | T14, T15 | `81`, `82` | values match fixtures |
| **T17** | Sync pipeline phases (Snapshots, DailyFacts, Sprints) + progress | T13–T15 | `41`, `81`, `82` | new `SyncPhase` events emitted |
| **T18** | CLI additions (snapshots, sprint, analytics) | T16 | `51`, `81`, `82` | commands return correct data |
| **T19** | Mock Jira: add Agile board/sprint fixtures + tests | T15 | `71`, `82` | integration tests pass |

**Exit gate M2**: snapshot/fact idempotency + incremental correctness tests; sprint sync + velocity/
burndown tests green; new sync phases stream progress.

Parallelization: T13/T14 (snapshots) and T15 (sprints) are independent until T16/T17.

---

## Milestone M3 — v3 Visualization & saved objects

Goal: charts, dashboards, reports, and the cross-project workspace DB.

| Task | Goal | Deps | Refs | DoD |
|------|------|------|------|-----|
| **T20** | Workspace DB + schema (saved_queries/charts/dashboards) + migrations | M1 | `83`, `32` | workspace DB created; CRUD repos |
| **T21** | Saved queries service + API (`queries.*`) incl. `:param` binding | T20 | `83`, `50`, `74` | CRUD + run round-trip; injection-safe |
| **T22** | Charts service + API (`charts.*`); encoding model | T21 | `83`, `50` | each chart kind produces expected series |
| **T23** | Dashboards service + API (`dashboards.*`) incl. export/import | T22 | `83`, `50` | layout CRUD; round-trip import/export |
| **T24** | Report export (self-contained HTML with embedded data) | T23 | `83` | exported HTML renders offline |
| **T25** | Frontend: Charts / Dashboards / Reports screens + SQL "save as query" | T21–T24 | `83`, `62` | build dashboards end-to-end in UI |
| **T26** | Tests (saved-object CRUD, param binding, chart encodings, export) | T20–T25 | `71`, `83` | all v3 tests green |

**Exit gate M3**: a user can save a query, build a chart, compose a dashboard, and export a working
self-contained HTML report — all covered by tests.

Dependency: charts can consume v2 sprint/snapshot data (richer charts) but do not block on M2 structurally.

---

## Milestone M4 — v4 Dev workflow (Git + process runner)

Goal: Git workspaces/operations/PR-MR and a streaming process runner.

| Task | Goal | Deps | Refs | DoD |
|------|------|------|------|-----|
| **T27** | Git workspace/endpoint config model + API (`git.workspaces.*`, `git.endpoints.*`) | M1 | `84`, `23` | config CRUD; tokens redacted |
| **T28** | Local Git ops via `git` CLI (`git.status/branch/commit/push/...`) | T27 | `84` | ops against temp repo; path containment |
| **T29** | Provider PR/MR (`git.pr.create/list`) GitHub+GitLab | T27 | `84` | create/list against mocked provider API |
| **T30** | Process runner (start/list/get/signal/delete) + PTY + ring buffer | M1 | `85` | spawn + capture + signal tests |
| **T31** | Process streaming (WebSocket attach) + scripts discovery | T30 | `85` | live stream; late-attach buffered context |
| **T32** | Agent/process guard (block destructive Git while workspace held) | T28, T30 | `84`, `85` | 409 behavior tested |
| **T33** | Frontend: Git screen + Terminal/Process panel | T28–T31 | `84`, `85`, `62` | run a script + do a commit from UI |
| **T34** | Tests (git ops, provider mocks, process lifecycle, guard) | T27–T33 | `71`, `84`, `85` | all v4 tests green |

**Exit gate M4**: Git operations + PR/MR work against mocks; processes stream and are controllable; the
agent guard prevents unsafe concurrent Git ops.

Parallelization: Git (T27–T29) and process runner (T30–T31) are independent until the guard (T32).

---

## Milestone M5 — v5 AI (MCP + agents)

Goal: expose data to LLMs via MCP and launch/stream AI coding agents.

| Task | Goal | Deps | Refs | DoD |
|------|------|------|------|-----|
| **T35** | MCP server: transport + `initialize`/`tools/list`/`tools/call` + auth | M1 | `52` | handshake + auth tests |
| **T36** | MCP data tools (`data_query`, `schema_get`, `data_summary`, `projects_list`) | T35, T9 | `52`, `22` | read-only guard; row caps; param binding |
| **T37** | MCP saved-object tools (`query_*`/`chart_*`/`dashboard_*`) + `task_complete` | T35, M3 | `52`, `83` | CRUD via MCP matches HTTP API |
| **T38** | AI agent launch + sessions + SSE events (`agent.*`) | T35, T30 | `86`, `85` | start generates `.mcp.json`/`CONTEXT.md`; session streams |
| **T39** | Frontend: Agents screen | T38 | `86`, `62` | start an agent + watch session in UI |
| **T40** | Tests (MCP tools, auth, agent lifecycle, guard) | T35–T39 | `71`, `52`, `86` | all v5 tests green |

**Exit gate M5**: an external agent can be launched with context, connect back via MCP, query data
(read-only, capped), manage saved objects, and signal completion — covered by tests.

Dependency: T37 needs M3 (saved objects); T38 needs M4's process runner (T30).

---

## Dependency graph (milestone level)

```
M0 ──► M1 ──┬─► M2 ──► M3 ─────────────┐
            │                          ├─► M5 (MCP+agents)
            └─► M4 (git + process) ────┘
```
- M3 (saved objects) and M4 (process runner) are both prerequisites for M5.
- M2 enriches M3's charts but is not a hard structural blocker for M3.

## Cross-cutting tracks (run continuously)

- **Testing**: every task lands with its tests; keep `72-test-cases.md` authoritative and extend per phase.
- **CI**: `cargo fmt/clippy/test`, `pnpm typecheck/test/build`, Playwright E2E; gate merges (`75`).
- **OpenAPI**: update `50-openapi.yaml` with every new endpoint; regenerate the TS client.
- **Migrations**: each schema change is an ordered migration; never edit a shipped migration.
- **Docs**: when code diverges from a spec, update the spec in the same change.

## Release checkpoints

- **R1 (after M1)**: v1 — sync + SQL across CLI/GUI/Web. First public release.
- **R2 (after M2)**: time-series + sprints.
- **R3 (after M3)**: visualization + reports.
- **R4 (after M4)**: dev workflow (Git + process).
- **R5 (after M5)**: AI (MCP + agents).

## Risks & mitigations

- **DuckDB httpserver contract drift** — pin the extension version in T2; document the exact request/
  response shape; cover with the integration test.
- **Snapshot fidelity** — fields absent from Jira changelog can't be reconstructed; document and test the
  reconstructable subset (T13).
- **Custom-field instance specificity** — resolve story points/sprint by field catalog, not hardcoded ids
  (T4/T15); allow config override later.
- **Command execution surface (v4/v5)** — keep localhost-only, workspace-contained, behind the agent
  guard; never broaden the trust model silently.
- **Scope creep** — the phase gates exist to prevent pulling later work forward; enforce the exit gates.

## First actions (concrete next steps)

1. Execute **T1** (scaffold) — see `70-task-breakdown.md` and `21`/`75`.
2. Execute **T2** (DuckDB HTTP interface) and resolve the open items in `22`.
3. Proceed through M1 (`T3`→`T12`) to the v1 release gate.
