# 62 — 詳細画面仕様 (v1)

React-TS SPA の画面ごとの仕様。各画面の **レイアウト、コンポーネント、ボタン、入力フィールド、
選択肢、バリデーション、状態、および各コントロールが呼び出す API** を網羅する。
`60-ui-spec.md`（概要）を補完し、`50-http-api-spec.md` / `50-openapi.yaml` に紐づく。

本書で用いる記法:
- **Button**: `Label` → アクション（API/操作）、有効/無効の条件。
- **Field**: 名前 — 入力型、必須か、バリデーション、デフォルト。
- **Option set**: select/dropdown の許容値とその取得元。
- **State**: loading / empty / error / success の挙動。

---

## 0. アプリシェル（全体レイアウト）

```
┌───────────────────────────────────────────────────────────┐
│ Top bar:  [logo go-jira-rs]   [project selector ▾]   [⚙ Settings] │
├──────────┬────────────────────────────────────────────────┤
│ Sidebar  │  Main content (routed screen)                   │
│ • Dashboard                                                 │
│ • Projects                                                  │
│ • Sync                                                      │
│ • Issues                                                    │
│ • SQL                                                       │
└──────────┴────────────────────────────────────────────────┘
            Toast container (bottom-right) for errors/success
```

**トップバー**
- **ロゴ / アプリ名** → `/`（Dashboard）へ遷移。
- **プロジェクトセレクタ**（dropdown）— Issues/SQL 画面で使う「アクティブプロジェクト」を選択。
  - 選択肢: `projects.list` の有効プロジェクト（`key — name`）。該当する場合（Dashboard）のみ先頭に
    「All projects」（すべてのプロジェクト）を追加。デフォルト: 最初の有効プロジェクト。localStorage に永続化。
  - 空の状態: 有効プロジェクトが無い場合は「No project — go to Projects」（プロジェクトがありません — Projects へ）と表示し、
    `/projects` へリンク。
- **設定ボタン** `⚙` → `/settings` へ遷移。

**サイドバー** — ナビリンク（Dashboard/Projects/Sync/Issues/SQL）。アクティブな経路をハイライト。
アクティブプロジェクト（`lastSynced != null`）が存在するまで、Issues/SQL は無効化（グレーアウト、
ツールチップ「Select & sync a project first」（先にプロジェクトを選択して同期してください））。

**グローバルな状態**
- API エラー時 → `error.message` を赤いトーストで表示。4xx はメッセージを表示、5xx は「Server error」を表示。
- 設定が無い状態での初回ロード → **初回起動 / オンボーディング**（§1）へリダイレクト。

---

## 1. 初回起動 / オンボーディング  （route `/welcome`）

`config.get` が Jira エンドポイント未設定を返した場合に表示。

**レイアウト**: 中央寄せのカード、単一ステップのフォーム。

**フィールド**
| フィールド | 型 | 必須 | バリデーション | デフォルト |
|-------|------|----------|------------|---------|
| Jira endpoint URL | text (url) | yes | `https://…` であること、空でないこと | empty |
| Email | text (email) | yes | 有効なメール形式 | empty |
| API token | password | yes | 空でないこと | empty |
| Data directory | text | no | 指定する場合は絶対パス | empty（=OS デフォルト） |

**ボタン**
- `Test connection`（接続テスト） → 任意: 入力値で `projects.fetch`（または軽量な ping）を呼び、
  成否をインラインで表示。endpoint/email/token が空でないとき有効。
- `Save & continue`（保存して続行） → フィールド値で `config.initialize`。成功時 → `/projects` へリダイレクト。
  必須フィールドが有効になるまで無効。

**状態**
- 送信中: ボタンにスピナー、フィールドは無効化。
- エラー: フォーム下にインラインエラー（`error.message`）。例: 認証 401 →「Authentication failed — check email/token」（認証失敗 — email/token を確認してください）。

---

## 2. ダッシュボード  （route `/`）

**目的**: 有効プロジェクトと直近の同期状況を一目で把握。

**レイアウト**: プロジェクトカードのグリッド + サマリヘッダー。

**サマリヘッダー**
- 有効プロジェクト総数、プロジェクト横断の issue 総数（`projects.list` + 任意のカウント）、
  直近の同期時刻（プロジェクト横断で最新）。

**プロジェクトカード（有効プロジェクトごとに1枚）**
- 表示: プロジェクト key、name、最終同期（相対時刻、または「Never」）、issue 数（取得可能なら）、
  同期中であれば実行中インジケータ。
