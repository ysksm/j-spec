//! Sync pipeline (docs/41-sync-pipeline.md).
//!
//! Phases (v1): 1) fetch issues + history, 2) metadata, 3) field flatten, 4) integrity verify.
//! Progress is emitted after each step via a caller-supplied sink.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Duration, Utc};

use crate::domain::models::*;
use crate::domain::repository::{
    ConfigStore, IssueRepository, JiraGateway, MetadataRepository, SyncHistoryRepository,
};
use crate::error::Result;
use crate::infrastructure::database::DuckdbRepository;
use crate::infrastructure::jira::mapping;

/// A sink for progress events (CLI prints; web-server forwards over SSE).
pub trait ProgressSink: Send {
    fn emit(&mut self, progress: SyncProgress);
}

impl<F: FnMut(SyncProgress) + Send> ProgressSink for F {
    fn emit(&mut self, progress: SyncProgress) {
        self(progress)
    }
}

/// No-op sink.
pub struct NullSink;
impl ProgressSink for NullSink {
    fn emit(&mut self, _progress: SyncProgress) {}
}

pub struct SyncService {
    store: Arc<dyn ConfigStore>,
    jira: Arc<dyn JiraGateway>,
    repo: Arc<DuckdbRepository>,
}

impl SyncService {
    pub fn new(
        store: Arc<dyn ConfigStore>,
        jira: Arc<dyn JiraGateway>,
        repo: Arc<DuckdbRepository>,
    ) -> Self {
        Self { store, jira, repo }
    }

    /// Run sync for one project key, or all enabled projects if `None`.
    pub async fn run(
        &self,
        project: Option<&str>,
        force: bool,
        sink: &mut dyn ProgressSink,
    ) -> Result<Vec<SyncOutcome>> {
        let settings = self.store.load()?;
        let targets: Vec<String> = match project {
            Some(k) => vec![k.to_string()],
            None => settings
                .projects
                .iter()
                .filter(|p| p.enabled)
                .map(|p| p.key.clone())
                .collect(),
        };

        let mut outcomes = Vec::new();
        for key in targets {
            outcomes.push(self.run_one(&key, force, sink).await);
        }
        Ok(outcomes)
    }

    async fn run_one(&self, key: &str, force: bool, sink: &mut dyn ProgressSink) -> SyncOutcome {
        let started_at = Utc::now();
        match self.run_one_inner(key, force, sink).await {
            Ok(items) => {
                let finished_at = Utc::now();
                let outcome = SyncOutcome {
                    project: key.to_string(),
                    success: true,
                    items_processed: items,
                    error: None,
                    started_at,
                    finished_at,
                };
                let _ = self.repo.record(key, &outcome).await;
                let _ = self.update_checkpoint(key, finished_at);
                sink.emit(SyncProgress {
                    project: key.to_string(),
                    phase: SyncPhase::Done,
                    processed: items,
                    total: Some(items),
                    message: "sync complete".into(),
                });
                outcome
            }
            Err(e) => {
                let finished_at = Utc::now();
                let outcome = SyncOutcome {
                    project: key.to_string(),
                    success: false,
                    items_processed: 0,
                    error: Some(e.to_string()),
                    started_at,
                    finished_at,
                };
                // Record failure; leave checkpoint unchanged so next run retries the window.
                let _ = self.repo.record(key, &outcome).await;
                outcome
            }
        }
    }

