# 61 — GUI (Tauri) Spec

The desktop app: **Tauri** backend (Rust, `crates/tauri-app`) + the shared React-TS frontend in a WebView.

## Approach

To keep the frontend backend-agnostic (`60-ui-spec.md`), the Tauri app exposes the **same internal HTTP
API** locally rather than a separate IPC surface. Two valid options — pick in the GUI task and record here:

- **Option A (recommended): embed the web-server.** Tauri starts the `web-server` (or its router) bound
  to `127.0.0.1:<random>` at launch; the WebView loads the SPA and calls `/api/*` exactly as in the
  browser. Minimal divergence between GUI and Web.
- **Option B: Tauri commands.** Bridge each `/api/*` action to a `#[tauri::command]`. More native, but
  the frontend then needs a Tauri-specific transport. Only choose if A proves problematic.

## DuckDB server lifecycle (GUI)

- The Tauri backend **starts the shared DuckDB HTTP server at app launch** and **stops it on exit**
  (see `22-duckdb-http-interface.md`).
- It writes/reads `duckdb-server.json` so a concurrently-run CLI can reuse the same server.
- On shutdown, flush in-flight work, then terminate the DuckDB process cleanly.

## Process model

```
Tauri app
 ├─ WebView (React SPA)  ──HTTP──>  embedded web-server (127.0.0.1)
 │                                        └─ core ──HTTP──> DuckDB server
 └─ manages: spawn/stop web-server + DuckDB server
```

## Filesystem & config

- Uses the same data-root resolution as CLI/Web (`23-storage-layout.md`).
- A first-run flow guides the user through `config.initialize` if no settings exist.

## Build & distribution

- `tauri build` produces platform bundles (`.app`/`.dmg` macOS, `.msi`/`.exe` Windows, `.deb`/AppImage Linux).
- The DuckDB `httpserver` extension must be available at runtime: bundle it or install on first run —
  decide in the GUI task and document the chosen mechanism here.
- Frontend assets are built (`pnpm build`) and embedded per Tauri config.

## Permissions / security

- DuckDB and the embedded server bind to **localhost only**, with the per-process token.
- Tauri's allowlist: enable only the APIs the app needs (fs for data root, shell/process for spawning
  the DuckDB server). Keep the surface minimal.

## Not in v1

Native menus beyond basics, auto-update, deep-linking, terminal/process UI.
