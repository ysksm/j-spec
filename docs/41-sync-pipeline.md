# 41 — Sync Pipeline

`SyncService.run(project_key, force)` orchestrates pulling Jira data into the project's DuckDB.
v1 phases run sequentially; progress is emitted after each.

## Phases (v1)

### Phase 1 — Fetch issues
1. Build JQL (full vs incremental — see `40-jira-api-integration.md`).
2. Page through results (batch ~100), `expand=changelog`.
3. For each issue: map to `Issue` domain model; resolve custom fields (story points, sprint, team).
4. **Upsert** into `issues` (idempotent — see `31-db-schema.md`).
5. Replace change history per issue: delete `issue_change_history` for `issue_id`, insert parsed entries.
6. Track `processed` / `total` for progress.

### Phase 2 — Metadata sync
- Fetch statuses, priorities, issue types, components, versions, and the field catalog.
- Replace the corresponding metadata tables (fresh insert per sync).
- Derive `labels` as the DISTINCT set of labels across `issues`.

### Phase 3 — Field flattening
- For each synced issue, parse `raw_data` JSON and write one row per field into `issue_field_values`
  (`field_id`, `field_name`, `value_text`, `value_json`, `value_type`, `synced_at`).
- Replace prior rows for the issue (delete-by-`issue_id`, re-insert).

### Phase 4 — Integrity verify (non-fatal)
- Compare Jira's reported issue count for the project vs the local row count.
- On mismatch: log a warning and include it in the outcome; do **not** fail the sync.

### Completion
- On success: update the project's `last_synced` checkpoint in `settings.json`.
- Always: append a row to `sync_history` (started/finished, success, items_processed, error).

## Incremental sync

- Controlled by `sync.incrementalEnabled` and `sync.marginMinutes` (default 5).
- Incremental JQL uses `updated >= (lastSynced - margin)` to avoid missing boundary updates.
- `--force` (or `force=true`) does a full sync ignoring the checkpoint.
- The margin overlap means some issues are re-fetched; upserts make this safe (idempotent).

## Progress reporting

- The service emits `SyncProgress { project, phase, processed, total, message }` after each step.
- **CLI**: render to stdout (phase + counts), suppress with `--quiet`, verbose with `--verbose`.
- **Web/GUI**: forward events over **SSE** at `GET /api/sync.progress` (see `50-http-api-spec.md`).

## Concurrency & safety

- Do not run two syncs for the **same** project concurrently (single-writer rule, `22-duckdb-http-interface.md`).
- Syncing different projects concurrently is allowed (separate DB files) but keep it simple for v1
  (sync enabled projects sequentially unless told otherwise).

## Failure handling

- A phase error aborts the sync, records failure in `sync_history`, and leaves the checkpoint unchanged
  so the next run retries the same window.
- Network/Jira errors retry per the Jira client policy before aborting.

## Out of v1 (later)

- Snapshot generation (`issue_snapshots`) and daily facts (v2).
- Board/sprint sync (v2).
