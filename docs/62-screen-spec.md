# 62 — Detailed Screen Specification (v1)

Screen-by-screen spec for the React-TS SPA. Covers every screen's **layout, components, buttons,
input fields, options/choices, validation, states, and the API calls each control triggers**.
Complements `60-ui-spec.md` (overview) and is bound to `50-http-api-spec.md` / `50-openapi.yaml`.

Conventions used in this doc:
- **Button**: `Label` → action (API/operation), enabled/disabled rule.
- **Field**: name — input type, required?, validation, default.
- **Option set**: the allowed values of a select/dropdown and where they come from.
- **State**: loading / empty / error / success behavior.

---

## 0. App shell (global layout)

```
┌───────────────────────────────────────────────────────────┐
│ Top bar:  [logo go-jira-rs]   [project selector ▾]   [⚙ Settings] │
├──────────┬────────────────────────────────────────────────┤
│ Sidebar  │  Main content (routed screen)                   │
│ • Dashboard                                                 │
│ • Projects                                                  │
│ • Sync                                                      │
│ • Issues                                                    │
│ • SQL                                                       │
└──────────┴────────────────────────────────────────────────┘
            Toast container (bottom-right) for errors/success
```

**Top bar**
- **Logo / app name** → navigates to `/` (Dashboard).
- **Project selector** (dropdown) — select the "active project" used by Issues/SQL screens.
  - Options: enabled projects from `projects.list` (`key — name`). Plus a leading "All projects" only
    where applicable (Dashboard). Default: first enabled project, persisted in localStorage.
  - Empty state: if no enabled project, shows "No project — go to Projects" linking to `/projects`.
- **Settings button** `⚙` → navigates to `/settings`.

**Sidebar** — nav links (Dashboard/Projects/Sync/Issues/SQL). Active route highlighted.
Issues/SQL are disabled (greyed, tooltip "Select & sync a project first") until an active project with
`lastSynced != null` exists.

**Global states**
- Any API error → red toast with `error.message`; 4xx shows the message, 5xx shows "Server error".
- Initial app load with no config → redirect to **First-run / Onboarding** (§1).

---

## 1. First-run / Onboarding  (route `/welcome`)

Shown when `config.get` returns no Jira endpoint configured.

**Layout**: centered card, single step form.

**Fields**
| Field | Type | Required | Validation | Default |
|-------|------|----------|------------|---------|
| Jira endpoint URL | text (url) | yes | must be `https://…`, non-empty | empty |
| Email | text (email) | yes | valid email format | empty |
| API token | password | yes | non-empty | empty |
| Data directory | text | no | absolute path if provided | empty (=OS default) |

**Buttons**
- `Test connection` → optional: calls `projects.fetch` against entered values (or a lightweight ping);
  shows success/failure inline. Enabled when endpoint/email/token are non-empty.
- `Save & continue` → `config.initialize` with the field values. On success → redirect to `/projects`.
  Disabled until required fields valid.

**States**
- Submitting: button shows spinner, fields disabled.
- Error: inline error under the form (`error.message`), e.g. auth 401 → "Authentication failed — check email/token".

---

## 2. Dashboard  (route `/`)

**Purpose**: at-a-glance status of enabled projects and last sync.

**Layout**: grid of project cards + a summary header.

**Summary header**
- Total enabled projects, total issues across projects (from `projects.list` + optional counts),
  last sync time (most recent across projects).

**Project card (one per enabled project)**
- Shows: project key, name, last synced (relative time, or "Never"), issue count (if available),
  running indicator if a sync is in progress.
- **Buttons**:
  - `Sync` → triggers `sync.run {project: key}`; card switches to "Syncing…" with SSE progress bar.
  - `Open` → navigates to `/issues` with this project as active project.

**States**
- Loading: skeleton cards.
- Empty (no enabled projects): empty-state panel with text "No enabled projects yet" and a
  `Go to Projects` button → `/projects`.
- Error: toast + retry button.

---

## 3. Projects  (route `/projects`)

**Purpose**: manage which Jira projects are synced.

**Toolbar**
- **Button** `Fetch from Jira` → `projects.fetch`; merges and refreshes the table; shows count fetched.
- **Search field** — text, client-side filter over key/name. Placeholder "Filter projects…".
- **Filter (select)** `Show:` — options: `All` (default) / `Enabled` / `Disabled`.

