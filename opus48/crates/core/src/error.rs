//! Core error type shared across all layers (see docs/30-domain-models.md §Errors).

use thiserror::Error;

/// The single error type returned by `core`. Each shell (CLI/Web/Tauri) maps these
/// variants onto its own surface (exit code, HTTP status, etc.).
#[derive(Debug, Error)]
pub enum Error {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("jira error ({status}): {message}")]
    Jira { status: u16, message: String },

    #[error("duckdb error: {0}")]
    Duckdb(String),

    #[error("not found")]
    NotFound,

    #[error("validation error: {0}")]
    Validation(String),

    #[error("io error: {0}")]
    Io(String),

    #[error("serialization error: {0}")]
    Serde(String),
}

impl Error {
    /// CLI exit code mapping (see docs/51-cli-spec.md).
    pub fn exit_code(&self) -> i32 {
        match self {
            Error::Validation(_) | Error::Config(_) => 2,
            Error::Jira { .. } => 3,
            Error::Duckdb(_) => 4,
            _ => 1,
        }
    }

    /// Stable error code string used in HTTP error envelopes (docs/50).
    pub fn code(&self) -> &'static str {
        match self {
            Error::Config(_) => "CONFIG",
            Error::Jira { .. } => "JIRA",
            Error::Duckdb(_) => "DUCKDB",
            Error::NotFound => "NOT_FOUND",
            Error::Validation(_) => "VALIDATION",
            Error::Io(_) => "IO",
            Error::Serde(_) => "SERDE",
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e.to_string())
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        if e.is_connect() || e.is_timeout() {
            Error::Duckdb(format!("transport error: {e}"))
        } else {
            Error::Io(e.to_string())
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
