//! Small SQL value-formatting helpers.
//!
//! Internal queries embed filter values, so they MUST be escaped, never raw-concatenated
//! (docs/74-implementation-pitfalls.md). DuckDB uses single quotes for strings; we double them.

use chrono::{DateTime, Utc};
use serde_json::Value;

/// Quote a string literal safely: `'it''s'`.
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// `Option<&str>` → quoted literal or `NULL`.
pub fn quote_opt(s: Option<&str>) -> String {
    match s {
        Some(v) => quote(v),
        None => "NULL".to_string(),
    }
}

/// Optional timestamp → quoted ISO-8601 literal or `NULL`.
pub fn ts_opt(t: Option<DateTime<Utc>>) -> String {
    match t {
        Some(v) => quote(&v.to_rfc3339()),
        None => "NULL".to_string(),
    }
}

pub fn ts(t: DateTime<Utc>) -> String {
    quote(&t.to_rfc3339())
}

/// Optional float → numeric literal or `NULL`.
pub fn num_opt(n: Option<f64>) -> String {
    match n {
        Some(v) => v.to_string(),
        None => "NULL".to_string(),
    }
}

pub fn boolean(b: bool) -> &'static str {
    if b {
        "TRUE"
    } else {
        "FALSE"
    }
}

/// Serialize a `Vec<String>` to a JSON-array string literal for a VARCHAR column.
pub fn json_array(items: &[String]) -> String {
    let json = serde_json::to_string(items).unwrap_or_else(|_| "[]".to_string());
    quote(&json)
}

// --- Result-row decoding helpers ---

pub fn as_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Null => None,
        other => Some(other.to_string()),
    }
}

pub fn as_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

pub fn as_datetime(v: &Value) -> Option<DateTime<Utc>> {
    let s = as_str(v)?;
    DateTime::parse_from_rfc3339(&s)
        .map(|d| d.with_timezone(&Utc))
        .ok()
}

pub fn parse_json_array(v: &Value) -> Vec<String> {
    if let Some(s) = as_str(v) {
        if let Ok(arr) = serde_json::from_str::<Vec<String>>(&s) {
            return arr;
        }
    }
    Vec::new()
}