    async fn run_one_inner(
        &self,
        key: &str,
        force: bool,
        sink: &mut dyn ProgressSink,
    ) -> Result<u64> {
        self.repo.ensure_schema(key).await?;
        let settings = self.store.load()?;
        let jql = self.build_jql(&settings, key, force);

        // Phase 1: fetch issues + history.
        sink.emit(progress(
            key,
            SyncPhase::FetchIssues,
            0,
            None,
            "fetching issues",
        ));
        let issues = self.jira.search_issues(&jql).await?;
        let total = issues.len() as u64;

        self.repo.upsert_issues(key, &issues).await?;
        let issue_ids: Vec<String> = issues.iter().map(|i| i.id.clone()).collect();
        let history: Vec<ChangeHistoryEntry> = issues
            .iter()
            .flat_map(|i| mapping::map_changelog(&i.raw))
            .collect();
        self.repo.replace_history(key, &history, &issue_ids).await?;
        sink.emit(progress(
            key,
            SyncPhase::FetchIssues,
            total,
            Some(total),
            "issues stored",
        ));

        // Phase 2: metadata.
        sink.emit(progress(
            key,
            SyncPhase::Metadata,
            0,
            None,
            "syncing metadata",
        ));
        let mut meta = self.jira.project_metadata(key).await?;
        meta.labels = distinct_labels(&issues);
        self.repo.replace_metadata(key, &meta).await?;

        // Phase 3: field flattening.
        sink.emit(progress(
            key,
            SyncPhase::Flatten,
            0,
            Some(total),
            "flattening fields",
        ));
        let names: HashMap<String, String> = self
            .jira
            .fields()
            .await?
            .into_iter()
            .map(|f| (f.field_id, f.display_name))
            .collect();
        let mut values: Vec<IssueFieldValue> = Vec::new();
        for issue in &issues {
            values.extend(mapping::flatten_fields(issue, &names));
        }
        self.repo
            .replace_field_values(key, &values, &issue_ids)
            .await?;

        // Phase 4: integrity verify (non-fatal).
        sink.emit(progress(
            key,
            SyncPhase::Verify,
            total,
            Some(total),
            "verifying",
        ));
        if let Ok(remote_count) = self.jira.issue_count(key).await {
            if let Ok(local_count) = self.repo.count(key).await {
                if !force && remote_count != local_count {
                    tracing::warn!(
                        project = key,
                        remote = remote_count,
                        local = local_count,
                        "issue count mismatch (incremental sync; not necessarily an error)"
                    );
                }
            }
        }

        Ok(total)
    }

    /// Build full vs incremental JQL (docs/40).
    fn build_jql(&self, settings: &ConfigSettings, key: &str, force: bool) -> String {
        let safe_key = key.replace('"', "");
        let last = settings
            .projects
            .iter()
            .find(|p| p.key == key)
            .and_then(|p| p.last_synced);
        if force || !settings.sync.incremental_enabled || last.is_none() {
            return format!("project = \"{safe_key}\" ORDER BY updated ASC, key ASC");
        }
        let since = last.unwrap() - Duration::minutes(settings.sync.margin_minutes.max(0));
        let ts = since.format("%Y/%m/%d %H:%M");
        format!("project = \"{safe_key}\" AND updated >= \"{ts}\" ORDER BY updated ASC, key ASC")
    }

    fn update_checkpoint(&self, key: &str, when: chrono::DateTime<Utc>) -> Result<()> {
        let mut settings = self.store.load()?;
        if let Some(p) = settings.projects.iter_mut().find(|p| p.key == key) {
            p.last_synced = Some(when);
        }
        self.store.save(&settings)
    }

    pub async fn status(&self, project: Option<&str>) -> Result<Vec<SyncStatus>> {
        let settings = self.store.load()?;
        let mut out = Vec::new();
        for p in &settings.projects {
            if let Some(k) = project {
                if p.key != k {
                    continue;
                }
            } else if !p.enabled {
                continue;
            }
            let last_outcome = self.repo.last(&p.key).await.ok().flatten();
            out.push(SyncStatus {
                project: p.key.clone(),
                last_synced: p.last_synced,
                running: false,
                last_outcome,
            });
        }
        Ok(out)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    pub project: String,
    pub last_synced: Option<chrono::DateTime<Utc>>,
    pub running: bool,
    pub last_outcome: Option<SyncOutcome>,
}

fn progress(
    project: &str,
    phase: SyncPhase,
    processed: u64,
    total: Option<u64>,
    message: &str,
) -> SyncProgress {
    SyncProgress {
        project: project.to_string(),
        phase,
        processed,
        total,
        message: message.to_string(),
    }
}

fn distinct_labels(issues: &[Issue]) -> Vec<String> {
    let mut set = std::collections::BTreeSet::new();
    for i in issues {
        for l in &i.labels {
            set.insert(l.clone());
        }
    }
    set.into_iter().collect()
}
