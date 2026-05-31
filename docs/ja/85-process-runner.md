# 85 — Process Runner (v4)

> **Phase: v4.** ストリーミング出力を伴って外部コマンド（npm/シェルスクリプト、ビルドタスク）を実行する。
> v5 における AI エージェントの起動の基盤となる（`86`）。

## Purpose

go-jira-rs から外部プロセスを起動・管理する。通常は登録済みの Git ワークスペース（`84`）内で動作し、
ライブにストリーミングされる stdout/stderr、シグナル制御、ライフサイクル追跡を提供する。

## Model

- **process** とは、次の要素を持つ起動済みの子コマンドである: id、command + args、作業ディレクトリ（ワークスペースのパス）、
  env、status（running/exited/failed）、終了コード、出力バッファ。
- 出力は、ターミナルが必要な場合（インタラクティブツール、カラー表示）には **PTY** を介してキャプチャされ、
  サブスクライバーへ送出される。後から接続したサブスクライバーがコンテキストを得られるよう、サイズ上限のある **リングバッファ** が直近の出力を保持する。
- プロセスはメモリ上で追跡される（DuckDB ではない）。レジストリが id → ハンドルのマッピングを保持する。

## Streaming transport

- `GET /api/process.attach?id=...` の **WebSocket** が stdout/stderr をリアルタイムでストリーミングし、stdin を受け付ける。
- あるいは、出力のみを消費するクライアント向けに SSE を利用する。web/GUI のターミナルは WebSocket を使用する。

## Script discovery

- `scripts.list` は、ワークスペース内の実行可能なスクリプトを検出する: `package.json` のスクリプト（npm/pnpm/yarn）、
  シェルスクリプト（`*.sh`）、Windows バッチ（`*.bat`）。これにより UI はそれらをワンクリック実行として提示できる。

## Safety

- プロセスは **登録済みのワークスペースパス内でのみ** 実行される（`84` と同様の包含チェック）。
- **エージェント/プロセスガード**: プロセスがワークスペースを保持している間、破壊的な Git 操作はブロックされる（`84`）。
- リソースの衛生管理: 出力リングバッファの上限を強制する。終了時にハンドルをクリーンアップする。シャットダウン時に孤児となった子プロセスを kill する
  （グレースフルシャットダウン、`20-architecture.md`）。
- コマンド実行は強力な機能であるため、localhost のみに限定し、同じ信頼モデルの背後に置いておく。

## API additions

- `process.start` — Body `{ workspaceId, command, args?, env? }` → `{ id }`。
- `process.list` — 実行中/最近のプロセス。
- `process.get` — Body `{ id }` → ステータス + 直近の出力。
- `process.signal` — Body `{ id, signal }`（例: TERM/KILL）。
- `process.delete` — 完了したプロセスをレジストリから削除する。
- `process.attach` — **WebSocket** の stdio ストリーム。
- `scripts.list` — Body `{ workspaceId }` → 検出されたスクリプト。

`50-openapi.yaml` に追加（WebSocket ルートは別途ドキュメント化）。

## CLI additions

- `run --workspace <ID> -- <cmd...>` — コマンドを実行し、出力をターミナルへストリーミングする。
- `scripts list --workspace <ID>`。

## UI additions

**Terminal / Process** パネル（構築時に `62-screen-spec.md` を拡張する）:
- ワークスペースを選び、検出されたスクリプトを選択するかコマンドを入力して実行し、ストリーミングされる出力を監視し、
  シグナルを送る。実行中/最近のプロセスを一覧表示する。

## Tests

- 短いコマンドを起動し、キャプチャされた出力と終了コードを検証する。
- リングバッファの上限挙動。後から接続した場合にバッファされたコンテキストを受信する。
- シグナルの配送（TERM が長時間実行中のプロセスを停止させる）。
- ワークスペース外でのパス包含拒否。

## Out of scope

- 基本的な xterm レンダリングを超える、完全に多重化されたターミナルエミュレーター UI。
- リモートプロセスの実行。
