//! CLI output helpers: aligned tables (default) and JSON/CSV (docs/51 output conventions).

use gjrs_core::domain::models::{ChangeHistoryEntry, Issue, Project, ResultSet};
use gjrs_core::service::SyncStatus;

pub fn print_json<T: serde::Serialize>(value: &T) -> gjrs_core::Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

pub fn print_projects(projects: &[Project]) {
    println!("{:<10} {:<30} {:<8} LAST SYNCED", "KEY", "NAME", "ENABLED");
    for p in projects {
        let last = p
            .last_synced
            .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "-".into());
        println!(
            "{:<10} {:<30} {:<8} {}",
            truncate(&p.key, 10),
            truncate(&p.name, 30),
            p.enabled,
            last
        );
    }
}

pub fn print_issues(issues: &[Issue], total: i64) {
    println!("{:<12} {:<14} {:<12} SUMMARY", "KEY", "STATUS", "ASSIGNEE");
    for i in issues {
        println!(
            "{:<12} {:<14} {:<12} {}",
            truncate(&i.key, 12),
            truncate(&i.status, 14),
            truncate(i.assignee.as_deref().unwrap_or("-"), 12),
            truncate(&i.summary, 60)
        );
    }
    println!("\n{} shown of {} total", issues.len(), total);
}

pub fn print_issue_detail(i: &Issue) {
    println!("{} — {}", i.key, i.summary);
    println!("  Type:     {}", i.issue_type);
    println!("  Status:   {}", i.status);
    println!("  Priority: {}", i.priority.as_deref().unwrap_or("-"));
    println!("  Assignee: {}", i.assignee.as_deref().unwrap_or("-"));
    println!("  Reporter: {}", i.reporter.as_deref().unwrap_or("-"));
    if let Some(sp) = i.story_points {
        println!("  Points:   {sp}");
    }
    if !i.labels.is_empty() {
        println!("  Labels:   {}", i.labels.join(", "));
    }
    println!("  Created:  {}", i.created_at.format("%Y-%m-%d %H:%M"));
    println!("  Updated:  {}", i.updated_at.format("%Y-%m-%d %H:%M"));
    if let Some(d) = &i.description {
        println!("\n{d}");
    }
}

pub fn print_history(history: &[ChangeHistoryEntry]) {
    println!(
        "{:<20} {:<18} {:<20} {:<20} AUTHOR",
        "WHEN", "FIELD", "FROM", "TO"
    );
    for h in history {
        println!(
            "{:<20} {:<18} {:<20} {:<20} {}",
            h.changed_at.format("%Y-%m-%d %H:%M"),
            truncate(&h.field, 18),
            truncate(h.from_value.as_deref().unwrap_or("-"), 20),
            truncate(h.to_value.as_deref().unwrap_or("-"), 20),
            h.author.as_deref().unwrap_or("-")
        );
    }
}

pub fn print_status(statuses: &[SyncStatus]) {
    for s in statuses {
        let last = s
            .last_synced
            .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "never".into());
        println!("{}: last synced {}", s.project, last);
    }
}

pub fn print_resultset(rs: &ResultSet) {
    let headers: Vec<String> = rs.columns.iter().map(|c| c.name.clone()).collect();
    println!("{}", headers.join(" | "));
    for row in &rs.rows {
        let cells: Vec<String> = row.iter().map(cell_to_string).collect();
        println!("{}", cells.join(" | "));
    }
    println!("\n{} rows", rs.rows.len());
}

pub fn print_csv(rs: &ResultSet) {
    let headers: Vec<String> = rs.columns.iter().map(|c| csv_escape(&c.name)).collect();
    println!("{}", headers.join(","));
    for row in &rs.rows {
        let cells: Vec<String> = row.iter().map(|v| csv_escape(&cell_to_string(v))).collect();
        println!("{}", cells.join(","));
    }
}

fn cell_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
