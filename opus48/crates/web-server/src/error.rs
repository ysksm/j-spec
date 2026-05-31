//! HTTP error envelope mapping `gjrs_core::Error` → `{ error: { code, message } }` (docs/50).

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

pub struct ApiError(pub gjrs_core::Error);

impl From<gjrs_core::Error> for ApiError {
    fn from(e: gjrs_core::Error) -> Self {
        ApiError(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            gjrs_core::Error::NotFound => StatusCode::NOT_FOUND,
            gjrs_core::Error::Validation(_) | gjrs_core::Error::Config(_) => {
                StatusCode::BAD_REQUEST
            }
            gjrs_core::Error::Jira { .. } => StatusCode::BAD_GATEWAY,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = json!({
            "error": { "code": self.0.code(), "message": self.0.to_string() }
        });
        (status, Json(body)).into_response()
    }
}