**Table columns**
| Column | Content | Notes |
|--------|---------|-------|
| Key | project key | sortable |
| Name | project name | sortable |
| Enabled | toggle switch | per-row control (see below) |
| Last synced | relative timestamp or "Never" | sortable |
| Actions | row action buttons | see below |

**Per-row controls**
- **Enabled toggle** (switch) → on: `projects.enable {key}`; off: `projects.disable {key}`.
  Disabling shows a confirm dialog: "Disable sync for {KEY}? Local data is kept." with
  `Cancel` / `Disable`. Optimistic UI; revert on error.
- **Row action** `Sync now` (icon button) → `sync.run {project: key}` (only enabled rows). Disabled if
  the row is disabled or already syncing.

**States**
- Loading: table skeleton.
- Empty (none fetched yet): empty-state with `Fetch from Jira` CTA.
- Error: toast.

---

## 4. Sync  (route `/sync`)

**Purpose**: run syncs and watch live progress.

**Controls panel**
- **Project (select)** — options: `All enabled` (default) + each enabled project (`key — name`).
- **Mode (radio/segmented)** — options: `Incremental` (default) / `Full (force)`.
  Tooltip on Full: "Ignore checkpoint and re-fetch everything."
- **Button** `Run sync` → `sync.run {project?, force}`; while running, becomes `Running…` (disabled) and a
  `Cancel` button appears (best-effort; if cancel API not in v1, hide it).

**Live progress area** (driven by SSE `GET /api/sync.progress`)
- Per project being synced, a progress block:
  - Current phase label: `Fetch issues` / `Metadata` / `Flatten` / `Verify` / `Done`
    (from `SyncPhase`).
  - Progress bar: `processed / total` (indeterminate if total unknown).
  - Streaming message line (latest `message`).
- On completion: show `SyncOutcome` summary — success/fail badge, items processed, duration, and any
  integrity warning. Failed → red banner with `error`.

**History panel** (optional, from `sync.status`)
- Recent sync outcomes per project (started/finished, success, items). Read-only table.

**States**
- Idle: controls enabled, progress area empty ("No sync running").
- Running: controls disabled except cancel; SSE events update the bars.
- SSE disconnect: show "Reconnecting…"; retry the EventSource.
- Error: outcome banner + toast.

---

## 5. Issues  (route `/issues`)

Requires an active project (top-bar selector). **Purpose**: browse/search synced issues.

### 5a. Filter bar
All options sourced from `metadata.get {project}`.

| Control | Type | Options / behavior |
|---------|------|--------------------|
| Text search | text | matches key/summary (server-side `filters` or a `text` param); debounce 300ms |
| Status | multi-select | options = `metadata.statuses[].name`; empty = all |
| Assignee | select | options = distinct assignees (from metadata or a dedicated list); `Unassigned` option; empty = all |
| Priority | select | options = `metadata.priorities`; empty = all |
| Issue type | select | options = `metadata.issueTypes[].name`; empty = all |
| Labels | multi-select | options = `metadata.labels`; AND/OR toggle optional (default OR) |
| Page size | select | options `25` / `50` (default) / `100` |

- **Button** `Apply` → `issues.search {project, filters, limit, offset:0}` (or auto-apply on change).
- **Button** `Clear` → reset all filters to default and re-search.

### 5b. Results table
| Column | Content |
|--------|---------|
| Key | `PROJ-123` (link → opens detail drawer) |
| Summary | text (truncated, tooltip full) |
| Status | badge (color by status category) |
| Priority | text/icon |
| Type | text/icon |
| Assignee | display name or "Unassigned" |
| Updated | relative timestamp |

- Column sort: by key/updated/status (client or server).
- **Pagination footer**: `‹ Prev` / `Next ›` buttons (disabled at bounds), "Showing X–Y of {total}".
- Row click → **Issue detail drawer** (5c).

**States**: loading (skeleton rows), empty ("No issues match these filters"), error (toast).

### 5c. Issue detail drawer (side panel)
Opened from a row; data from `issues.get {key}` and `issues.history {key}`.

**Header**: issue key + summary, status badge, `Open in Jira ↗` link (external, to `<endpoint>/browse/KEY`).

**Tabs**
1. **Details** — read-only field list:
   - Status, Priority, Type, Resolution, Assignee, Reporter, Parent, Story points, Sprint,
     Labels (chips), Components (chips), Fix versions (chips), Due date, Created, Updated, Resolved,
     Description (rendered text).
