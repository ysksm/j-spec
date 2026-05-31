//! Data-root resolution (docs/23-storage-layout.md).
//!
//! Priority: explicit `--data-dir` > `GO_JIRA_RS_HOME` env > OS config dir.
//! This build targets **Windows** first: the OS default is `%APPDATA%\go-jira-rs`.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

const APP_DIR: &str = "go-jira-rs";
const ENV_HOME: &str = "GO_JIRA_RS_HOME";

/// Resolve the data root following the documented priority order.
///
/// `override_dir` corresponds to the `--data-dir` flag / `dataDir` config value.
pub fn resolve_data_root(override_dir: Option<&str>) -> Result<PathBuf> {
    if let Some(dir) = override_dir.filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    if let Ok(env) = std::env::var(ENV_HOME) {
        if !env.is_empty() {
            return Ok(PathBuf::from(env));
        }
    }
    os_default_data_root()
}

/// OS config directory + `/go-jira-rs`.
///
/// - Windows: `%APPDATA%\go-jira-rs`
/// - macOS:   `~/Library/Application Support/go-jira-rs`
/// - Linux:   `~/.config/go-jira-rs`
fn os_default_data_root() -> Result<PathBuf> {
    // `dirs::config_dir()` already maps to %APPDATA% on Windows, which is what docs/23 specifies.
    let base = dirs::config_dir()
        .ok_or_else(|| Error::Config("could not determine OS config directory".into()))?;
    Ok(base.join(APP_DIR))
}

/// Ensure the data root (and standard subdirs) exist; returns the root.
pub fn ensure_data_root(root: &Path) -> Result<()> {
    std::fs::create_dir_all(root.join("db"))?;
    Ok(())
}

pub fn settings_path(root: &Path) -> PathBuf {
    root.join("settings.json")
}

pub fn server_discovery_path(root: &Path) -> PathBuf {
    root.join("duckdb-server.json")
}

/// Per-project DuckDB file: `<root>/db/<KEY>/data.duckdb`.
pub fn project_db_path(root: &Path, project_key: &str) -> PathBuf {
    root.join("db").join(project_key).join("data.duckdb")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_wins() {
        let p = resolve_data_root(Some("/tmp/custom")).unwrap();
        assert_eq!(p, PathBuf::from("/tmp/custom"));
    }

    #[test]
    fn project_db_path_layout() {
        let p = project_db_path(Path::new("/data"), "ABC");
        assert!(p.ends_with("db/ABC/data.duckdb") || p.ends_with("db\\ABC\\data.duckdb"));
    }
}
