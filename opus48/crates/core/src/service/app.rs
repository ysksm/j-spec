//! Application wiring: build all services from a resolved data root (docs/20).
//!
//! Shared by the CLI and web-server shells so neither duplicates dependency construction.

use std::path::PathBuf;
use std::sync::Arc;

use crate::domain::repository::{ConfigStore, JiraGateway};
use crate::error::{Error, Result};
use crate::infrastructure::config::FileConfigStore;
use crate::infrastructure::database::DuckdbRepository;
use crate::infrastructure::duckdb::DuckdbServer;
use crate::infrastructure::jira::JiraClient;
use crate::infrastructure::paths;
use crate::service::{ConfigService, IssueService, ProjectService, QueryService, SyncService};

/// Fully-wired services for one data root. Holds the DuckDB server handle alive.
pub struct App {
    pub data_root: PathBuf,
    pub config: ConfigService,
    store: Arc<dyn ConfigStore>,
    repo: Arc<DuckdbRepository>,
    _server: Option<Arc<DuckdbServer>>,
}

impl App {
    /// Build with config only (no DuckDB server) — for `config`/`project` commands that don't touch the DB.
    pub fn config_only(data_dir_override: Option<&str>) -> Result<Self> {
        let root = resolve_root(data_dir_override)?;
        paths::ensure_data_root(&root)?;
        let store: Arc<dyn ConfigStore> = Arc::new(FileConfigStore::new(root.clone()));
        let config = ConfigService::new(store.clone());
        // A placeholder repo with a dummy client; DB-touching methods are not used in this mode.
        let dummy = crate::infrastructure::duckdb::DuckdbHttpClient::new("http://127.0.0.1:0/", "");
        let repo = Arc::new(DuckdbRepository::new(root.clone(), dummy));
        Ok(Self {
            data_root: root,
            config,
            store,
            repo,
            _server: None,
        })
    }

    /// Build with a live DuckDB server connection (for sync/issue/query commands).
    pub async fn with_database(data_dir_override: Option<&str>) -> Result<Self> {
        let root = resolve_root(data_dir_override)?;
        paths::ensure_data_root(&root)?;
        let store: Arc<dyn ConfigStore> = Arc::new(FileConfigStore::new(root.clone()));
        let config = ConfigService::new(store.clone());

        let server = DuckdbServer::connect_or_start(&root).await?;
        let client = server.client();
        let repo = Arc::new(DuckdbRepository::new(root.clone(), client));

        Ok(Self {
            data_root: root,
            config,
            store,
            repo,
            _server: Some(Arc::new(server)),
        })
    }

    fn jira_client(&self) -> Result<Arc<dyn JiraGateway>> {
        let s = self.store.load()?;
        if s.jira.endpoint.is_empty() {
            return Err(Error::Config(
                "Jira is not configured. Run `config init` first.".into(),
            ));
        }
        Ok(Arc::new(JiraClient::new(
            s.jira.endpoint,
            &s.jira.email,
            &s.jira.api_token,
        )))
    }

    pub fn project_service(&self) -> Result<ProjectService> {
        Ok(ProjectService::new(self.store.clone(), self.jira_client()?))
    }

    pub fn sync_service(&self) -> Result<SyncService> {
        Ok(SyncService::new(
            self.store.clone(),
            self.jira_client()?,
            self.repo.clone(),
        ))
    }

    pub fn issue_service(&self) -> IssueService {
        IssueService::new(self.repo.clone(), self.repo.clone())
    }

    pub fn query_service(&self) -> QueryService {
        QueryService::new(self.repo.clone())
    }
}

fn resolve_root(data_dir_override: Option<&str>) -> Result<PathBuf> {
    // CLI flag wins; else fall back to a configured dataDir; else OS default.
    if let Some(d) = data_dir_override.filter(|d| !d.is_empty()) {
        return paths::resolve_data_root(Some(d));
    }
    // Peek at any existing settings for a configured dataDir, without requiring the DB.
    if let Ok(root) = paths::resolve_data_root(None) {
        let store = FileConfigStore::new(root.clone());
        if let Ok(s) = store.load() {
            if let Some(dir) = s.data_dir.filter(|d| !d.is_empty()) {
                return Ok(PathBuf::from(dir));
            }
        }
        return Ok(root);
    }
    paths::resolve_data_root(None)
}
