# 81 — Snapshots & Daily Facts (v2)

> **Phase: v2.** Builds on v1 issues + change history. Adds time-travel snapshots and per-day aggregates.

## Purpose

- **Snapshots**: reconstruct the full state of every issue at every point it changed, so users can query
  "what did this issue / the whole project look like on date X?"
- **Daily facts**: pre-aggregated per-day rows that make burndown, velocity, and trend charts cheap
  (used heavily by v3 visualization).

Both are derived locally from data already synced in v1 (`issues` + `issue_change_history`) — no extra
Jira calls are required for snapshots; daily facts are computed from snapshots.

## Data model — schema additions

### issue_snapshots
One row per (issue, version). A version is a contiguous time interval during which the issue's fields
were constant. `valid_from`/`valid_to` bound the interval (`valid_to` NULL = current).

```sql
CREATE TABLE IF NOT EXISTS issue_snapshots (
  issue_id     VARCHAR NOT NULL,
  issue_key    VARCHAR,
  version      INTEGER NOT NULL,       -- 1..N in chronological order
  valid_from   TIMESTAMPTZ NOT NULL,
  valid_to     TIMESTAMPTZ,           -- NULL for the current version
  -- the same issue-shaped columns as `issues` (status, priority, assignee, story_points, sprint, ...)
  status          VARCHAR,
  status_category VARCHAR,
  priority        VARCHAR,
  assignee        VARCHAR,
  issue_type      VARCHAR,
  resolution      VARCHAR,
  story_points    DOUBLE,
  sprint          VARCHAR,
  labels          VARCHAR,            -- JSON
  -- ...remaining issue columns as needed for analysis...
);
CREATE INDEX IF NOT EXISTS idx_snap_issue  ON issue_snapshots(issue_id);
CREATE INDEX IF NOT EXISTS idx_snap_window ON issue_snapshots(valid_from, valid_to);
```
No DB-level PK; the service enforces uniqueness of `(issue_id, version)`.

### issue_daily_facts
One row per (issue, day) — or per (sprint, day) for burndown — capturing the issue's state at end of day.

```sql
CREATE TABLE IF NOT EXISTS issue_daily_facts (
  date         DATE NOT NULL,
  issue_id     VARCHAR NOT NULL,
  issue_key    VARCHAR,
  sprint_id    VARCHAR,
  status       VARCHAR,
  status_category VARCHAR,
  story_points DOUBLE,
  assignee     VARCHAR,
  is_done      BOOLEAN
);
CREATE INDEX IF NOT EXISTS idx_facts_date   ON issue_daily_facts(date);
CREATE INDEX IF NOT EXISTS idx_facts_sprint ON issue_daily_facts(sprint_id, date);
```

Add a generation checkpoint per project (e.g. `snapshotCheckpoint` in `settings.json`) so snapshot/fact
generation is incremental.

## Generation algorithm

### Snapshots
For each issue:
1. Start from the **current** field set (from `issues`).
2. Read its `issue_change_history` entries sorted by `changed_at` descending.
3. **Reverse-apply** each change (set the field back to `from_value`) to walk backwards in time,
   emitting a snapshot version at each change boundary.
4. The earliest version's `valid_from` is the issue's `created_at`; the latest version's `valid_to` is NULL.
5. Forward-number versions `1..N` and persist with `valid_from`/`valid_to` intervals.

Notes:
- Only fields tracked in change history can be reconstructed; untracked fields carry their current value
  (document this limitation).
- Regeneration must be idempotent: replace all snapshots for an issue on re-generation.

### Daily facts
1. For each issue and each day in `[created_date, today]` (or sprint window), pick the snapshot version
   whose interval contains end-of-day.
2. Emit a `issue_daily_facts` row with that day's status/points/assignee and `is_done` (status_category = done).
3. For burndown, group by `sprint_id` + `date` and sum remaining story points (points where not done).

Bound the date range to keep generation cheap; make it incremental from the checkpoint.

## Sync pipeline integration

Add two phases after v1's pipeline (`41-sync-pipeline.md`), gated to v2:
- **Phase 5 — Snapshot generation** (after metadata/flatten): regenerate snapshots for issues changed
  since the snapshot checkpoint.
- **Phase 6 — Daily facts** (after snapshots): recompute facts for the affected date range.

Emit `SyncProgress` events for both (extend `SyncPhase` with `Snapshots`, `DailyFacts`).

## API additions

- `POST /api/issues.snapshots` — Body `{ key, at?: datetime }` → the issue state at `at` (or all versions).
- `POST /api/analytics.burndown` — Body `{ project, sprintId }` → daily remaining points series.
- `POST /api/analytics.velocity` — Body `{ project, lastNSprints? }` → completed points per sprint.

(Or expose purely via SQL over `issue_snapshots`/`issue_daily_facts` — these tables are queryable in the
v1 SQL screen with no new endpoints. Provide the convenience endpoints for the v3 charts.)

## CLI additions

- `issue snapshots <KEY> [--at <ISO>] [--json]` — show versions or state at a time.
- `analytics burndown --project <KEY> --sprint <ID>` / `analytics velocity --project <KEY>`.

## UI additions (v3 consumes these)

- An issue-detail "Timeline" view (versions over time).
- Burndown/velocity charts in the visualization layer (`83`).

## Tests

- Snapshot reconstruction correctness: build snapshots from a known change-history fixture and assert the
  state at chosen timestamps.
- Idempotency: regenerate snapshots/facts twice → identical rows.
- Daily-facts burndown: a fixture sprint produces the expected remaining-points curve.

## Out of scope / limitations

- Fields not present in Jira changelog cannot be reconstructed historically (carry current value).
- Comments/worklog history are not snapshotted in v2.
