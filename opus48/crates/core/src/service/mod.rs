//! Service layer: orchestration / business logic (docs/20).

pub mod app;
pub mod config_service;
pub mod issue_service;
pub mod project_service;
pub mod query_service;
pub mod sync_service;

pub use app::App;
pub use config_service::ConfigService;
pub use issue_service::IssueService;
pub use project_service::ProjectService;
pub use query_service::QueryService;
pub use sync_service::{NullSink, ProgressSink, SyncService, SyncStatus};
