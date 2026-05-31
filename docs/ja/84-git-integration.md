# 84 — Git Integration (v4)

> **Phase: v4.** Jira プロジェクトをローカルの Git リポジトリおよび GitHub/GitLab に橋渡しします。
> 可視化フェーズとは独立しており、v1 の config/projects のみに依存します。

## Purpose

ユーザーがローカルの Git **workspaces** を Jira プロジェクトにリンクし、go-jira-rs から一般的な Git 操作を実行し、
GitHub/GitLab 上でプル／マージリクエストを作成・一覧できるようにします。これにより、課題作業とコード作業が 1 つのツールで完結します。

## Concepts

- **Workspace**: Jira プロジェクトの下に登録されるローカルディレクトリ（Git リポジトリ）。
- **Endpoint**: クローン／プッシュおよび PR/MR API に使用される Git プロバイダーの認証情報（GitHub または GitLab）。
- Git 操作は **`git` CLI バイナリへの委譲** によって実行されます（Git の内部処理を再実装しません）。
  プロバイダーの PR/MR 操作は GitHub/GitLab REST API を使用します。

## Data model — config (not DuckDB)

workspaces と endpoints は設定であり、DuckDB ではなく（プロジェクトごとに）`settings.json` に格納されます:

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

- トークンは秘密情報です。`config show` ／ API レスポンスではマスクします（`jira.apiToken` と同じルール）。

## Operations

ローカル Git（`git` へ委譲）:
- status、branches（一覧）、createBranch、checkout、commit、log、diff、fetch、pull、push、remotes、clone。

プロバイダー（GitHub/GitLab REST）:
- `pr.create`（GitHub PR ／ GitLab MR）、`pr.list`（open/closed）。

## Safety — the agent guard

- 破壊的な操作（checkout、pull、push、ブランチの変更）は、エージェントまたはプロセスが workspace を保持している間は
  **ブロックされなければなりません**（`85`／`86` 参照）。ただし `force=true` が渡された場合を除きます。それ以外の場合は `409` 相当の
  コンフリクトを返します。これにより、タスクの途中で workspace が破損するのを防ぎます。
- 登録された workspace のパスの外で Git 操作を実行してはなりません（path containment チェック）。

## API additions

Config: `git.workspaces.list|add|remove|update`、`git.endpoints.list|add|remove`。
Local Git: `git.status`、`git.branches`、`git.createBranch`、`git.checkout`、`git.commit`、`git.log`、
`git.diff`、`git.fetch`、`git.pull`、`git.push`、`git.remotes`、`git.clone`。
Provider: `git.pr.create`、`git.pr.list`。

いずれも RPC スタイルで、`50-openapi.yaml` に追加されます。長時間の操作（clone/fetch/pull/push）は進捗をストリーミングする場合があります。

## CLI additions

- `git workspace list|add|remove`、`git endpoint list|add|remove`。
- `git status|branch list|branch create|checkout|commit|push|fetch|pull|clone`。
- `git pr create|list`。
- `git run -- <cmd...>` はプロセスランナー（`85`）に委ねられる場合があります。

## UI additions

**Git** 画面（構築時には `62-screen-spec.md` を拡張します）:
- workspace ピッカー、status（ブランチ、変更済みファイル、upstream）、ブランチの一覧／作成／checkout、commit、
  push/pull/fetch、PR/MR の作成＋一覧、Settings でのプロバイダー／endpoint 管理。

## Tests

- 一時リポジトリに対するローカル Git 操作（init、branch、commit、status）— 結果をアサートします。
- path containment ／ agent-guard の 409 挙動。
- モック化された GitHub/GitLab API に対するプロバイダーの PR/MR 作成／一覧。

## Out of scope

- マージコンフリクト解決の UI。
- Git サーバーのホスティング／埋め込み。
