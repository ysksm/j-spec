# 51 — CLI Spec

Binary: `go-jira-rs` (Rust, `clap`-based). The CLI calls **core services directly** (it does not go
through the HTTP API). It does use the shared DuckDB HTTP server for storage.

## Global flags

| Flag | Effect |
|------|--------|
| `--data-dir <path>` | Override data root (see `23-storage-layout.md`) |
| `-v, --verbose` | Debug-level logging |
| `-q, --quiet` | Errors only |

Exit codes: `0` success, `1` generic error, `2` usage error, `3` Jira error, `4` DuckDB error.

## Commands (v1)

### config
- `config init --endpoint <URL> --email <EMAIL> --api-token <TOKEN> [--data-dir <PATH>]`
  Create/overwrite settings.
- `config show` — Print settings as JSON (token redacted).
- `config set <key> <value>` — Update a single setting (e.g. `sync.marginMinutes 10`).

### project
- `project list` — Table: key, name, enabled, last synced.
- `project fetch` — Fetch from Jira, merge, preserve enabled flags.
- `project enable <KEY>`
- `project disable <KEY>`

### sync
- `sync run [--project <KEY>] [--force] [--quiet|--verbose]`
  No `--project` ⇒ all enabled projects. Prints phase progress.
- `sync status [--project <KEY>]` — Last sync time, checkpoint, last outcome.

### issue
- `issue search --project <KEY> [--status <S>] [--assignee <A>] [--type <T>] [--label <L>]... [--limit N] [--offset N]`
  Table output by default; `--json` for JSON.
- `issue get <KEY> [--json]` — Full issue detail.
- `issue history <KEY> [--json]` — Change history table.

### query
- `query exec "<SQL>" --project <KEY> [--limit N] [--format table|json|csv]`
  Runs SQL via the DuckDB HTTP server; default limit 500.
- `query schema --project <KEY>` — List tables and columns.

### version
- `version` — Print version (embedded at build time).

## Output conventions

- Default human output uses aligned tables; `--json` (where offered) emits machine-readable JSON.
- `query exec --format csv` streams CSV for piping.
- Errors go to stderr; data to stdout.

## DuckDB server interaction

- On first command needing the DB, the CLI locates a running shared server via `duckdb-server.json`
  or starts one (see `22-duckdb-http-interface.md`). `--ephemeral` (optional) stops a CLI-spawned
  server on exit.

## Not in v1

`git`, `process/run`, agent, mcp subcommands; `query exec` write statements (read-oriented only).
