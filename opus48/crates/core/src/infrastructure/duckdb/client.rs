//! `DuckdbHttpClient` — the only way SQL is executed (docs/22).
//!
//! ## Wire contract (pinned for the `httpserver` community extension)
//!
//! - **Request**: `POST http://127.0.0.1:<port>/` with the SQL string as the raw body,
//!   `Authorization: Bearer <token>`, and `X-DuckDB-Format: JSONCompact` to request a
//!   compact, typed JSON result.
//! - **Response (success)**: a JSON object of the ClickHouse-style shape
//!   `{ "meta": [ { "name": "...", "type": "..." } ], "data": [ [ ...row... ] ] }`.
//!   For statements with no result set, the body may be empty or `{}`.
//! - **Response (error)**: a non-2xx status with a plain-text or JSON error body, which is
//!   surfaced verbatim as `Error::Duckdb`.
//!
//! Because the extension has historically varied, the parser is tolerant: it accepts the
//! `{meta,data}` shape, an array-of-objects shape, and an empty body.

use serde_json::Value;

use crate::domain::models::{ColumnMeta, ResultSet};
use crate::error::{Error, Result};

#[derive(Clone)]
pub struct DuckdbHttpClient {
    base_url: String,
    token: String,
    http: reqwest::Client,
}

impl DuckdbHttpClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            token: token.into(),
            http: reqwest::Client::new(),
        }
    }

    /// Run a query expected to return rows.
    pub async fn query(&self, sql: &str) -> Result<ResultSet> {
        let body = self.post_sql(sql).await?;
        parse_result(&body)
    }

    /// Run a statement with no meaningful result set (DDL/DML).
    pub async fn execute(&self, sql: &str) -> Result<()> {
        self.post_sql(sql).await?;
        Ok(())
    }

    /// Execute statements that target a per-project DB by ATTACHing it first.
    ///
    /// All project work is qualified under the alias `proj`; this keeps a single long-lived
    /// server process serving many project DB files (docs/22 "per-project databases").
    pub async fn query_in_db(&self, db_path: &str, sql: &str) -> Result<ResultSet> {
        let attach = attach_prefix(db_path);
        let body = self.post_sql(&format!("{attach}{sql}")).await?;
        parse_result(&body)
    }

    pub async fn execute_in_db(&self, db_path: &str, sql: &str) -> Result<()> {
        let attach = attach_prefix(db_path);
        self.post_sql(&format!("{attach}{sql}")).await?;
        Ok(())
    }

    async fn post_sql(&self, sql: &str) -> Result<String> {
        let resp = self
            .http
            .post(&self.base_url)
            .bearer_auth(&self.token)
            .header("X-DuckDB-Format", "JSONCompact")
            .body(sql.to_string())
            .send()
            .await
            .map_err(|e| Error::Duckdb(format!("DuckDB server not available: {e}")))?;

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| Error::Duckdb(e.to_string()))?;
        if !status.is_success() {
            return Err(Error::Duckdb(format!("HTTP {}: {}", status.as_u16(), text)));
        }
        Ok(text)
    }
}

/// Build an `ATTACH ... ; USE proj;` prefix so subsequent SQL targets the project DB.
///
/// `IF NOT EXISTS` makes it safe to send on every request against a shared server.
fn attach_prefix(db_path: &str) -> String {
    let escaped = db_path.replace('\'', "''");
    format!("ATTACH IF NOT EXISTS '{escaped}' AS proj; USE proj; ")
}

/// Parse the tolerant set of response shapes into a `ResultSet`.
fn parse_result(body: &str) -> Result<ResultSet> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Ok(ResultSet::default());
    }
    let v: Value = serde_json::from_str(trimmed)
        .map_err(|e| Error::Duckdb(format!("invalid JSON from DuckDB: {e}; body={trimmed}")))?;

    // Shape 1: { "meta": [{name,type}], "data": [[...]] }
    if let (Some(meta), Some(data)) = (v.get("meta"), v.get("data")) {
        let columns = meta
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|c| ColumnMeta {
                        name: c
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        col_type: c
                            .get("type")
                            .and_then(Value::as_str)
                            .unwrap_or("VARCHAR")
                            .to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let rows = data
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|row| row.as_array().cloned().unwrap_or_default())
                    .collect()
            })
            .unwrap_or_default();
        return Ok(ResultSet { columns, rows });
    }

    // Shape 2: array of row-objects [{col: val, ...}, ...]
    if let Some(arr) = v.as_array() {
        if arr.is_empty() {
            return Ok(ResultSet::default());
        }
        let mut columns: Vec<ColumnMeta> = Vec::new();
        if let Some(first) = arr.first().and_then(Value::as_object) {
            for k in first.keys() {
                columns.push(ColumnMeta {
                    name: k.clone(),
                    col_type: "VARCHAR".into(),
                });
            }
        }
        let rows = arr
            .iter()
            .map(|row| {
                columns
                    .iter()
                    .map(|c| row.get(&c.name).cloned().unwrap_or(Value::Null))
                    .collect()
            })
            .collect();
        return Ok(ResultSet { columns, rows });
    }

    // Anything else: treat as an empty result.
    Ok(ResultSet::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_meta_data_shape() {
        let body = r#"{"meta":[{"name":"x","type":"INTEGER"}],"data":[[1],[2]]}"#;
        let rs = parse_result(body).unwrap();
        assert_eq!(rs.columns.len(), 1);
        assert_eq!(rs.columns[0].name, "x");
        assert_eq!(rs.rows.len(), 2);
        assert_eq!(rs.rows[0][0], serde_json::json!(1));
    }

    #[test]
    fn parses_array_of_objects() {
        let body = r#"[{"a":1,"b":"hi"}]"#;
        let rs = parse_result(body).unwrap();
        assert_eq!(rs.columns.len(), 2);
        assert_eq!(rs.rows[0].len(), 2);
    }

    #[test]
    fn empty_body_is_empty_result() {
        assert_eq!(parse_result("").unwrap().rows.len(), 0);
    }

    #[test]
    fn attach_prefix_escapes_quotes() {
        let p = attach_prefix("C:\\db\\it's.duckdb");
        assert!(p.contains("it''s.duckdb"));
        assert!(p.contains("USE proj;"));
    }
}
