//! Issue read service (docs/50, docs/51). All queries are parameterized/escaped (docs/74).

use std::sync::Arc;

use crate::domain::models::{ChangeHistoryEntry, Issue, IssueFilters, ProjectMetadata};
use crate::domain::repository::{IssueRepository, MetadataRepository};
use crate::error::Result;

pub struct IssueService {
    issues: Arc<dyn IssueRepository>,
    metadata: Arc<dyn MetadataRepository>,
}

impl IssueService {
    pub fn new(issues: Arc<dyn IssueRepository>, metadata: Arc<dyn MetadataRepository>) -> Self {
        Self { issues, metadata }
    }

    pub async fn search(
        &self,
        project: &str,
        filters: &IssueFilters,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Issue>, i64)> {
        self.issues.search(project, filters, limit, offset).await
    }

    pub async fn get(&self, project: &str, key: &str) -> Result<Issue> {
        self.issues.get(project, key).await
    }

    pub async fn history(&self, project: &str, key: &str) -> Result<Vec<ChangeHistoryEntry>> {
        self.issues.history(project, key).await
    }

    pub async fn metadata(&self, project: &str) -> Result<ProjectMetadata> {
        self.metadata.get_metadata(project).await
    }
}
