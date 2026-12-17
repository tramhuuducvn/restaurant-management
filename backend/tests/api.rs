//! End-to-end API tests. Requires a PostgreSQL server reachable via DATABASE_URL;
//! each test gets its own freshly-migrated database from `sqlx::test`.

use std::{path::Path, sync::Arc};

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use expense_tracker_backend::{app, auth::JwtKeys, state::AppState};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

fn test_app(pool: PgPool) -> Router {
    let keys = Arc::new(JwtKeys::new("test-secret-that-is-at-least-32-characters").unwrap());
    app(
        AppState { db: pool, keys },
        Path::new("/nonexistent-static-dir"),
    )
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let body = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

async fn register(app: &Router, email: &str) -> String {
    let (status, body) = send(
        app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({
            "email": email,
            "display_name": "Test User",
            "password": "correct horse battery",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register failed: {body}");
    body["token"].as_str().unwrap().to_string()
}

async fn category_id(app: &Router, token: &str, name: &str) -> String {
    let (_, cats) = send(app, "GET", "/api/categories", Some(token), None).await;
    cats.as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("category {name} not seeded"))["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[sqlx::test(migrations = "./migrations")]
async fn new_user_gets_default_categories(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "a@example.com").await;
    let (status, cats) = send(&app, "GET", "/api/categories", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(cats.as_array().unwrap().len() >= 5);
}

#[sqlx::test(migrations = "./migrations")]
async fn expense_crud_and_validation(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "b@example.com").await;
    let food = category_id(&app, &token, "Food").await;

    let (status, created) = send(
        &app,
        "POST",
        "/api/expenses",
        Some(&token),
        Some(json!({
            "amount_cents": 1250,
            "spent_on": "2026-03-04",
            "category_id": food,
            "merchant": "Corner Cafe",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["category_name"], "Food");
    let id = created["id"].as_str().unwrap().to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/expenses",
        Some(&token),
        Some(json!({ "amount_cents": 0, "spent_on": "2026-03-04" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, updated) = send(
        &app,
        "PUT",
        &format!("/api/expenses/{id}"),
        Some(&token),
        Some(json!({ "amount_cents": 999, "spent_on": "2026-03-05", "merchant": "Bakery" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["amount_cents"], 999);
    assert!(updated["category_id"].is_null());

    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/expenses/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, list) = send(&app, "GET", "/api/expenses", Some(&token), None).await;
    assert_eq!(list.as_array().unwrap().len(), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn other_users_cannot_see_or_touch_expenses(pool: PgPool) {
    let app = test_app(pool);
    let alice = register(&app, "alice@example.com").await;
    let bob = register(&app, "bob@example.com").await;

    let (_, created) = send(
        &app,
        "POST",
        "/api/expenses",
        Some(&alice),
        Some(json!({ "amount_cents": 500, "spent_on": "2026-03-04" })),
    )
    .await;
    let id = created["id"].as_str().unwrap();

    let (_, bob_list) = send(&app, "GET", "/api/expenses", Some(&bob), None).await;
    assert_eq!(bob_list.as_array().unwrap().len(), 0);
    let (status, _) = send(
        &app,
        "DELETE",
        &format!("/api/expenses/{id}"),
        Some(&bob),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn summary_reports_budget_and_category_totals(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "c@example.com").await;
    let food = category_id(&app, &token, "Food").await;
    let transport = category_id(&app, &token, "Transport").await;

    for (amount, day, cat) in [
        (3000, "2026-03-01", &food),
        (1500, "2026-03-01", &transport),
        (2000, "2026-03-31", &food),
        (9999, "2026-04-01", &food), // next month: must not count
    ] {
        let (status, body) = send(
            &app,
            "POST",
            "/api/expenses",
            Some(&token),
            Some(json!({ "amount_cents": amount, "spent_on": day, "category_id": cat })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    let (status, _) = send(
        &app,
        "PUT",
        "/api/budgets/2026-03/USD",
        Some(&token),
        Some(json!({ "amount_cents": 10000 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, s) = send(
        &app,
        "GET",
        "/api/summary?month=2026-03",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{s}");
    let usd = &s["currencies"][0];
    assert_eq!(usd["currency"], "USD");
    assert_eq!(usd["total_spent_cents"], 6500);
    assert_eq!(usd["expense_count"], 3);
    assert_eq!(usd["budget_cents"], 10000);
    assert_eq!(usd["remaining_cents"], 3500);
    assert_eq!(usd["uncategorized_cents"], 0);
    assert_eq!(usd["daily"].as_array().unwrap().len(), 2);
    assert_eq!(usd["categories"][0]["name"], "Food");
    assert_eq!(usd["categories"][0]["spent_cents"], 5000);
}

#[sqlx::test(migrations = "./migrations")]
async fn expense_list_search_is_literal(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "d@example.com").await;
    for merchant in ["100% Organic", "Plain Shop"] {
        send(
            &app,
            "POST",
            "/api/expenses",
            Some(&token),
            Some(json!({ "amount_cents": 100, "spent_on": "2026-03-04", "merchant": merchant })),
        )
        .await;
    }
    let (_, hits) = send(&app, "GET", "/api/expenses?q=%25", Some(&token), None).await;
    assert_eq!(hits.as_array().unwrap().len(), 1);
    assert_eq!(hits[0]["merchant"], "100% Organic");
}

#[sqlx::test(migrations = "./migrations")]
async fn csv_export_has_header_and_rows(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "e@example.com").await;
    send(
        &app,
        "POST",
        "/api/expenses",
        Some(&token),
        Some(json!({ "amount_cents": 1205, "spent_on": "2026-03-04", "merchant": "A, B" })),
    )
    .await;
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/expenses/export.csv")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    assert!(text.starts_with("date,currency,amount,category,merchant,note\n"));
    assert!(text.contains("2026-03-04,USD,12.05,,\"A, B\","));
}

#[sqlx::test(migrations = "./migrations")]
async fn protected_routes_require_token(pool: PgPool) {
    let app = test_app(pool);
    let (status, _) = send(&app, "GET", "/api/summary?month=2026-03", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn currencies_are_separate_blocks(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "f@example.com").await;
    let food = category_id(&app, &token, "Food").await;

    // 150,000 VND (0 decimals) and 12.50 USD (2 decimals) in the same month.
    for body in [
        json!({ "amount_cents": 150000, "currency": "VND", "spent_on": "2026-03-02", "category_id": food }),
        json!({ "amount_cents": 1250, "currency": "USD", "spent_on": "2026-03-03" }),
    ] {
        let (status, created) = send(&app, "POST", "/api/expenses", Some(&token), Some(body)).await;
        assert_eq!(status, StatusCode::CREATED, "{created}");
    }
    let (status, _) = send(
        &app,
        "PUT",
        "/api/budgets/2026-03/VND",
        Some(&token),
        Some(json!({ "amount_cents": 5000000 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, s) = send(
        &app,
        "GET",
        "/api/summary?month=2026-03",
        Some(&token),
        None,
    )
    .await;
    let blocks = s["currencies"].as_array().unwrap();
    assert_eq!(blocks.len(), 2);
    let vnd = blocks.iter().find(|b| b["currency"] == "VND").unwrap();
    let usd = blocks.iter().find(|b| b["currency"] == "USD").unwrap();
    assert_eq!(vnd["total_spent_cents"], 150000);
    assert_eq!(vnd["budget_cents"], 5000000);
    assert_eq!(usd["total_spent_cents"], 1250);
    assert!(usd["budget_cents"].is_null());
    // The Food limit is unset here, so no currency block shows a limit.
    assert_eq!(vnd["categories"][0]["spent_cents"], 150000);

    // Filtering by currency returns only that currency's expenses.
    let (_, only_usd) = send(
        &app,
        "GET",
        "/api/expenses?currency=USD",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(only_usd.as_array().unwrap().len(), 1);
    assert_eq!(only_usd[0]["currency"], "USD");

    // Unsupported currencies are rejected.
    let (status, _) = send(
        &app,
        "POST",
        "/api/expenses",
        Some(&token),
        Some(json!({ "amount_cents": 100, "currency": "XYZ", "spent_on": "2026-03-04" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "./migrations")]
async fn ledger_tracks_lent_money_and_settlements(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "ledger@example.com").await;

    // Friend borrowed 500,000 VND.
    let (status, entry) = send(
        &app,
        "POST",
        "/api/ledger",
        Some(&token),
        Some(json!({
            "kind": "lent", "counterparty": "Minh", "currency": "VND",
            "amount_cents": 500000, "entry_date": "2026-03-01", "note": "lunch loan"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{entry}");
    assert_eq!(entry["outstanding_cents"], 500000);
    let id = entry["id"].as_str().unwrap().to_string();

    // Partial repayment.
    let (status, settlement) = send(
        &app,
        "POST",
        &format!("/api/ledger/{id}/settlements"),
        Some(&token),
        Some(json!({ "amount_cents": 200000, "settled_on": "2026-03-10" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{settlement}");

    // Overpaying is refused.
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/ledger/{id}/settlements"),
        Some(&token),
        Some(json!({ "amount_cents": 400000, "settled_on": "2026-03-11" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (_, open) = send(&app, "GET", "/api/ledger?status=open", Some(&token), None).await;
    assert_eq!(open[0]["outstanding_cents"], 300000);
    assert_eq!(open[0]["settlements"].as_array().unwrap().len(), 1);

    // Repaying the rest settles it.
    let (status, _) = send(
        &app,
        "POST",
        &format!("/api/ledger/{id}/settlements"),
        Some(&token),
        Some(json!({ "amount_cents": 300000, "settled_on": "2026-03-12" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, settled) = send(
        &app,
        "GET",
        "/api/ledger?status=settled",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(settled.as_array().unwrap().len(), 1);
    let (_, open) = send(&app, "GET", "/api/ledger?status=open", Some(&token), None).await;
    assert_eq!(open.as_array().unwrap().len(), 0);

    // Ledger money never shows up as spending.
    let (_, summary) = send(
        &app,
        "GET",
        "/api/summary?month=2026-03",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(summary["currencies"].as_array().unwrap().len(), 0);
}
