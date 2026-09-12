//! Authenticated Jira Cloud REST v3 client with retry + paging (docs/40).

use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use serde_json::Value;

use crate::domain::models::*;
use crate::domain::repository::JiraGateway;
use crate::error::{Error, Result};
use crate::infrastructure::jira::mapping::{self, FieldResolver};

#[derive(Clone)]
pub struct JiraClient {
    base_url: String,
    auth_header: String,
    http: reqwest::Client,
}

impl JiraClient {
    /// Build a client. `base_url` is injectable so tests can point at the mock Jira server.
    pub fn new(base_url: impl Into<String>, email: &str, api_token: &str) -> Self {
        let creds = format!("{email}:{api_token}");
        let encoded = base64::engine::general_purpose::STANDARD.encode(creds);
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .unwrap_or_default();
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            auth_header: format!("Basic {encoded}"),
            http,
        }
    }

    async fn get_json(&self, path_and_query: &str) -> Result<Value> {
        let url = format!("{}{}", self.base_url, path_and_query);
        self.send_with_retry(reqwest::Method::GET, &url, None).await
    }

    async fn post_json(&self, path: &str, body: Value) -> Result<Value> {
        let url = format!("{}{}", self.base_url, path);
        self.send_with_retry(reqwest::Method::POST, &url, Some(body))
            .await
    }

    /// Send with retry on 429/5xx, honoring `Retry-After` (docs/40 rate limits).
    async fn send_with_retry(
        &self,
        method: reqwest::Method,
        url: &str,
        body: Option<Value>,
    ) -> Result<Value> {
        let mut attempt = 0u32;
        loop {
            let mut req = self
                .http
                .request(method.clone(), url)
                .header(reqwest::header::AUTHORIZATION, &self.auth_header)
                .header(reqwest::header::ACCEPT, "application/json");
            if let Some(b) = &body {
                req = req.json(b);
            }
            let resp = req.send().await?;
            let status = resp.status();

            if status.is_success() {
                if status == reqwest::StatusCode::NO_CONTENT {
                    return Ok(Value::Null);
                }
                return resp.json::<Value>().await.map_err(Error::from);
            }

            let retryable =
                status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error();
            if retryable && attempt < 4 {
                let retry_after = resp
                    .headers()
                    .get(reqwest::header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok());
                let wait = retry_after.unwrap_or(1u64 << attempt);
                tokio::time::sleep(Duration::from_secs(wait)).await;
                attempt += 1;
                continue;
            }

            let text = resp.text().await.unwrap_or_default();
            return Err(Error::Jira {
                status: status.as_u16(),
                message: text,
            });
        }
    }

    async fn resolver(&self) -> Result<FieldResolver> {
        let fields = self.get_json("/rest/api/3/field").await?;
        let arr = fields.as_array().cloned().unwrap_or_default();
        Ok(FieldResolver::from_fields(&arr))
    }

    /// Page through `/search/jql` collecting all issues with changelog expanded.
    async fn search_paged(&self, jql: &str, resolver: &FieldResolver) -> Result<Vec<Issue>> {
        let mut issues = Vec::new();
        let mut start_at = 0u64;
        let batch = 100u64;
        loop {
            let body = serde_json::json!({
                "jql": jql,
                "startAt": start_at,
                "maxResults": batch,
                "expand": ["changelog"],
                "fields": ["*all"],
            });
            let page = self.post_json("/rest/api/3/search/jql", body).await?;
            let page_issues = page
                .get("issues")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let got = page_issues.len() as u64;
            for raw in &page_issues {
                if let Some(issue) = mapping::map_issue(raw, resolver) {
                    issues.push(issue);
                }
            }
            let total = page.get("total").and_then(Value::as_u64);
            start_at += got;
            let is_last = page.get("isLast").and_then(Value::as_bool).unwrap_or(false);
            if got == 0 || is_last || total.map(|t| start_at >= t).unwrap_or(false) {
                break;
            }
        }
        Ok(issues)
    }
}