- **ボタン**:
  - `Sync`（同期） → `sync.run {project: key}` を実行。カードは SSE 進捗バー付きの「Syncing…」（同期中…）に切り替わる。
  - `Open`（開く） → このプロジェクトをアクティブにして `/issues` へ遷移。

**状態**
- ロード中: スケルトンカード。
- 空（有効プロジェクトなし）: 「No enabled projects yet」（有効なプロジェクトがまだありません）の空状態パネルと
  `Go to Projects`（Projects へ）ボタン → `/projects`。
- エラー: トースト + 再試行ボタン。

---

## 3. プロジェクト  （route `/projects`）

**目的**: どの Jira プロジェクトを同期するかを管理。

**ツールバー**
- **ボタン** `Fetch from Jira`（Jira から取得） → `projects.fetch`。マージしてテーブルを更新し、取得件数を表示。
- **検索フィールド** — text、key/name に対するクライアントサイドフィルタ。プレースホルダ「Filter projects…」。
- **フィルタ（select）** `Show:`（表示:） — 選択肢: `All`（すべて、デフォルト）/ `Enabled`（有効）/ `Disabled`（無効）。

**テーブル列**
| 列 | 内容 | 備考 |
|--------|---------|-------|
| Key | プロジェクト key | ソート可 |
| Name | プロジェクト名 | ソート可 |
| Enabled | トグルスイッチ | 行ごとのコントロール（下記参照） |
| Last synced | 相対タイムスタンプまたは「Never」 | ソート可 |
| Actions | 行アクションボタン | 下記参照 |

**行ごとのコントロール**
- **Enabled トグル**（スイッチ） → on: `projects.enable {key}`、off: `projects.disable {key}`。
  無効化時は確認ダイアログを表示:「Disable sync for {KEY}? Local data is kept.」（{KEY} の同期を無効化しますか？ ローカルデータは保持されます）と
  `Cancel`（キャンセル）/ `Disable`（無効化）。楽観的 UI、エラー時はロールバック。
- **行アクション** `Sync now`（今すぐ同期）（アイコンボタン） → `sync.run {project: key}`（有効な行のみ）。
  行が無効、または既に同期中の場合は無効。

**状態**
- ロード中: テーブルスケルトン。
- 空（未取得）: `Fetch from Jira` の CTA 付き空状態。
- エラー: トースト。

---

## 4. 同期  （route `/sync`）

**目的**: 同期を実行し、リアルタイムの進捗を確認する。

**コントロールパネル**
- **Project（select）** — 選択肢: `All enabled`（有効すべて、デフォルト）+ 各有効プロジェクト（`key — name`）。
- **Mode（radio/segmented）** — 選択肢: `Incremental`（増分、デフォルト）/ `Full (force)`（フル(強制)）。
  Full のツールチップ:「Ignore checkpoint and re-fetch everything.」（チェックポイントを無視してすべて再取得）。
- **ボタン** `Run sync`（同期実行） → `sync.run {project?, force}`。実行中は `Running…`（実行中…）（無効）になり、
  `Cancel`（キャンセル）ボタンが表示される（ベストエフォート。v1 にキャンセル API が無ければ非表示）。

**ライブ進捗エリア**（SSE `GET /api/sync.progress` で駆動）
- 同期中のプロジェクトごとに進捗ブロック:
  - 現在のフェーズラベル: `Fetch issues` / `Metadata` / `Flatten` / `Verify` / `Done`（`SyncPhase` 由来）。
  - 進捗バー: `processed / total`（total 不明なら不定表示）。
  - ストリーミングメッセージ行（最新の `message`）。
- 完了時: `SyncOutcome` のサマリを表示 — 成功/失敗バッジ、処理件数、所要時間、整合性の警告があればそれも。
  失敗時 → `error` を含む赤いバナー。

**履歴パネル**（任意、`sync.status` 由来）
- プロジェクトごとの直近の同期結果（started/finished、success、items）。読み取り専用テーブル。

**状態**
- アイドル: コントロール有効、進捗エリアは空（「No sync running」（同期は実行されていません））。
- 実行中: キャンセル以外のコントロールは無効。SSE イベントでバーを更新。
- SSE 切断: 「Reconnecting…」（再接続中…）を表示。EventSource を再試行。
- エラー: 結果バナー + トースト。

