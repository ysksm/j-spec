//! Web server: internal HTTP API (`POST /api/{domain}.{action}`) + SSE + static SPA (docs/50).

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::response::sse::{Event, Sse};
use axum::routing::{get, post};
use axum::{Json, Router};
use gjrs_core::domain::models::{IssueFilters, SyncProgress};
use gjrs_core::service::App;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

mod error;
use error::ApiError;

type SharedApp = Arc<App>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .init();

    let data_dir = std::env::var("GO_JIRA_RS_HOME").ok();
    let app = match App::with_database(data_dir.as_deref()).await {
        Ok(a) => Arc::new(a),
        Err(e) => {
            tracing::error!("failed to start: {e}");
            std::process::exit(1);
        }
    };

    let static_dir = std::env::var("FRONTEND_DIST").unwrap_or_else(|_| "frontend/dist".into());
    let router = build_router(app, &static_dir);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8787);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    tracing::info!("listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, router).await.expect("serve");
}

fn build_router(app: SharedApp, static_dir: &str) -> Router {
    let api = Router::new()
        .route("/config.get", post(config_get))
        .route("/config.update", post(config_update))
        .route("/config.initialize", post(config_initialize))
        .route("/projects.list", post(projects_list))
        .route("/projects.fetch", post(projects_fetch))
        .route("/projects.enable", post(projects_enable))
        .route("/projects.disable", post(projects_disable))
        .route("/sync.run", post(sync_run))
        .route("/sync.status", post(sync_status))
        .route("/sync.progress", get(sync_progress))
        .route("/issues.search", post(issues_search))
        .route("/issues.get", post(issues_get))
        .route("/issues.history", post(issues_history))
        .route("/metadata.get", post(metadata_get))
        .route("/sql.execute", post(sql_execute))
        .route("/sql.get-schema", post(sql_schema))
        .with_state(app);

    Router::new()
        .nest("/api", api)
        .fallback_service(ServeDir::new(static_dir))
        .layer(CorsLayer::permissive())
}

// --- Config ---

async fn config_get(State(app): State<SharedApp>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({ "config": app.config.get_redacted()? })))
}

