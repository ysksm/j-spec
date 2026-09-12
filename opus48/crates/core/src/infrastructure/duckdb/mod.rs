//! DuckDB-over-HTTP infrastructure (docs/22). No native `libduckdb` linking.

pub mod client;
pub mod server;

pub use client::DuckdbHttpClient;
pub use server::{DuckdbServer, ServerDiscovery};
