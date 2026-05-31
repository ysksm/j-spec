# 85 — Process Runner (v4)

> **Phase: v4.** Run external commands (npm/shell scripts, build tasks) with streamed output. Foundation
> for launching AI agents in v5 (`86`).

## Purpose

Start and manage external processes from go-jira-rs — typically inside a registered Git workspace
(`84`) — with live, streamed stdout/stderr, signal control, and lifecycle tracking.

## Model

- A **process** is a spawned child command with: id, command + args, working directory (a workspace path),
  env, status (running/exited/failed), exit code, and an output buffer.
- Output is captured via a **PTY** where a terminal is needed (interactive tools, color), and pumped to
  subscribers; a bounded **ring buffer** holds recent output so late subscribers get context.
- Processes are tracked in memory (not DuckDB); a registry maps id → handle.

## Streaming transport

- **WebSocket** at `GET /api/process.attach?id=...` streams stdout/stderr in real time and accepts stdin.
- Alternatively SSE for output-only consumers. The web/GUI terminal uses the WebSocket.

## Script discovery

- `scripts.list` discovers runnable scripts in a workspace: `package.json` scripts (npm/pnpm/yarn),
  shell scripts (`*.sh`), and Windows batch (`*.bat`) — so the UI can offer them as one-click runs.

## Safety

- Processes run **only within a registered workspace path** (containment check, like `84`).
- The **agent/process guard**: while a process holds a workspace, destructive Git ops are blocked (`84`).
- Resource hygiene: enforce output ring-buffer caps; clean up handles on exit; kill orphaned children on
  shutdown (graceful shutdown, `20-architecture.md`).
- Command execution is a powerful capability — keep it localhost-only and behind the same trust model.

## API additions

- `process.start` — Body `{ workspaceId, command, args?, env? }` → `{ id }`.
- `process.list` — running/recent processes.
- `process.get` — Body `{ id }` → status + recent output.
- `process.signal` — Body `{ id, signal }` (e.g. TERM/KILL).
- `process.delete` — remove a finished process from the registry.
- `process.attach` — **WebSocket** stdio stream.
- `scripts.list` — Body `{ workspaceId }` → discovered scripts.

Added to `50-openapi.yaml` (WebSocket route documented separately).

## CLI additions

- `run --workspace <ID> -- <cmd...>` — run a command, stream output to the terminal.
- `scripts list --workspace <ID>`.

## UI additions

A **Terminal / Process** panel (extend `62-screen-spec.md` when built):
- Pick a workspace, choose a discovered script or type a command, run, watch streamed output, send
  signals; list running/recent processes.

## Tests

- Spawn a short command; assert captured output and exit code.
- Ring-buffer cap behavior; late-attach receives buffered context.
- Signal delivery (TERM stops a long-running process).
- Path containment refusal outside a workspace.

## Out of scope

- A full multiplexed terminal emulator UI beyond basic xterm rendering.
- Remote process execution.
