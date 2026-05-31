//! `DuckdbServer` — locate-or-start the shared DuckDB `httpserver` process (docs/22).
//!
//! Windows-first: the DuckDB executable is discovered as `duckdb.exe` on `PATH` (or via the
//! `DUCKDB_BIN` environment variable). A discovery file `duckdb-server.json` under the data root
//! lets any frontend (CLI/Web/Tauri) attach to an already-running server instead of spawning a
//! second one.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::infrastructure::duckdb::client::DuckdbHttpClient;
use crate::infrastructure::paths;

/// Contents of `duckdb-server.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerDiscovery {
    pub port: u16,
    pub token: String,
    pub pid: u32,
}

impl ServerDiscovery {
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }
}

/// Manages the lifecycle of the shared DuckDB HTTP server for this data root.
pub struct DuckdbServer {
    root: PathBuf,
    child: Option<Child>,
    discovery: ServerDiscovery,
}

impl DuckdbServer {
    /// Connect to a running server (via the discovery file) or spawn a new one.
    pub async fn connect_or_start(root: &Path) -> Result<Self> {
        paths::ensure_data_root(root)?;

        // Try an existing server first.
        if let Some(disc) = read_discovery(root) {
            let client = DuckdbHttpClient::new(disc.base_url(), disc.token.clone());
            if health_check(&client).await.is_ok() {
                return Ok(Self {
                    root: root.to_path_buf(),
                    child: None,
                    discovery: disc,
                });
            }
        }

        Self::spawn(root).await
    }

    /// Spawn a fresh DuckDB httpserver process bound to localhost.
    async fn spawn(root: &Path) -> Result<Self> {
        let port = pick_port();
        let token = random_token();
        let bin = duckdb_binary();

        // Init SQL: load the httpserver extension and start it bound to localhost with our token.
        let init_sql = format!(
            "INSTALL httpserver FROM community; LOAD httpserver; \
             SELECT httpserver_start('127.0.0.1', {port}, '{token}');"
        );

        // The DuckDB CLI runs the init then stays alive reading stdin (we hold the pipe open),
        // which keeps the embedded HTTP server serving requests.
        let mut cmd = Command::new(&bin);
        cmd.arg("-unsigned")
            .arg("-cmd")
            .arg(&init_sql)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let child = cmd.spawn().map_err(|e| {
            Error::Duckdb(format!(
                "failed to spawn DuckDB ('{}'): {e}. Install the DuckDB CLI or set DUCKDB_BIN.",
                bin.display()
            ))
        })?;
        let pid = child.id();

        let discovery = ServerDiscovery { port, token, pid };
        let client = DuckdbHttpClient::new(discovery.base_url(), discovery.token.clone());

        // Wait for readiness (SELECT 1) with backoff.
        wait_ready(&client).await?;

        write_discovery(root, &discovery)?;

        Ok(Self {
            root: root.to_path_buf(),
            child: Some(child),
            discovery,
        })
    }

    pub fn client(&self) -> DuckdbHttpClient {
        DuckdbHttpClient::new(self.discovery.base_url(), self.discovery.token.clone())
    }

    pub fn discovery(&self) -> &ServerDiscovery {
        &self.discovery
    }

    /// Stop the server only if this manager spawned it; remove the discovery file.
    pub fn shutdown(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(paths::server_discovery_path(&self.root));
        }
    }
}

impl Drop for DuckdbServer {
    fn drop(&mut self) {
        // Be conservative: a CLI process that connected to a shared server must not kill it.
        if self.child.is_some() {
            self.shutdown();
        }
    }
}

async fn health_check(client: &DuckdbHttpClient) -> Result<()> {
    let rs = client.query("SELECT 1").await?;
    if rs.rows.is_empty() {
        return Err(Error::Duckdb("health check returned no rows".into()));
    }
    Ok(())
}

async fn wait_ready(client: &DuckdbHttpClient) -> Result<()> {
    let mut delay = Duration::from_millis(100);
    for _ in 0..8 {
        if health_check(client).await.is_ok() {
            return Ok(());
        }
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(Duration::from_secs(2));
    }
    Err(Error::Duckdb(
        "DuckDB server did not become ready in time".into(),
    ))
}

fn duckdb_binary() -> PathBuf {
    if let Ok(p) = std::env::var("DUCKDB_BIN") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    // On Windows the PATH lookup resolves `duckdb` to `duckdb.exe` automatically.
    PathBuf::from("duckdb")
}

fn read_discovery(root: &Path) -> Option<ServerDiscovery> {
    let text = std::fs::read_to_string(paths::server_discovery_path(root)).ok()?;
    serde_json::from_str(&text).ok()
}

fn write_discovery(root: &Path, disc: &ServerDiscovery) -> Result<()> {
    let text = serde_json::to_string_pretty(disc)?;
    std::fs::write(paths::server_discovery_path(root), text)?;
    Ok(())
}

/// Pick a port. We derive a stable-ish high port from the PID to reduce collisions; the OS would
/// reject a clash and the next spawn retries. Kept simple for v1.
fn pick_port() -> u16 {
    let base = 9999u16;
    let jitter = (std::process::id() % 1000) as u16;
    base.saturating_add(jitter).max(1024)
}

fn random_token() -> String {
    // Cheap, dependency-free token: PID + nanosecond clock. Sufficient for a localhost-only bearer.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{:x}{:x}", std::process::id(), nanos)
}
