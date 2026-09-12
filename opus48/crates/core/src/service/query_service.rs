//! SQL analytics service (docs/22, docs/50, docs/51). Read-oriented; row-limited.

use std::sync::Arc;

use crate::domain::models::ResultSet;
use crate::domain::repository::{QueryRepository, TableSchema};
use crate::error::Result;

pub const DEFAULT_LIMIT: i64 = 500;

pub struct QueryService {
    repo: Arc<dyn QueryRepository>,
}

impl QueryService {
    pub fn new(repo: Arc<dyn QueryRepository>) -> Self {
        Self { repo }
    }

    pub async fn execute(&self, project: &str, sql: &str, limit: Option<i64>) -> Result<ResultSet> {
        self.repo
            .execute_sql(project, sql, limit.unwrap_or(DEFAULT_LIMIT))
            .await
    }

    pub async fn schema(&self, project: &str) -> Result<Vec<TableSchema>> {
        self.repo.schema(project).await
    }
}
