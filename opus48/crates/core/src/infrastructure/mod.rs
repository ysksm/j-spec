//! Infrastructure layer: concrete implementations of domain traits (docs/20, docs/21).

pub mod config;
pub mod database;
pub mod duckdb;
pub mod jira;
pub mod paths;

pub use config::FileConfigStore;
pub use database::DuckdbRepository;
pub use duckdb::{DuckdbServer, ServerDiscovery};
pub use jira::JiraClient;
