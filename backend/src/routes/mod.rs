//! HTTP handlers, grouped by resource. `api_router` wires every `/api` route.

use axum::{
    Json, Router,
    http::StatusCode,
    response::IntoResponse,
    routing::{any, get, post},
};

use crate::{error::AppError, state::AppState};

pub mod auth;
pub mod issues;
pub mod projects;

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        .route("/api/projects", get(projects::list).post(projects::create))
        .route("/api/projects/{id}", get(projects::get))
        .route(
            "/api/projects/{id}/issues",
            get(issues::list).post(issues::create),
        )
        .route(
            "/api/issues/{id}",
            get(issues::get)
                .patch(issues::update)
                .delete(issues::delete),
        )
        // Unknown API paths get a JSON 404 instead of the SPA's index.html.
        .route("/api/{*rest}", any(api_not_found))
}

async fn api_not_found() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({ "error": "not found" })),
    )
}

/// Maximum rows returned by list endpoints. Pagination is a planned follow-up.
pub const LIST_LIMIT: i64 = 500;

pub fn not_found_if_none<T>(value: Option<T>) -> Result<T, AppError> {
    value.ok_or(AppError::NotFound)
}
