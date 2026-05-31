# 23 — Storage Layout

## Data root resolution (priority order)

1. `--data-dir <path>` CLI flag (or equivalent config value).
2. `GO_JIRA_RS_HOME` environment variable.
3. OS config directory + `/go-jira-rs`:
   - Linux: `~/.config/go-jira-rs`
   - macOS: `~/Library/Application Support/go-jira-rs`
   - Windows: `%APPDATA%\go-jira-rs`

The first match wins. All persisted state lives under the resolved **data root**.

## On-disk layout

```
<data_root>/
├── settings.json                 # configuration (see 31 / domain ConfigSettings)
├── duckdb-server.json            # running server discovery: { port, token, pid }
└── db/
    ├── <PROJECT_KEY>/
    │   └── data.duckdb           # one DuckDB database per project
    └── <PROJECT_KEY_2>/
        └── data.duckdb
```

Notes:
- This layout is purpose-built for this project.
- `duckdb-server.json` lets any frontend discover an already-running shared DuckDB server.
- The cross-project **workspace DB** (`db/_workspace/workspace.duckdb`) is reserved for v3 and
  is not created in v1.

## settings.json (v1 shape)

```jsonc
{
  "jira": {
    "endpoint": "https://your.atlassian.net",
    "email": "you@example.com",
    "apiToken": "***"            // stored locally; redacted in `config show`
  },
  "dataDir": null,                // optional explicit override
  "sync": {
    "incrementalEnabled": true,
    "marginMinutes": 5
  },
  "projects": [
    {
      "key": "ABC",
      "name": "Project ABC",
      "id": "10001",
      "enabled": true,
      "lastSynced": "2026-05-31T12:00:00Z"   // checkpoint, null if never synced
    }
  ]
}
```

The exact serde struct is defined in `30-domain-models.md`.

## Data migration / export (future)

- v1 stores everything in DuckDB. Export to **CSV** and **DuckDB** files should be possible later
  (`32-migration-and-export.md`). Keep table shapes export-friendly (avoid opaque blobs where a typed
  column works).

## Secret handling

- The API token is stored in `settings.json` in plain text within the data root; this assumes the data
  root is a trusted, user-private location. `config show` and any API response MUST redact it.
- A future enhancement may move secrets to the OS keychain; out of scope for v1 but do not hardcode
  assumptions that prevent it.
