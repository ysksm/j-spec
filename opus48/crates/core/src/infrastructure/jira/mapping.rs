//! Map Jira REST JSON into domain models, including custom-field resolution (docs/40).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::domain::models::*;

/// Field resolver: maps well-known concepts (story points, sprint) to `customfield_*` ids
/// by inspecting the field catalog (`/rest/api/3/field`).
#[derive(Debug, Default, Clone)]
pub struct FieldResolver {
    pub story_points_field: Option<String>,
    pub sprint_field: Option<String>,
    pub catalog: Vec<JiraField>,
}

impl FieldResolver {
    pub fn from_fields(fields: &[Value]) -> Self {
        let mut catalog = Vec::new();
        let mut story_points_field = None;
        let mut sprint_field = None;
        for f in fields {
            let id = f
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let name = f
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let custom_type = f
                .get("schema")
                .and_then(|s| s.get("custom"))
                .and_then(Value::as_str)
                .map(|s| s.to_string());
            let name_lc = name.to_lowercase();
            if story_points_field.is_none()
                && (name_lc == "story points" || name_lc == "story point estimate")
            {
                story_points_field = Some(id.clone());
            }
            if sprint_field.is_none() && name_lc == "sprint" {
                sprint_field = Some(id.clone());
            }
            catalog.push(JiraField {
                field_id: id,
                display_name: name,
                custom_type,
            });
        }
        Self {
            story_points_field,
            sprint_field,
            catalog,
        }
    }

    pub fn name_map(&self) -> HashMap<String, String> {
        self.catalog
            .iter()
            .map(|f| (f.field_id.clone(), f.display_name.clone()))
            .collect()
    }
}