---

## 5. Issues  （route `/issues`）

アクティブプロジェクト（トップバーのセレクタ）が必要。**目的**: 同期済み issue の閲覧/検索。

### 5a. フィルタバー
すべての選択肢は `metadata.get {project}` を出所とする。

| コントロール | 型 | 選択肢 / 挙動 |
|---------|------|--------------------|
| Text search | text | key/summary にマッチ（サーバーサイドの `filters` または `text` パラメータ）。300ms デバウンス |
| Status | multi-select | 選択肢 = `metadata.statuses[].name`、空 = すべて |
| Assignee | select | 選択肢 = 担当者の重複排除リスト（metadata または専用リスト）、`Unassigned`（未割り当て）オプション、空 = すべて |
| Priority | select | 選択肢 = `metadata.priorities`、空 = すべて |
| Issue type | select | 選択肢 = `metadata.issueTypes[].name`、空 = すべて |
| Labels | multi-select | 選択肢 = `metadata.labels`、AND/OR トグル任意（デフォルト OR） |
| Page size | select | 選択肢 `25` / `50`（デフォルト）/ `100` |

- **ボタン** `Apply`（適用） → `issues.search {project, filters, limit, offset:0}`（または変更時に自動適用）。
- **ボタン** `Clear`（クリア） → すべてのフィルタをデフォルトに戻して再検索。

### 5b. 結果テーブル
| 列 | 内容 |
|--------|---------|
| Key | `PROJ-123`（リンク → 詳細ドロワーを開く） |
| Summary | テキスト（省略表示、ツールチップで全文） |
| Status | バッジ（ステータスカテゴリで色分け） |
| Priority | テキスト/アイコン |
| Type | テキスト/アイコン |
| Assignee | 表示名または「Unassigned」 |
| Updated | 相対タイムスタンプ |

- 列ソート: key/updated/status（クライアントまたはサーバー）。
- **ページネーションフッター**: `‹ Prev`（前へ）/ `Next ›`（次へ）ボタン（境界で無効）、「Showing X–Y of {total}」。
- 行クリック → **Issue 詳細ドロワー**（5c）。

**状態**: ロード中（スケルトン行）、空（「No issues match these filters」（条件に一致する issue がありません））、エラー（トースト）。

### 5c. Issue 詳細ドロワー（サイドパネル）
行から開く。データは `issues.get {key}` と `issues.history {key}` 由来。

**ヘッダー**: issue key + summary、ステータスバッジ、`Open in Jira ↗`（Jira で開く）リンク（外部、`<endpoint>/browse/KEY` へ）。

**タブ**
1. **Details**（詳細） — 読み取り専用のフィールド一覧:
   - Status、Priority、Type、Resolution、Assignee、Reporter、Parent、Story points、Sprint、
     Labels（チップ）、Components（チップ）、Fix versions（チップ）、Due date、Created、Updated、Resolved、
     Description（レンダリングされたテキスト）。
2. **History**（履歴） — `issues.history` 由来のテーブル: 列 `When` / `Field` / `From` / `To` / `Author`、
   時系列順。空の状態「No recorded changes」（記録された変更はありません）。

**ボタン**: `Close`（閉じる）（×）、`Copy key`（key をコピー）。（v1 では編集なし — 読み取り専用。）

---

## 6. SQL  （route `/sql`）

アクティブプロジェクトが必要。**目的**: プロジェクトの DuckDB に対する任意の読み取り SQL を実行。

**レイアウト**: 左にスキーマサイドバー、上にエディタ、下に結果。

**スキーマサイドバー**（`sql.get-schema {project}` 由来）
- ツリー: table → columns（name + type）。table をクリックすると `SELECT * FROM <table> LIMIT 100`
  をエディタに挿入（またはカーソル位置に名前を追加）。`Refresh schema`（スキーマ更新）ボタン。

**エディタ**
- 複数行 SQL エディタ（SQL ハイライト付きのコードエディタ）。
- **フィールド** `Row limit`（行数上限） — number、デフォルト `500`、最小 1、最大例 10000。
- **ボタン**:
  - `Run`（実行）（Ctrl/Cmd+Enter） → `sql.execute {project, sql, limit}`。エディタが空または実行中は無効。
  - `Format`（整形）（任意） → クライアントサイドで SQL を整形。
  - `Clear`（クリア） → エディタを空にする。

