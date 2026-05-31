//! `core` — the shared library crate for go-jira-rs (opus48 Windows-targeted build).
//!
//! All business logic lives here; CLI/Web/Tauri shells are thin wrappers (docs/20).
//! Layering: `domain` <- `service` <- `infrastructure`.

pub mod domain;
pub mod error;
pub mod infrastructure;
pub mod service;

pub use error::{Error, Result};

/// The version embedded at build time (CLI `version`, GUI about box).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
