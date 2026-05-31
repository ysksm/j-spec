# 61 — GUI (Tauri) 仕様

デスクトップアプリ: **Tauri** バックエンド (Rust, `crates/tauri-app`) + WebView内の共有 React-TS フロントエンド。

## アプローチ

フロントエンドをバックエンド非依存に保つため (`60-ui-spec.md`)、Tauriアプリは別個のIPCサーフェスではなく、
**同じ内部HTTP API** をローカルで公開します。有効な選択肢は2つあります — GUIタスクで選択し、ここに記録してください。

- **オプションA (推奨): web-serverを組み込む。** Tauriは起動時に `web-server` (またはそのルーター) を
  `127.0.0.1:<random>` にバインドして起動します。WebViewはSPAを読み込み、ブラウザと全く同じように
  `/api/*` を呼び出します。GUIとWebの間の差異が最小限になります。
- **オプションB: Tauriコマンド。** 各 `/api/*` アクションを `#[tauri::command]` にブリッジします。よりネイティブですが、
  その場合フロントエンドにはTauri固有のトランスポートが必要になります。Aが問題となる場合にのみ選択してください。

## DuckDBサーバーのライフサイクル (GUI)

- Tauriバックエンドは**アプリ起動時に共有DuckDB HTTPサーバーを起動**し、**終了時に停止**します
  (`22-duckdb-http-interface.md` を参照)。
- `duckdb-server.json` を書き込み/読み取りし、同時に実行されるCLIが同じサーバーを再利用できるようにします。
- シャットダウン時には、処理中の作業をフラッシュしてから、DuckDBプロセスをクリーンに終了します。

## プロセスモデル

```
Tauri app
 ├─ WebView (React SPA)  ──HTTP──>  embedded web-server (127.0.0.1)
 │                                        └─ core ──HTTP──> DuckDB server
 └─ manages: spawn/stop web-server + DuckDB server
```

## ファイルシステムと設定

- CLI/Webと同じデータルート解決を使用します (`23-storage-layout.md`)。
- 初回起動フローは、設定が存在しない場合にユーザーを `config.initialize` へ案内します。

## ビルドと配布

- `tauri build` はプラットフォーム別のバンドルを生成します (macOSは `.app`/`.dmg`、Windowsは `.msi`/`.exe`、Linuxは `.deb`/AppImage)。
- DuckDBの `httpserver` 拡張機能は実行時に利用可能でなければなりません。バンドルするか初回起動時にインストールするか —
  GUIタスクで決定し、選択したメカニズムをここに文書化してください。
- フロントエンドアセットはビルドされ (`pnpm build`)、Tauri設定に従って組み込まれます。

## 権限 / セキュリティ

- DuckDBと組み込みサーバーは、プロセスごとのトークンとともに、**localhostのみ**にバインドします。
- Tauriのallowlist: アプリが必要とするAPIのみを有効にします (データルート用のfs、DuckDBサーバー起動用のshell/process)。
  サーフェスを最小限に保ちます。

## v1の対象外

基本的なものを超えるネイティブメニュー、自動更新、ディープリンク、ターミナル/プロセスUI。
