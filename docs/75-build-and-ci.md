# 75 — Build & CI

## Prerequisites

- Rust (stable) + Cargo.
- Node + pnpm.
- DuckDB with the `httpserver` community extension (installed/available at runtime; pin a version).
- Tauri prerequisites for GUI builds (platform WebView deps).

## Common commands

```bash
# Rust
cargo build                  # build all crates
cargo test                   # run Rust tests (unit + integration)
cargo clippy --all-targets   # lint
cargo fmt --check            # format check

# CLI
cargo run -p cli -- <args>   # run the CLI

# Web server
cargo run -p web-server      # start the HTTP API + SPA

# Frontend
pnpm install
pnpm --filter frontend dev   # vite dev server
pnpm --filter frontend build # production build
pnpm --filter frontend test  # vitest
pnpm --filter frontend typecheck

# GUI (Tauri)
pnpm tauri dev               # run desktop app
pnpm tauri build             # bundle desktop app

# E2E
pnpm test:e2e                # Playwright (boots mock Jira + server)
```

(Exact task names are finalized in T1; keep this doc in sync.)

## DuckDB extension in CI/dev

- Provide a setup step that installs/loads the `httpserver` extension before tests that need the DB.
- Tests start an ephemeral DuckDB HTTP server against a temp data dir (`71-test-strategy.md`).

## CI pipeline (GitHub Actions)

Jobs (run on PR + push to main):

1. **rust** — `cargo fmt --check`, `cargo clippy`, `cargo build`, `cargo test` (with DuckDB extension available).
2. **web** — `pnpm install`, `pnpm typecheck`, `pnpm test` (Vitest), `pnpm --filter frontend build`.
3. **e2e** — start mock Jira + web-server, run Playwright on the core flow.
4. **gui-build** (optional / on tags) — `pnpm tauri build` on at least one OS.

CI must be green before merge. The end-to-end flow test (TC-E2E-1) gates releases.

## Release

- Version embedded at build time (CLI `version` command, GUI about box).
- Build CLI binaries per OS, the web-server binary, and Tauri bundles.
- Document the DuckDB extension distribution choice (bundle vs first-run install) per artifact.

## Mock Jira

- `mock-jira/` builds as its own binary; CI and local E2E start it with the fixture dataset
  (`71-test-strategy.md`).