#[async_trait]
impl JiraGateway for JiraClient {
    async fn list_projects(&self) -> Result<Vec<Project>> {
        let mut projects = Vec::new();
        let mut start_at = 0u64;
        loop {
            let page = self
                .get_json(&format!(
                    "/rest/api/3/project/search?startAt={start_at}&maxResults=50"
                ))
                .await?;
            let values = page
                .get("values")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let got = values.len() as u64;
            for v in &values {
                projects.push(Project {
                    key: v
                        .get("key")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    id: v
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    name: v
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    enabled: false,
                    last_synced: None,
                });
            }
            start_at += got;
            let is_last = page.get("isLast").and_then(Value::as_bool).unwrap_or(true);
            if got == 0 || is_last {
                break;
            }
        }
        Ok(projects)
    }

    async fn search_issues(&self, jql: &str) -> Result<Vec<Issue>> {
        let resolver = self.resolver().await?;
        self.search_paged(jql, &resolver).await
    }

    async fn get_issue(&self, key: &str) -> Result<Issue> {
        let resolver = self.resolver().await?;
        let raw = self
            .get_json(&format!("/rest/api/3/issue/{key}?expand=changelog"))
            .await?;
        mapping::map_issue(&raw, &resolver).ok_or(Error::NotFound)
    }

    async fn project_metadata(&self, project_key: &str) -> Result<ProjectMetadata> {
        let mut meta = ProjectMetadata::default();

        // Statuses (per issue type) → flatten to (name, category).
        if let Ok(statuses) = self
            .get_json(&format!("/rest/api/3/project/{project_key}/statuses"))
            .await
        {
            if let Some(types) = statuses.as_array() {
                for t in types {
                    if let Some(list) = t.get("statuses").and_then(Value::as_array) {
                        for s in list {
                            meta.statuses.push(Status {
                                project_id: project_key.to_string(),
                                name: s
                                    .get("name")
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_string(),
                                category: s
                                    .get("statusCategory")
                                    .and_then(|c| c.get("name"))
                                    .and_then(Value::as_str)
                                    .unwrap_or_default()
                                    .to_string(),
                            });
                        }
                    }
                }
            }
        }

        if let Ok(priorities) = self.get_json("/rest/api/3/priority").await {
            if let Some(arr) = priorities.as_array() {
                for p in arr {
                    if let Some(name) = p.get("name").and_then(Value::as_str) {
                        meta.priorities.push(Priority {
                            name: name.to_string(),
                        });
                    }
                }
            }
        }

        if let Ok(types) = self.get_json("/rest/api/3/issuetype").await {
            if let Some(arr) = types.as_array() {
                for t in arr {
                    meta.issue_types.push(IssueType {
                        project_id: project_key.to_string(),
                        name: t
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        subtask: t.get("subtask").and_then(Value::as_bool).unwrap_or(false),
                    });
                }
            }
        }

        if let Ok(comps) = self
            .get_json(&format!("/rest/api/3/project/{project_key}/components"))
            .await
        {
            if let Some(arr) = comps.as_array() {
                for c in arr {
                    meta.components.push(Component {
                        id: c
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        name: c
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                    });
                }
            }
        }

        if let Ok(versions) = self
            .get_json(&format!("/rest/api/3/project/{project_key}/versions"))
            .await
        {
            if let Some(arr) = versions.as_array() {
                for v in arr {
                    meta.fix_versions.push(FixVersion {
                        id: v
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        name: v
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string(),
                        released: v.get("released").and_then(Value::as_bool).unwrap_or(false),
                    });
                }
            }
        }

        Ok(meta)
    }

    async fn fields(&self) -> Result<Vec<JiraField>> {
        Ok(self.resolver().await?.catalog)
    }

    async fn issue_count(&self, project_key: &str) -> Result<i64> {
        let jql = format!("project = \"{}\"", project_key.replace('"', ""));
        let body = serde_json::json!({ "jql": jql, "maxResults": 0 });
        let resp = self.post_json("/rest/api/3/search/jql", body).await?;
        Ok(resp.get("total").and_then(Value::as_i64).unwrap_or(0))
    }
}
