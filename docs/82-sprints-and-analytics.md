# 82 — Sprints & Analytics (v2)

> **Phase: v2.** Adds Agile board/sprint sync and basic sprint analytics. Pairs with `81` (daily facts
> power burndown/velocity).

## Purpose

Pull Agile **boards** and **sprints** for synced projects so users can analyze work by sprint:
sprint membership of issues, sprint state/dates, and basic analytics (commitment, completion, velocity).

## Jira integration (Agile API)

In addition to the v1 REST endpoints (`40-jira-api-integration.md`), v2 uses the Jira Agile API:

| Purpose | Endpoint (Agile) | Notes |
|---------|------------------|-------|
| Boards for a project | `GET /rest/agile/1.0/board?projectKeyOrId={KEY}` | paginate |
| Sprints for a board | `GET /rest/agile/1.0/board/{boardId}/sprint` | states: future/active/closed |
| (optional) Sprint issues | `GET /rest/agile/1.0/sprint/{sprintId}/issue` | if not derivable from custom field |

- Sprint membership of an issue is usually carried on a custom field (resolved by the field resolver in
  v1, `40`). Prefer that; fall back to the sprint-issues endpoint when needed.
- Respect the same auth, paging, and retry rules as v1.

## Data model — schema additions

### sprints
```sql
CREATE TABLE IF NOT EXISTS sprints (
  sprint_id   VARCHAR PRIMARY KEY,
  board_id    VARCHAR,
  name        VARCHAR,
  state       VARCHAR,            -- future | active | closed
  start_date  TIMESTAMPTZ,
  end_date    TIMESTAMPTZ,
  complete_date TIMESTAMPTZ,
  goal        VARCHAR,
  raw_data    VARCHAR             -- full Agile JSON
);
```

Issues already carry `sprint` (name) and, where resolvable, `sprint_id` on the `issues` table (v1 field
resolution). v2 ensures `issues.sprint_id` is populated from the resolved custom field.

## Sync pipeline integration

Add a phase to the pipeline (`41-sync-pipeline.md`), gated to v2:
- **Phase — Sprint sync**: for each enabled project, fetch boards → sprints, upsert into `sprints`
  (idempotent on `sprint_id`, store `raw_data`). Runs before snapshot/daily-fact generation so burndown
  can group by sprint.

Extend `SyncPhase` with `Sprints`; emit progress.

## Analytics

Most analytics are SQL over `sprints` + `issues`/`issue_daily_facts`. Provide convenience endpoints used
by the v3 charts:

- `POST /api/analytics.sprints.list` — Body `{ project }` → sprints with counts (issues, points).
- `POST /api/analytics.sprint.summary` — Body `{ sprintId }` → committed vs completed points, scope change.
- `POST /api/analytics.velocity` — Body `{ project, lastNSprints? }` → completed points per closed sprint.
- Burndown comes from `81`'s `analytics.burndown` over `issue_daily_facts`.

## CLI additions

- `sprint list --project <KEY>` — sprints with state/dates and issue/point counts.
- `sprint summary <SPRINT_ID>` — commitment/completion summary.

## UI additions (rendered by v3)

- Sprint selector on the Issues screen (filter by sprint).
- Sprint summary cards + velocity/burndown charts in the visualization layer (`83`).

## Tests

- Sprint sync upsert idempotency (re-sync → no duplicate sprints).
- Sprint membership resolution from the custom field matches the Agile sprint-issues endpoint on the mock.
- Velocity/summary computed from a fixture sprint matches expected values.
- Extend the mock Jira server with Agile board/sprint endpoints + fixtures.

## Out of scope

- Editing sprints / moving issues between sprints (read/sync only).
- Non-Scrum board nuances beyond board→sprint listing (kanban-only boards have no sprints).