fn dt(v: Option<&Value>) -> Option<DateTime<Utc>> {
    let s = v?.as_str()?;
    // Jira returns e.g. "2026-05-31T12:00:00.000+0000"; try RFC3339 first then a fallback.
    DateTime::parse_from_rfc3339(s)
        .ok()
        .or_else(|| DateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.3f%z").ok())
        .map(|d| d.with_timezone(&Utc))
}

fn str_field(fields: &Value, key: &str) -> Option<String> {
    fields
        .get(key)
        .and_then(Value::as_str)
        .map(|s| s.to_string())
}

fn named(fields: &Value, key: &str) -> Option<String> {
    fields
        .get(key)
        .and_then(|v| v.get("name"))
        .and_then(Value::as_str)
        .map(|s| s.to_string())
}

/// Map a single Jira issue JSON object to the `Issue` domain model.
pub fn map_issue(raw: &Value, resolver: &FieldResolver) -> Option<Issue> {
    let id = raw.get("id").and_then(Value::as_str)?.to_string();
    let key = raw.get("key").and_then(Value::as_str)?.to_string();
    let fields = raw.get("fields").cloned().unwrap_or(Value::Null);

    let project_id = fields
        .get("project")
        .and_then(|p| p.get("id"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();

    let status = named(&fields, "status").unwrap_or_default();
    let status_category = fields
        .get("status")
        .and_then(|s| s.get("statusCategory"))
        .and_then(|c| c.get("name"))
        .and_then(Value::as_str)
        .map(|s| s.to_string());

    let labels = fields
        .get("labels")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let components = fields
        .get("components")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.get("name").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let fix_versions = fields
        .get("fixVersions")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.get("name").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let story_points = resolver
        .story_points_field
        .as_ref()
        .and_then(|f| fields.get(f))
        .and_then(Value::as_f64);

    let sprint = resolver.sprint_field.as_ref().and_then(|f| {
        let v = fields.get(f)?;
        // Sprint custom field is an array of sprint objects (or strings on older instances).
        match v {
            Value::Array(arr) => arr
                .last()
                .and_then(|s| s.get("name").and_then(Value::as_str).map(String::from)),
            Value::String(s) => Some(s.clone()),
            _ => None,
        }
    });

    Some(Issue {
        id,
        key,
        project_id,
        summary: str_field(&fields, "summary").unwrap_or_default(),
        description: description_text(&fields),
        status,
        status_category,
        priority: named(&fields, "priority"),
        issue_type: named(&fields, "issuetype").unwrap_or_default(),
        resolution: named(&fields, "resolution"),
        assignee: fields
            .get("assignee")
            .and_then(|a| a.get("displayName"))
            .and_then(Value::as_str)
            .map(String::from),
        reporter: fields
            .get("reporter")
            .and_then(|a| a.get("displayName"))
            .and_then(Value::as_str)
            .map(String::from),
        labels,
        components,
        fix_versions,
        parent_key: fields
            .get("parent")
            .and_then(|p| p.get("key"))
            .and_then(Value::as_str)
            .map(String::from),
        story_points,
        sprint,
        due_date: dt(fields.get("duedate")),
        created_at: dt(fields.get("created")).unwrap_or_else(Utc::now),
        updated_at: dt(fields.get("updated")).unwrap_or_else(Utc::now),
        resolved_at: dt(fields.get("resolutiondate")),
        raw: raw.clone(),
    })
}

/// Jira v3 descriptions are ADF (Atlassian Document Format) JSON; extract plain text.
fn description_text(fields: &Value) -> Option<String> {
    match fields.get("description") {
        Some(Value::String(s)) => Some(s.clone()),
        Some(v @ Value::Object(_)) => {
            let mut out = String::new();
            collect_adf_text(v, &mut out);
            if out.trim().is_empty() {
                None
            } else {
                Some(out.trim().to_string())
            }
        }
        _ => None,
    }
}

fn collect_adf_text(node: &Value, out: &mut String) {
    if let Some(text) = node.get("text").and_then(Value::as_str) {
        out.push_str(text);
    }
    if let Some(content) = node.get("content").and_then(Value::as_array) {
        for child in content {
            collect_adf_text(child, out);
        }
        if node.get("type").and_then(Value::as_str) == Some("paragraph") {
            out.push('\n');
        }
    }
}

/// Parse the `changelog.histories[]` of an issue into change-history rows.
pub fn map_changelog(raw: &Value) -> Vec<ChangeHistoryEntry> {
    let issue_id = raw
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let issue_key = raw.get("key").and_then(Value::as_str).map(String::from);
    let mut out = Vec::new();
    let Some(histories) = raw
        .get("changelog")
        .and_then(|c| c.get("histories"))
        .and_then(Value::as_array)
    else {
        return out;
    };
    for h in histories {
        let author = h
            .get("author")
            .and_then(|a| a.get("displayName"))
            .and_then(Value::as_str)
            .map(String::from);
        let changed_at = dt(h.get("created")).unwrap_or_else(Utc::now);
        if let Some(items) = h.get("items").and_then(Value::as_array) {
            for item in items {
                out.push(ChangeHistoryEntry {
                    issue_id: issue_id.clone(),
                    issue_key: issue_key.clone(),
                    field: item
                        .get("field")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    from_value: item
                        .get("fromString")
                        .and_then(Value::as_str)
                        .map(String::from),
                    to_value: item
                        .get("toString")
                        .and_then(Value::as_str)
                        .map(String::from),
                    author: author.clone(),
                    changed_at,
                });
            }
        }
    }
    out
}

/// Flatten an issue's `fields` object into per-field rows (docs/41 phase 3).
pub fn flatten_fields(issue: &Issue, names: &HashMap<String, String>) -> Vec<IssueFieldValue> {
    let now = Utc::now();
    let Some(fields) = issue.raw.get("fields").and_then(Value::as_object) else {
        return Vec::new();
    };
    fields
        .iter()
        .map(|(field_id, value)| {
            let (value_text, value_json, value_type) = classify_value(value);
            IssueFieldValue {
                issue_id: issue.id.clone(),
                issue_key: Some(issue.key.clone()),
                project_id: Some(issue.project_id.clone()),
                field_id: field_id.clone(),
                field_name: names.get(field_id).cloned(),
                value_text,
                value_json,
                value_type,
                synced_at: now,
            }
        })
        .collect()
}

fn classify_value(v: &Value) -> (Option<String>, Option<String>, Option<String>) {
    match v {
        Value::Null => (None, None, Some("null".into())),
        Value::Bool(b) => (Some(b.to_string()), None, Some("boolean".into())),
        Value::Number(n) => (Some(n.to_string()), None, Some("number".into())),
        Value::String(s) => (Some(s.clone()), None, Some("string".into())),
        Value::Array(_) | Value::Object(_) => (
            None,
            Some(v.to_string()),
            Some(if v.is_array() { "array" } else { "object" }.into()),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_fields() -> Vec<Value> {
        vec![
            json!({"id": "summary", "name": "Summary"}),
            json!({"id": "customfield_10016", "name": "Story Points", "schema": {"custom": "x-points"}}),
            json!({"id": "customfield_10020", "name": "Sprint"}),
        ]
    }

    fn sample_issue() -> Value {
        json!({
            "id": "10001",
            "key": "ABC-1",
            "fields": {
                "project": {"id": "100"},
                "summary": "Do the thing",
                "status": {"name": "In Progress", "statusCategory": {"name": "In Progress"}},
                "issuetype": {"name": "Story"},
                "priority": {"name": "High"},
                "assignee": {"displayName": "Ada"},
                "reporter": {"displayName": "Linus"},
                "labels": ["backend", "urgent"],
                "components": [{"name": "api"}],
                "fixVersions": [{"name": "v1.0"}],
                "customfield_10016": 5.0,
                "customfield_10020": [{"name": "Sprint 3"}],
                "created": "2026-01-01T10:00:00.000+0000",
                "updated": "2026-02-01T10:00:00.000+0000",
                "description": {
                    "type": "doc",
                    "content": [
                        {"type": "paragraph", "content": [{"type": "text", "text": "Hello world"}]}
                    ]
                }
            },
            "changelog": {
                "histories": [
                    {
                        "author": {"displayName": "Ada"},
                        "created": "2026-01-15T09:00:00.000+0000",
                        "items": [
                            {"field": "status", "fromString": "To Do", "toString": "In Progress"}
                        ]
                    }
                ]
            }
        })
    }

    #[test]
    fn resolver_finds_custom_fields() {
        let r = FieldResolver::from_fields(&sample_fields());
        assert_eq!(r.story_points_field.as_deref(), Some("customfield_10016"));
        assert_eq!(r.sprint_field.as_deref(), Some("customfield_10020"));
    }

    #[test]
    fn maps_issue_with_custom_fields() {
        let r = FieldResolver::from_fields(&sample_fields());
        let issue = map_issue(&sample_issue(), &r).expect("mapped");
        assert_eq!(issue.key, "ABC-1");
        assert_eq!(issue.status, "In Progress");
        assert_eq!(issue.status_category.as_deref(), Some("In Progress"));
        assert_eq!(issue.issue_type, "Story");
        assert_eq!(issue.assignee.as_deref(), Some("Ada"));
        assert_eq!(issue.labels, vec!["backend", "urgent"]);
        assert_eq!(issue.components, vec!["api"]);
        assert_eq!(issue.fix_versions, vec!["v1.0"]);
        assert_eq!(issue.story_points, Some(5.0));
        assert_eq!(issue.sprint.as_deref(), Some("Sprint 3"));
        assert_eq!(issue.description.as_deref(), Some("Hello world"));
    }

    #[test]
    fn maps_changelog() {
        let entries = map_changelog(&sample_issue());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].field, "status");
        assert_eq!(entries[0].from_value.as_deref(), Some("To Do"));
        assert_eq!(entries[0].to_value.as_deref(), Some("In Progress"));
        assert_eq!(entries[0].author.as_deref(), Some("Ada"));
    }

    #[test]
    fn flattens_fields() {
        let r = FieldResolver::from_fields(&sample_fields());
        let issue = map_issue(&sample_issue(), &r).unwrap();
        let names = r.name_map();
        let values = flatten_fields(&issue, &names);
        let sp = values
            .iter()
            .find(|v| v.field_id == "customfield_10016")
            .unwrap();
        assert_eq!(sp.field_name.as_deref(), Some("Story Points"));
        assert_eq!(sp.value_text.as_deref(), Some("5.0"));
        assert_eq!(sp.value_type.as_deref(), Some("number"));
    }
}
