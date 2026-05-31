# 23 — ストレージレイアウト

## データルートの解決（優先順位）

1. `--data-dir <path>` CLI フラグ（または同等の設定値）。
2. `GO_JIRA_RS_HOME` 環境変数。
3. OS の設定ディレクトリ + `/go-jira-rs`:
   - Linux: `~/.config/go-jira-rs`
   - macOS: `~/Library/Application Support/go-jira-rs`
   - Windows: `%APPDATA%\go-jira-rs`

最初に一致したものが採用される。永続化されるすべての状態は、解決された**データルート**配下に置かれる。

## ディスク上のレイアウト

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

メモ:
- このレイアウトは本プロジェクトのために専用に設計されたものである。
- `duckdb-server.json` により、どのフロントエンドもすでに実行中の共有 DuckDB サーバーを探索できる。
- プロジェクト横断の**ワークスペース DB**（`db/_workspace/workspace.duckdb`）は v3 用に予約されており、
  v1 では作成しない。

## settings.json（v1 の形状）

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

正確な serde 構造体は `30-domain-models.md` で定義する。

## データ移行／エクスポート（将来）

- v1 はすべてを DuckDB に保存する。**CSV** および **DuckDB** ファイルへのエクスポートは後で可能にすべきである
  （`32-migration-and-export.md`）。テーブルの形状はエクスポートしやすく保つこと（型付きカラムで足りる箇所では
  不透明な blob を避ける）。

## シークレットの取り扱い

- API トークンは、データルート内の `settings.json` に平文で保存される。これはデータルートが、信頼できる
  ユーザー専用の場所であることを前提とする。`config show` およびあらゆる API レスポンスは、必ずこれをマスクしなければならない。
- 将来の拡張でシークレットを OS のキーチェーンに移すことがあり得る。v1 のスコープ外だが、それを妨げるような
  前提をハードコードしないこと。
