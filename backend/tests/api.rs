//! End-to-end API tests. Requires a PostgreSQL server reachable via DATABASE_URL;
//! each test gets its own freshly-migrated database from `sqlx::test`.

use std::{path::Path, sync::Arc};

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use jira_clone_backend::{app, auth::JwtKeys, state::AppState};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

fn test_app(pool: PgPool) -> Router {
    let keys = Arc::new(JwtKeys::new("test-secret-that-is-at-least-32-characters").unwrap());
    app(AppState { db: pool, keys }, Path::new("/nonexistent-static-dir"))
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
    assert_eq!(status, StatusCode::CREATED);
    body["token"].as_str().unwrap().to_string()
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_flow(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "Alice@Example.com").await;

    // Email is normalised, so a duplicate with different casing conflicts.
    let (status, _) = send(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({"email": "alice@example.com", "display_name": "A", "password": "correct horse battery"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _) = send(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({"email": "alice@example.com", "password": "wrong password here"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body) = send(&app, "GET", "/api/auth/me", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["email"], "alice@example.com");
    assert!(body.get("password_hash").is_none());

    let (status, _) = send(&app, "GET", "/api/auth/me", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn project_and_issue_flow(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "bob@example.com").await;

    let (status, project) = send(
        &app,
        "POST",
        "/api/projects",
        Some(&token),
        Some(json!({"key": "DEMO", "name": "Demo"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let project_id = project["id"].as_str().unwrap().to_string();

    let (status, _) = send(
        &app,
        "POST",
        "/api/projects",
        Some(&token),
        Some(json!({"key": "DEMO", "name": "Again"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let issues_uri = format!("/api/projects/{project_id}/issues");
    let (status, first) = send(
        &app,
        "POST",
        &issues_uri,
        Some(&token),
        Some(json!({"title": "First"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(first["key"], "DEMO-1");
    assert_eq!(first["status"], "todo");
    assert_eq!(first["priority"], "medium");

    let (_, second) = send(
        &app,
        "POST",
        &issues_uri,
        Some(&token),
        Some(json!({"title": "Second", "status": "in_progress", "priority": "high"})),
    )
    .await;
    assert_eq!(second["key"], "DEMO-2");

    let issue_id = second["id"].as_str().unwrap();
    let (status, moved) = send(
        &app,
        "PATCH",
        &format!("/api/issues/{issue_id}"),
        Some(&token),
        Some(json!({"status": "done"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(moved["status"], "done");
    assert_eq!(moved["title"], "Second", "untouched fields are preserved");

    let (_, filtered) = send(
        &app,
        "GET",
        &format!("{issues_uri}?status=todo"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(filtered.as_array().unwrap().len(), 1);
    assert_eq!(filtered[0]["key"], "DEMO-1");

    let (status, _) = send(&app, "DELETE", &format!("/api/issues/{issue_id}"), Some(&token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&app, "GET", &format!("/api/issues/{issue_id}"), Some(&token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn rejects_invalid_input(pool: PgPool) {
    let app = test_app(pool);
    let token = register(&app, "carol@example.com").await;

    let (status, body) = send(
        &app,
        "POST",
        "/api/projects",
        Some(&token),
        Some(json!({"key": "bad key", "name": "X"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("project key"));

    let (status, body) = send(&app, "GET", "/api/does-not-exist", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not found");
}
