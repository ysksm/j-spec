//! Domain layer: pure data types + repository traits. No I/O here (docs/20, docs/30).

pub mod models;
pub mod repository;

pub use models::*;
pub use repository::*;
