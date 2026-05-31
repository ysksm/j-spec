# 86 — AI Agent Integration (v5)

> **Phase: v5.** Launch external coding agents (e.g. Claude, Codex, Copilot CLIs) with project/workspace
> context, and stream their sessions. Pairs with MCP (`52`): the launched agent connects back via MCP to
> query data. Builds on the process runner (`85`) and Git workspaces (`84`).

## Purpose

Let a user start an AI coding agent from go-jira-rs, scoped to a Git workspace and seeded with context
about the project and the data store, then watch the session live. The agent uses the MCP server (`52`)
to query issues/SQL/saved objects while it works.

## Concepts

- **Agent**: an external CLI tool (claude / codex / copilot / …) discovered on `PATH`.
- **Session**: one agent run in a workspace, with a lifecycle and a streamed event log. A session is a
  specialization of a process (`85`) plus generated context files.
- On start, the server generates per-session context:
  - an **MCP config** (e.g. `.mcp.json`) pointing the agent at the local MCP endpoint (`52`) with a token,
  - a **context document** (e.g. `CONTEXT.md`) summarizing the project, active issue, and how to query data.

## Lifecycle

1. `agent.list` — which agents are available (PATH probe) and ready.
2. `agent.start` — Body `{ workspaceId, agent, task?, issueKey? }`:
   - generate `.mcp.json` + `CONTEXT.md` in the workspace,
   - spawn the agent via the process runner (`85`) in that workspace,
   - return a `sessionId`.
3. Stream session events via SSE `GET /api/agent.events?sessionId=...` (start, output, tool calls,
   completion). Output streaming reuses the process runner's pump.
4. `agent.sessions` / `agent.recentSessions` — active and historical sessions.
5. The agent signals completion through MCP `task_complete` (`52`) and/or process exit.

## Safety

- Agents run **only inside a registered workspace** and under the process-runner guards (`85`): while an
  agent holds a workspace, destructive Git ops are blocked (`84`) unless forced.
- The MCP token handed to the agent is per-session and localhost-scoped (`52`); never expose secrets in
  the context document.
- Generated files (`.mcp.json`, `CONTEXT.md`) are written only within the workspace and are clearly named
  so they can be git-ignored.

## API additions

- `agent.list` → available agents.
- `agent.start` → `{ sessionId }` (see above).
- `agent.sessions` / `agent.recentSessions` → session listings.
- `agent.events` — **SSE** session event stream.

Added to `50-openapi.yaml` (SSE route documented separately). These reuse process-runner internals (`85`).

## CLI additions (optional)

- `agent list`, `agent start --workspace <ID> --agent <name> [--issue <KEY>] [--task "..."]`.
  Primary UX is the web/GUI.

## UI additions

An **Agents** screen (extend `62-screen-spec.md` when built):
- Pick a workspace + agent, optionally bind an issue, enter a task, start; live session view (streamed
  output, tool calls); list of active/recent sessions.

## Relationship to MCP (`52`)

- `86` *launches* agents and streams their sessions; `52` is the *data interface* the agents call.
- A typical flow: `agent.start` → agent boots with `.mcp.json` → agent calls MCP tools (`data_query`,
  `schema_get`, saved-object tools) → `task_complete` → session ends.

## Tests

- `agent.list` PATH probe (mock a fake agent binary).
- `agent.start` generates `.mcp.json` + `CONTEXT.md` with correct endpoint/token and spawns in-workspace.
- Session event streaming over SSE; completion via `task_complete`.
- Guard: destructive Git op blocked while a session is active.

## Out of scope

- Implementing an LLM/agent ourselves (we orchestrate external agent CLIs).
- Multi-agent coordination beyond independent sessions.
