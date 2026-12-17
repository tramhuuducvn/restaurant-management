use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::{AuthUser, hash_password, issue_token, verify_password},
    error::{AppError, is_unique_violation},
    models::User,
    state::AppState,
    validation,
};

const DEFAULT_CATEGORIES: &[&str] = &[
    "Food",
    "Transport",
    "Housing",
    "Bills",
    "Shopping",
    "Health",
    "Entertainment",
    "Other",
];

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub display_name: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(sqlx::FromRow)]
struct StoredUser {
    id: Uuid,
    email: String,
    display_name: String,
    created_at: chrono::DateTime<chrono::Utc>,
    password_hash: String,
}

impl From<StoredUser> for User {
    fn from(u: StoredUser) -> Self {
        Self {
            id: u.id,
            email: u.email,
            display_name: u.display_name,
            created_at: u.created_at,
        }
    }
}

/// Runs Argon2 on a blocking thread so it doesn't stall the async runtime.
async fn hash_password_blocking(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(AppError::internal)?
}

async fn verify_password_blocking(password: String, stored_hash: String) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || verify_password(&password, &stored_hash))
        .await
        .map_err(AppError::internal)
}

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let email = validation::normalize_email(&req.email)?;
    let display_name = validation::display_name(&req.display_name)?;
    validation::password(&req.password)?;

    let hash = hash_password_blocking(req.password).await?;

    let mut tx = state.db.begin().await?;
    let stored: StoredUser = sqlx::query_as(
        "INSERT INTO users (email, display_name, password_hash)
         VALUES ($1, $2, $3)
         RETURNING id, email, display_name, created_at, password_hash",
    )
    .bind(&email)
    .bind(&display_name)
    .bind(&hash)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        if is_unique_violation(&e) {
            AppError::Conflict("email is already registered".into())
        } else {
            AppError::Database(e)
        }
    })?;

    // New users start with a usable set of categories; they can rename or delete them.
    sqlx::query(
        "INSERT INTO categories (user_id, name)
         SELECT $1, name FROM UNNEST($2::text[]) AS name",
    )
    .bind(stored.id)
    .bind(DEFAULT_CATEGORIES)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    let token = issue_token(&state.keys, stored.id)?;
    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            token,
            user: stored.into(),
        }),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    // Same error for unknown email and wrong password, to avoid account enumeration.
    let invalid = || AppError::Unauthorized;

    let email = req.email.trim().to_ascii_lowercase();
    let stored: Option<StoredUser> = sqlx::query_as(
        "SELECT id, email, display_name, created_at, password_hash FROM users WHERE email = $1",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await?;

    let stored = stored.ok_or_else(invalid)?;
    if !verify_password_blocking(req.password, stored.password_hash.clone()).await? {
        return Err(invalid());
    }

    let token = issue_token(&state.keys, stored.id)?;
    Ok(Json(AuthResponse {
        token,
        user: stored.into(),
    }))
}

pub async fn me(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<User>, AppError> {
    let user: Option<User> =
        sqlx::query_as("SELECT id, email, display_name, created_at FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;
    Ok(Json(super::not_found_if_none(user)?))
}