async fn config_update(
    State(app): State<SharedApp>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({ "config": app.config.update(body)? })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InitBody {
    endpoint: String,
    email: String,
    api_token: String,
    data_dir: Option<String>,
}

async fn config_initialize(
    State(app): State<SharedApp>,
    Json(b): Json<InitBody>,
) -> Result<Json<Value>, ApiError> {
    let c = app
        .config
        .initialize(&b.endpoint, &b.email, &b.api_token, b.data_dir)?;
    Ok(Json(json!({ "config": c })))
}

// --- Projects ---

async fn projects_list(State(app): State<SharedApp>) -> Result<Json<Value>, ApiError> {
    let projects = app.project_service()?.list()?;
    Ok(Json(json!({ "projects": projects })))
}

async fn projects_fetch(State(app): State<SharedApp>) -> Result<Json<Value>, ApiError> {
    let projects = app.project_service()?.fetch().await?;
    Ok(Json(json!({ "projects": projects })))
}

#[derive(Deserialize)]
struct KeyBody {
    key: String,
}

async fn projects_enable(
    State(app): State<SharedApp>,
    Json(b): Json<KeyBody>,
) -> Result<Json<Value>, ApiError> {
    let project = app.project_service()?.set_enabled(&b.key, true)?;
    Ok(Json(json!({ "project": project })))
}

async fn projects_disable(
    State(app): State<SharedApp>,
    Json(b): Json<KeyBody>,
) -> Result<Json<Value>, ApiError> {
    let project = app.project_service()?.set_enabled(&b.key, false)?;
    Ok(Json(json!({ "project": project })))
}

// --- Sync ---

#[derive(Deserialize, Default)]
struct SyncRunBody {
    #[serde(default)]
    project: Option<String>,
    #[serde(default)]
    force: bool,
}

async fn sync_run(
    State(app): State<SharedApp>,
    Json(b): Json<SyncRunBody>,
) -> Result<Json<Value>, ApiError> {
    let svc = app.sync_service()?;
    let mut sink = gjrs_core::service::NullSink;
    let outcome = svc.run(b.project.as_deref(), b.force, &mut sink).await?;
    Ok(Json(json!({ "outcome": outcome })))
}

#[derive(Deserialize, Default)]
struct SyncStatusBody {
    #[serde(default)]
    project: Option<String>,
}

async fn sync_status(
    State(app): State<SharedApp>,
    Json(b): Json<SyncStatusBody>,
) -> Result<Json<Value>, ApiError> {
    let status = app.sync_service()?.status(b.project.as_deref()).await?;
    Ok(Json(json!({ "status": status })))
}

#[derive(Deserialize)]
struct ProgressQuery {
    project: Option<String>,
    #[serde(default)]
    force: bool,
}

/// SSE: run a sync and stream `SyncProgress` events, ending with a `done` event (docs/50).
async fn sync_progress(
    State(app): State<SharedApp>,
    Query(q): Query<ProgressQuery>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let (tx, rx) = tokio::sync::mpsc::channel::<SyncProgress>(64);
    tokio::spawn(async move {
        if let Ok(svc) = app.sync_service() {
            let mut sink = move |p: SyncProgress| {
                let _ = tx.try_send(p);
            };
            let _ = svc.run(q.project.as_deref(), q.force, &mut sink).await;
        }
    });

    let stream = ReceiverStream::new(rx)
        .map(|p| {
            let data = serde_json::to_string(&p).unwrap_or_default();
            Ok(Event::default().event("progress").data(data))
        })
        .chain(tokio_stream::once(Ok(Event::default()
            .event("done")
            .data("{}"))));

    Sse::new(stream)
}

// --- Issues ---

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchBody {
    project: String,
    #[serde(default)]
    filters: Option<IssueFilters>,
    #[serde(default)]
    limit: Option<i64>,
    #[serde(default)]
    offset: Option<i64>,
}

async fn issues_search(
    State(app): State<SharedApp>,
    Json(b): Json<SearchBody>,
) -> Result<Json<Value>, ApiError> {
    let filters = b.filters.unwrap_or_default();
    let (issues, total) = app
        .issue_service()
        .search(
            &b.project,
            &filters,
            b.limit.unwrap_or(50),
            b.offset.unwrap_or(0),
        )
        .await?;
    Ok(Json(json!({ "issues": issues, "total": total })))
}

#[derive(Deserialize)]
struct IssueKeyBody {
    project: String,
    key: String,
}

async fn issues_get(
    State(app): State<SharedApp>,
    Json(b): Json<IssueKeyBody>,
) -> Result<Json<Value>, ApiError> {
    let issue = app.issue_service().get(&b.project, &b.key).await?;
    Ok(Json(json!({ "issue": issue })))
}

async fn issues_history(
    State(app): State<SharedApp>,
    Json(b): Json<IssueKeyBody>,
) -> Result<Json<Value>, ApiError> {
    let history = app.issue_service().history(&b.project, &b.key).await?;
    Ok(Json(json!({ "history": history })))
}

#[derive(Deserialize)]
struct ProjectBody {
    project: String,
}

async fn metadata_get(
    State(app): State<SharedApp>,
    Json(b): Json<ProjectBody>,
) -> Result<Json<Value>, ApiError> {
    let meta = app.issue_service().metadata(&b.project).await?;
    Ok(Json(serde_json::to_value(meta).unwrap_or(Value::Null)))
}

// --- SQL ---

#[derive(Deserialize)]
struct SqlBody {
    project: String,
    sql: String,
    #[serde(default)]
    limit: Option<i64>,
}

async fn sql_execute(
    State(app): State<SharedApp>,
    Json(b): Json<SqlBody>,
) -> Result<Json<Value>, ApiError> {
    let result = app
        .query_service()
        .execute(&b.project, &b.sql, b.limit)
        .await?;
    Ok(Json(json!({ "result": result })))
}

async fn sql_schema(
    State(app): State<SharedApp>,
    Json(b): Json<ProjectBody>,
) -> Result<Json<Value>, ApiError> {
    let tables = app.query_service().schema(&b.project).await?;
    Ok(Json(json!({ "tables": tables })))
}
