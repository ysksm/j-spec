//! Project service (docs/11, docs/50, docs/51).
//!
//! `fetch` merges Jira's project list into config while preserving the `enabled` flag and checkpoint.

use std::sync::Arc;

use crate::domain::models::{Project, ProjectConfig};
use crate::domain::repository::{ConfigStore, JiraGateway};
use crate::error::{Error, Result};

pub struct ProjectService {
    store: Arc<dyn ConfigStore>,
    jira: Arc<dyn JiraGateway>,
}

impl ProjectService {
    pub fn new(store: Arc<dyn ConfigStore>, jira: Arc<dyn JiraGateway>) -> Self {
        Self { store, jira }
    }

    pub fn list(&self) -> Result<Vec<Project>> {
        let settings = self.store.load()?;
        Ok(settings.projects.iter().map(Project::from).collect())
    }

    /// Fetch projects from Jira, merge with local config (preserve enabled + lastSynced).
    pub async fn fetch(&self) -> Result<Vec<Project>> {
        let mut settings = self.store.load()?;
        let remote = self.jira.list_projects().await?;

        let mut merged: Vec<ProjectConfig> = Vec::new();
        for r in &remote {
            let existing = settings.projects.iter().find(|p| p.key == r.key);
            merged.push(ProjectConfig {
                key: r.key.clone(),
                name: r.name.clone(),
                id: r.id.clone(),
                enabled: existing.map(|e| e.enabled).unwrap_or(false),
                last_synced: existing.and_then(|e| e.last_synced),
            });
        }
        settings.projects = merged;
        self.store.save(&settings)?;
        Ok(settings.projects.iter().map(Project::from).collect())
    }

    pub fn set_enabled(&self, key: &str, enabled: bool) -> Result<Project> {
        let mut settings = self.store.load()?;
        let p = settings
            .projects
            .iter_mut()
            .find(|p| p.key == key)
            .ok_or(Error::NotFound)?;
        p.enabled = enabled;
        let project = Project::from(&*p);
        self.store.save(&settings)?;
        Ok(project)
    }
}