2. **History** — table from `issues.history`: columns `When` / `Field` / `From` / `To` / `Author`,
   sorted chronologically. Empty state "No recorded changes".

**Buttons**: `Close` (×), `Copy key`. (No edit in v1 — read-only.)

---

## 6. SQL  (route `/sql`)

Requires an active project. **Purpose**: run arbitrary read SQL over the project DuckDB.

**Layout**: left schema sidebar, top editor, bottom results.

**Schema sidebar** (from `sql.get-schema {project}`)
- Tree: table → columns (name + type). Clicking a table inserts `SELECT * FROM <table> LIMIT 100`
  into the editor (or appends the name at cursor). `Refresh schema` button.

**Editor**
- Multi-line SQL editor (code editor with SQL highlighting).
- **Field** `Row limit` — number, default `500`, min 1, max e.g. 10000.
- **Buttons**:
  - `Run` (Ctrl/Cmd+Enter) → `sql.execute {project, sql, limit}`. Disabled when editor empty or running.
  - `Format` (optional) → pretty-print SQL client-side.
  - `Clear` → empty the editor.

**Read-only guard (UI)**
- If the SQL appears to be a write/DDL (starts with `INSERT/UPDATE/DELETE/DROP/ALTER/CREATE`…), show an
  inline warning "Only read queries are allowed" and keep `Run` enabled only if backend permits; the
  authoritative guard is server-side (`74-implementation-pitfalls.md`).

**Results area**
- Tabular grid: columns from `ResultSet.columns`, rows from `ResultSet.rows`.
- Footer: "{n} rows in {ms} ms". `Export CSV` button → download current result as CSV (client-side).
- Error: red panel with the DuckDB error message verbatim.

**States**: idle (no results yet), running (spinner, `Run` disabled), success (grid), error (message panel).

---

## 7. Settings  (route `/settings`)

**Purpose**: view/update configuration. Data from `config.get`; saves via `config.update`.

**Section: Jira connection**
| Field | Type | Required | Validation |
|-------|------|----------|------------|
| Endpoint URL | text (url) | yes | https URL |
| Email | text (email) | yes | email format |
| API token | password | no on display (shows `••••`); to change, user enters a new value | non-empty if changing |

- **Button** `Test connection` → calls `projects.fetch` (or ping) with current values; inline result.
- API token field shows a redacted placeholder; a `Change token` toggle reveals an empty input.

**Section: Sync settings**
| Field | Type | Options / range | Default |
|-------|------|-----------------|---------|
| Incremental sync | toggle | on/off | on |
| Sync margin (minutes) | number | 0–120 | 5 |

**Section: Storage**
- **Field** Data directory — text (read-only display of resolved path; editable only if app supports it).
  Note: changing data dir may require restart (show hint).

**Buttons (page footer)**
- `Save` → `config.update` with changed fields. Disabled until a field changes and validations pass.
  Success toast "Settings saved".
- `Cancel` → revert unsaved changes.

**States**: loading, saving (spinner on Save), error (toast/inline).

---

## Cross-screen rules

- **Active project gating**: Issues and SQL require an active, synced project. If none, show an
  empty-state with a CTA to Projects/Sync.
- **Errors**: every API call maps `{error:{code,message}}` to a toast; field-level validation errors show
  inline.
- **Loading**: every data view has a skeleton/spinner; never show a blank screen.
- **Empty**: every list/table has a dedicated empty-state with the most relevant next action.
- **Optimistic updates**: only for enable/disable toggles; revert on failure.
- **Accessibility**: all buttons have labels/aria; selects are keyboard navigable; color badges also carry text.

## Option-set sources (single reference)

| Option set | Source |
|------------|--------|
| Project selector / lists | `projects.list` (enabled where required) |
| Status filter | `metadata.get → statuses[].name` |
| Priority filter | `metadata.get → priorities` |
| Issue type filter | `metadata.get → issueTypes[].name` |
| Labels filter | `metadata.get → labels` |
| Sync mode | static: Incremental / Full |
| Page size | static: 25 / 50 / 100 |
| Row limit (SQL) | numeric input, default 500 |

## Traceability

Every screen control maps to an endpoint in `50-http-api-spec.md` / `50-openapi.yaml`. v1 screens cover all
v1 features in `11-feature-list.md`. Out-of-v1 screens (Kanban, Charts, Dashboards, Reports, Git, Process
terminal, MCP/Agents, Budget) are intentionally absent — see later phases.
