# 12 — User Stories (v1)

Format: *As a … I want … so that …* with acceptance hints. Detailed acceptance criteria
live in `72-test-cases.md`.

## Setup & config

- **US-1** As a new user, I want to initialize config with my Jira endpoint, email, and API token,
  so that the tool can connect to Jira.
  *Done when:* `config init` writes settings; `config show` displays them (token redacted).

- **US-2** As a user, I want to point the tool at a custom data directory, so that I can isolate
  or relocate my local store.
  *Done when:* a `--data-dir` flag / config value overrides the default OS location.

## Projects

- **US-3** As a user, I want to fetch the list of Jira projects, so that I can choose which to sync.
  *Done when:* projects are fetched, merged with local config, and listed with enabled status.

- **US-4** As a user, I want to enable sync only for the projects I care about, so that I don't
  waste time/storage on the rest.
  *Done when:* enable/disable toggles a per-project flag; disabled projects are skipped by sync;
  disabling does not delete local data.

## Sync

- **US-5** As a user, I want to sync a project's issues into local storage, so that I can query
  them offline.
  *Done when:* `sync run --project KEY` fetches issues + history + metadata into the project's DuckDB.

- **US-6** As a user, I want incremental sync, so that subsequent syncs are fast and only pull changes.
  *Done when:* a second sync fetches only issues updated since the checkpoint (minus margin),
  and the final state matches a full sync.

- **US-7** As a user, I want to see sync progress, so that I know it's working on large projects.
  *Done when:* CLI prints phase/counts; web/GUI receives SSE progress events.

- **US-8** As a user, I want to force a full re-sync, so that I can recover from a corrupted/partial state.
  *Done when:* `--force` ignores the checkpoint and re-fetches everything idempotently.

## Browsing issues

- **US-9** As a user, I want to search issues by status/assignee/etc. with paging, so that I can find
  what I need quickly.
  *Done when:* `issue search` returns filtered, paged results from the local DB.

- **US-10** As a user, I want to view a single issue's details and its change history, so that I can
  understand its current state and how it evolved.
  *Done when:* `issue get KEY` and `issue history KEY` return correct data.

## SQL analytics

- **US-11** As an analyst, I want to run arbitrary SQL over a project's data, so that I can build
  custom aggregations.
  *Done when:* `query exec "SELECT …"` runs via the DuckDB HTTP server and returns rows.

- **US-12** As an analyst, I want to inspect the schema, so that I know what tables/columns I can query.
  *Done when:* `query schema` lists tables and columns.

## Cross-cutting

- **US-13** As a user, I want the CLI, desktop app, and web UI to behave identically, so that I can
  switch between them.
  *Done when:* all three call the same core services and produce equivalent results.
