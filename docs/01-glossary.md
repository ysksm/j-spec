# 01 — Glossary

Shared vocabulary. Use these exact terms in code, comments, and docs to avoid drift.

## Jira domain

| Term | Definition |
|------|------------|
| **Issue** | A Jira work item (story, bug, task, sub-task, epic). Identified by a **key** like `PROJ-123`. |
| **Issue key** | Human-readable unique id, `<PROJECT_KEY>-<number>` (e.g. `ABC-42`). |
| **Issue id** | Numeric internal Jira id (string of digits). Stable across renames. |
| **Project** | A Jira project. Identified by **project key** (e.g. `ABC`) and numeric project id. |
| **Status** | Workflow state of an issue (e.g. To Do, In Progress, Done). Has a **status category**. |
| **Status category** | Coarse grouping of statuses: `new` / `indeterminate` / `done`. |
| **Priority** | Issue priority (e.g. Highest…Lowest). Global (not per-project). |
| **Issue type** | Story / Bug / Task / Sub-task / Epic. May be a **subtask** type. |
| **Component** | A project sub-division an issue can belong to. |
| **Fix version** | A release/version an issue is targeted to or fixed in. May be **released**. |
| **Label** | Free-form tag on an issue. Derived as the distinct set across issues. |
| **Custom field** | Non-standard field defined in Jira (`customfield_NNNNN`). Examples: story points, sprint, team. |
| **Story points** | Numeric estimate, stored from a custom field. |
| **Sprint** | An Agile time-box. Belongs to a board. (v2 scope.) |
| **Board** | An Agile board grouping sprints for a project. (v2 scope.) |
| **Changelog / change history** | Field-level history of changes (field, from, to, author, timestamp). |
| **JQL** | Jira Query Language — used when fetching issues from Jira. |

## Our system

| Term | Definition |
|------|------------|
| **Core** | The shared Rust crate: domain models + services + infrastructure. |
| **Sync** | The pipeline that pulls Jira data into the local DuckDB store. |
| **Incremental sync** | Sync that only fetches issues `updated` since the last successful sync (minus a margin). |
| **Full sync** | Sync that ignores the checkpoint and re-fetches everything (`--force`). |
| **Sync margin** | Buffer time subtracted from `lastSynced` to avoid missing clock-skew/boundary updates. |
| **Checkpoint** | Stored `lastSynced` timestamp per project, used to resume/incrementally sync. |
| **Flattening** | Extracting each Jira field from raw issue JSON into rows in `issue_field_values`. |
| **Field resolver** | Component that maps custom-field ids to known concepts (story points, sprint, team). |
| **Metadata** | Statuses, priorities, issue types, components, fix versions, labels, field catalog. |
| **DuckDB HTTP server** | The shared DuckDB `httpserver` process. All SQL goes through its REST API. |
| **Data root** | The base directory holding `settings` and the `db/` folder. |
| **Workspace DB** | Cross-project DuckDB holding saved queries/charts/dashboards. (v3 scope.) |
| **Snapshot** | A reconstructed past state of an issue at a point in time. (v2 scope.) |
| **Daily fact** | Per-day aggregate row used for burndown/velocity. (v2 scope.) |

## API conventions

| Term | Definition |
|------|------------|
| **RPC-style endpoint** | `POST /api/{domain}.{action}` with a JSON body (e.g. `/api/issues.search`). |
| **SSE** | Server-Sent Events; used to stream sync progress. |
| **DoD** | Definition of Done — completion criteria for a task in `70-task-breakdown.md`. |
