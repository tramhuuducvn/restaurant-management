//! HTTP handlers, grouped by resource. `api_router` wires every `/api` route.

use axum::{
    Json, Router,
    http::StatusCode,
    response::IntoResponse,
    routing::{any, get, post},
};

use crate::{error::AppError, state::AppState};

pub mod auth;
pub mod budgets;
pub mod categories;
pub mod expenses;
pub mod ledger;

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        .route(
            "/api/categories",
            get(categories::list).post(categories::create),
        )
        .route(
            "/api/categories/{id}",
            axum::routing::put(categories::update).delete(categories::delete),
        )
        .route("/api/expenses", get(expenses::list).post(expenses::create))
        .route("/api/expenses/export.csv", get(expenses::export_csv))
        .route(
            "/api/expenses/{id}",
            axum::routing::put(expenses::update).delete(expenses::delete),
        )
        .route("/api/budgets/{month}", get(budgets::list_budgets))
        .route(
            "/api/budgets/{month}/{currency}",
            axum::routing::put(budgets::set_budget).delete(budgets::delete_budget),
        )
        .route("/api/summary", get(budgets::summary))
        .route("/api/ledger", get(ledger::list).post(ledger::create))
        .route(
            "/api/ledger/{id}",
            axum::routing::put(ledger::update).delete(ledger::delete),
        )
        .route("/api/ledger/{id}/settlements", post(ledger::add_settlement))
        .route(
            "/api/ledger/{id}/settlements/{settlement_id}",
            axum::routing::delete(ledger::delete_settlement),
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

pub fn not_found_if_none<T>(value: Option<T>) -> Result<T, AppError> {
    value.ok_or(AppError::NotFound)
}
