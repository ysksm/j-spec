# 84 — Git Integration (v4)

> **Phase: v4.** Bridges Jira projects to local Git repositories and GitHub/GitLab. Independent of the
> visualization phases; depends only on v1 config/projects.

## Purpose

Let users link local Git **workspaces** to Jira projects, perform common Git operations from go-jira-rs,
and create/list pull/merge requests on GitHub/GitLab — so issue work and code work live in one tool.

## Concepts

- **Workspace**: a local directory (a Git repo) registered under a Jira project.
- **Endpoint**: a Git provider credential (GitHub or GitLab) used for clone/push and PR/MR APIs.
- Git operations are performed by **delegating to the `git` CLI binary** (no reimplementation of Git
  plumbing); provider PR/MR operations use the GitHub/GitLab REST APIs.

## Data model — config (not DuckDB)

Workspaces and endpoints are configuration, stored in `settings.json` (per project), not in DuckDB:

```jsonc
{
  "projects": [
    {
      "key": "ABC",
      "gitWorkspaces": [ { "id": "...", "path": "/abs/repo", "name": "..." } ],
      "gitEndpoints":  [ { "id": "...", "provider": "github|gitlab", "baseUrl": "...", "token": "***" } ]
    }
  ]
}
```

- Tokens are secrets: redact in `config show` / API responses (same rule as `jira.apiToken`).

## Operations

Local Git (delegated to `git`):
- status, branches (list), createBranch, checkout, commit, log, diff, fetch, pull, push, remotes, clone.

Provider (GitHub/GitLab REST):
- `pr.create` (GitHub PR / GitLab MR), `pr.list` (open/closed).

## Safety — the agent guard

- Destructive operations (checkout, pull, push, branch changes) must be **blocked while an agent or
  process holds the workspace** (see `85`/`86`), unless `force=true` is passed. Return a `409`-style
  conflict otherwise. This prevents corrupting a workspace mid-task.
- Never run Git operations outside a registered workspace path (path containment check).

## API additions

Config: `git.workspaces.list|add|remove|update`, `git.endpoints.list|add|remove`.
Local Git: `git.status`, `git.branches`, `git.createBranch`, `git.checkout`, `git.commit`, `git.log`,
`git.diff`, `git.fetch`, `git.pull`, `git.push`, `git.remotes`, `git.clone`.
Provider: `git.pr.create`, `git.pr.list`.

All RPC-style; added to `50-openapi.yaml`. Long operations (clone/fetch/pull/push) may stream progress.

## CLI additions

- `git workspace list|add|remove`, `git endpoint list|add|remove`.
- `git status|branch list|branch create|checkout|commit|push|fetch|pull|clone`.
- `git pr create|list`.
- `git run -- <cmd...>` may be deferred to the process runner (`85`).

## UI additions

A **Git** screen (extend `62-screen-spec.md` when built):
- Workspace picker; status (branch, dirty files, upstream); branch list/create/checkout; commit;
  push/pull/fetch; PR/MR create + list; provider/endpoint management in Settings.

## Tests

- Local Git ops against a temp repo (init, branch, commit, status) — assert results.
- Path containment / agent-guard 409 behavior.
- Provider PR/MR create/list against a mocked GitHub/GitLab API.

## Out of scope

- Merge-conflict resolution UI.
- Hosting/embedding a Git server.
