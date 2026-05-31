# 40 — Jira API Integration

Source of truth for talking to **Jira Cloud REST API v3** — what v1 needs.

## Authentication

- **Basic auth**: `Authorization: Basic base64(email + ":" + apiToken)`.
- Credentials come from `settings.json` (`jira.email`, `jira.apiToken`, `jira.endpoint`).
- All requests over HTTPS to `<endpoint>`.

## HTTP client (`core/infrastructure/jira`)

- Built on `reqwest`. Set: base URL, default auth header, JSON accept, a request timeout.
- **Retry**: retry on 429 and 5xx with exponential backoff; honor `Retry-After` on 429.
- **Errors**: map non-2xx to `core::Error::Jira(status, body)`.
- **Testability**: the base URL is injectable so tests point at the **mock Jira server** (`71-test-strategy.md`).

## Endpoints used (v1)

| Purpose | Method & path (v3) | Notes |
|---------|--------------------|-------|
| Search issues | `POST /rest/api/3/search/jql` (or `GET /rest/api/3/search`) | JQL + fields + expand=changelog; paginate |
| Get issue | `GET /rest/api/3/issue/{key}?expand=changelog` | single issue + history |
| List projects | `GET /rest/api/3/project/search` | paginated |
| Project statuses | `GET /rest/api/3/project/{key}/statuses` | per-type statuses |
| Priorities | `GET /rest/api/3/priority` | global |
| Issue types | `GET /rest/api/3/issuetype` (or project create-meta) | mark subtask types |
| Components | `GET /rest/api/3/project/{key}/components` | |
| Versions | `GET /rest/api/3/project/{key}/versions` | `released` flag |
| Fields catalog | `GET /rest/api/3/field` | maps `customfield_*` → name/type |

> Confirm exact v3 search endpoint/params during task 4 (Jira has migrated `/search` semantics).
> Update this table with what the mock + real API actually accept.

## Pagination

- Issue search: token/`startAt`-based paging, **batch size ~100**. Loop until all pages consumed.
- Use a stable order (`ORDER BY updated ASC, key ASC`) so incremental sync boundaries are reliable.

## JQL for sync

- Full: `project = "<KEY>" ORDER BY updated ASC, key ASC`
- Incremental: `project = "<KEY>" AND updated >= "<lastSynced - margin>" ORDER BY updated ASC, key ASC`
- Format the timestamp in Jira's accepted form (`"yyyy/MM/dd HH:mm"` or ISO — verify in task 4).

## Field resolution (custom fields)

- Fetch `/field` once per sync; build a map `field_id -> {name, type}`.
- Resolve well-known concepts from custom fields: **story points**, **sprint**, **team**.
  The mapping (which `customfield_NNNNN` is story points) is instance-specific; resolve by field name/type
  and allow config override later. Store resolved values on `issues` and raw values in `issue_field_values`.

## Changelog parsing

- `expand=changelog` returns `histories[]`, each with `author`, `created`, and `items[]`
  (`field`, `fromString`, `toString`).
- Flatten into `ChangeHistoryEntry` rows. Note Jira only returns recent changelog inline for search;
  for full history use the issue endpoint or the dedicated changelog endpoint (verify in task 4).

## Rate limits

- Respect 429 + `Retry-After`. Keep concurrency modest (sequential paging is fine for v1).

## What v1 does NOT call

Agile/board/sprint endpoints (v2), write endpoints (issue create/update/transition — out of v1 scope).
