# 40 — Jira API 連携

**Jira Cloud REST API v3** とやり取りするための信頼できる情報源（source of truth）。v1 が必要とする内容を取りまとめたものです。

## 認証

- **Basic 認証**: `Authorization: Basic base64(email + ":" + apiToken)`。
- 認証情報は `settings.json`（`jira.email`、`jira.apiToken`、`jira.endpoint`）から取得します。
- すべてのリクエストは HTTPS で `<endpoint>` に対して行います。

## HTTP クライアント（`core/infrastructure/jira`）

- `reqwest` をベースに構築します。設定項目: ベース URL、デフォルトの認証ヘッダ、JSON accept、リクエストタイムアウト。
- **リトライ**: 429 および 5xx に対して指数バックオフでリトライし、429 では `Retry-After` を尊重します。
- **エラー**: 2xx 以外のレスポンスを `core::Error::Jira(status, body)` にマッピングします。
- **テスト容易性**: ベース URL は注入可能であり、テストでは **モック Jira サーバ**（`71-test-strategy.md`）を指すようにできます。

## 使用するエンドポイント（v1）

| 目的 | メソッドとパス（v3） | 備考 |
|---------|--------------------|-------|
| 課題の検索 | `POST /rest/api/3/search/jql`（または `GET /rest/api/3/search`） | JQL + fields + expand=changelog。ページング |
| 課題の取得 | `GET /rest/api/3/issue/{key}?expand=changelog` | 単一課題 + 履歴 |
| プロジェクト一覧 | `GET /rest/api/3/project/search` | ページング対応 |
| プロジェクトのステータス | `GET /rest/api/3/project/{key}/statuses` | タイプ別ステータス |
| 優先度 | `GET /rest/api/3/priority` | グローバル |
| 課題タイプ | `GET /rest/api/3/issuetype`（またはプロジェクトの create-meta） | サブタスクタイプを判別 |
| コンポーネント | `GET /rest/api/3/project/{key}/components` | |
| バージョン | `GET /rest/api/3/project/{key}/versions` | `released` フラグ |
| フィールドカタログ | `GET /rest/api/3/field` | `customfield_*` → name/type をマッピング |

> 正確な v3 検索エンドポイント／パラメータはタスク 4 で確認すること（Jira は `/search` のセマンティクスを移行している）。
> モックと実 API が実際に受け付ける内容で、この表を更新すること。

## ページング

- 課題検索: トークン／`startAt` ベースのページング、**バッチサイズは約 100**。全ページを消費するまでループします。
- 安定した順序（`ORDER BY updated ASC, key ASC`）を使用し、増分同期の境界を確実にします。

## 同期用 JQL

- フル: `project = "<KEY>" ORDER BY updated ASC, key ASC`
- 増分: `project = "<KEY>" AND updated >= "<lastSynced - margin>" ORDER BY updated ASC, key ASC`
- タイムスタンプは Jira が受け付ける形式（`"yyyy/MM/dd HH:mm"` または ISO — タスク 4 で検証）でフォーマットします。

## フィールド解決（カスタムフィールド）

- 同期ごとに `/field` を 1 回取得し、マップ `field_id -> {name, type}` を構築します。
- カスタムフィールドからよく使われる概念を解決します: **story points**、**sprint**、**team**。
  どの `customfield_NNNNN` が story points かというマッピングはインスタンス固有であり、フィールド名／タイプで解決し、
  後で設定による上書きを許容します。解決済みの値は `issues` に、生の値は `issue_field_values` に保存します。

## 変更履歴（changelog）のパース

- `expand=changelog` は `histories[]` を返し、各要素は `author`、`created`、および `items[]`
  （`field`、`fromString`、`toString`）を持ちます。
- これらを `ChangeHistoryEntry` 行にフラット化します。なお Jira は検索時にはインラインで直近の changelog のみを返します。
  完全な履歴には課題エンドポイントまたは専用の changelog エンドポイントを使用します（タスク 4 で検証）。

## レート制限

- 429 + `Retry-After` を尊重します。並行度は控えめに保ちます（v1 では逐次ページングで問題ありません）。

## v1 が呼び出さないもの

Agile/board/sprint エンドポイント（v2）、書き込みエンドポイント（課題の作成／更新／遷移 — v1 のスコープ外）。