**読み取り専用ガード（UI）**
- SQL が書き込み/DDL（`INSERT/UPDATE/DELETE/DROP/ALTER/CREATE` … で始まる）に見える場合、
  インライン警告「Only read queries are allowed」（読み取りクエリのみ許可されます）を表示し、バックエンドが許可する場合のみ
  `Run` を有効化。権威ある（最終的な）ガードはサーバーサイド（`74-implementation-pitfalls.md`）。

**結果エリア**
- 表形式グリッド: 列は `ResultSet.columns`、行は `ResultSet.rows`。
- フッター:「{n} rows in {ms} ms」。`Export CSV`（CSV エクスポート）ボタン → 現在の結果を CSV としてダウンロード（クライアントサイド）。
- エラー: DuckDB のエラーメッセージをそのまま赤いパネルで表示。

**状態**: アイドル（結果なし）、実行中（スピナー、`Run` 無効）、成功（グリッド）、エラー（メッセージパネル）。

---

## 7. 設定  （route `/settings`）

**目的**: 設定の表示/更新。データは `config.get` 由来。保存は `config.update` 経由。

**セクション: Jira connection**
| フィールド | 型 | 必須 | バリデーション |
|-------|------|----------|------------|
| Endpoint URL | text (url) | yes | https URL |
| Email | text (email) | yes | メール形式 |
| API token | password | 表示時は不要（`••••` を表示）。変更するにはユーザーが新しい値を入力 | 変更する場合は空でないこと |

- **ボタン** `Test connection`（接続テスト） → 現在の値で `projects.fetch`（または ping）を呼ぶ。結果をインライン表示。
- API token フィールドは伏字のプレースホルダを表示。`Change token`（トークンを変更）トグルで空の入力欄を表示。

**セクション: Sync settings**
| フィールド | 型 | 選択肢 / 範囲 | デフォルト |
|-------|------|-----------------|---------|
| Incremental sync | toggle | on/off | on |
| Sync margin (minutes) | number | 0–120 | 5 |

**セクション: Storage**
- **フィールド** Data directory — text（解決済みパスの読み取り専用表示。アプリが対応する場合のみ編集可）。
  注意: data dir の変更は再起動が必要な場合がある（ヒントを表示）。

**ボタン（ページフッター）**
- `Save`（保存） → 変更されたフィールドで `config.update`。フィールドが変更され、バリデーションを通過するまで無効。
  成功トースト「Settings saved」（設定を保存しました）。
- `Cancel`（キャンセル） → 未保存の変更を破棄。

**状態**: ロード中、保存中（Save にスピナー）、エラー（トースト/インライン）。

---

## 画面横断のルール

- **アクティブプロジェクトのゲーティング**: Issues と SQL はアクティブで同期済みのプロジェクトを必要とする。
  無い場合は Projects/Sync への CTA を持つ空状態を表示。
- **エラー**: すべての API 呼び出しは `{error:{code,message}}` をトーストにマッピング。フィールド単位のバリデーションエラーは
  インライン表示。
- **ロード**: すべてのデータビューにスケルトン/スピナーを用意。白紙画面を出さない。
- **空**: すべてのリスト/テーブルに、最も適切な次アクションを示す専用の空状態を用意。
- **楽観的更新**: enable/disable トグルのみ。失敗時はロールバック。
- **アクセシビリティ**: すべてのボタンにラベル/aria を付与。select はキーボード操作可能。色バッジにはテキストも併記。

## 選択肢の出所（単一リファレンス）

| Option set | 出所 |
|------------|--------|
| Project selector / lists | `projects.list`（必要に応じて有効のみ） |
| Status filter | `metadata.get → statuses[].name` |
| Priority filter | `metadata.get → priorities` |
| Issue type filter | `metadata.get → issueTypes[].name` |
| Labels filter | `metadata.get → labels` |
| Sync mode | 静的: Incremental / Full |
| Page size | 静的: 25 / 50 / 100 |
| Row limit (SQL) | 数値入力、デフォルト 500 |

## トレーサビリティ

すべての画面コントロールは `50-http-api-spec.md` / `50-openapi.yaml` のエンドポイントにマッピングされる。
v1 の画面は `11-feature-list.md` の v1 機能をすべてカバーする。v1 対象外の画面（Kanban、Charts、Dashboards、
Reports、Git、Process ターミナル、MCP/Agents、Budget）は意図的に存在しない — 後続フェーズを参照。
