use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    error::{AppError, is_unique_violation},
    models::{Category, CategoryInput},
    state::AppState,
    validation,
};

fn duplicate_name() -> AppError {
    AppError::Conflict("a category with that name already exists".into())
}

pub async fn list(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Category>>, AppError> {
    let rows: Vec<Category> = sqlx::query_as(
        "SELECT id, name, monthly_limit_cents, limit_currency FROM categories
         WHERE user_id = $1 ORDER BY name",
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

pub async fn create(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CategoryInput>,
) -> Result<(StatusCode, Json<Category>), AppError> {
    let (name, limit_currency) = validation::category(&input)?;
    let row: Category = sqlx::query_as(
        "INSERT INTO categories (user_id, name, monthly_limit_cents, limit_currency)
         VALUES ($1, $2, $3, $4)
         RETURNING id, name, monthly_limit_cents, limit_currency",
    )
    .bind(user_id)
    .bind(&name)
    .bind(input.monthly_limit_cents)
    .bind(&limit_currency)
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        if is_unique_violation(&e) {
            duplicate_name()
        } else {
            AppError::Database(e)
        }
    })?;
    Ok((StatusCode::CREATED, Json(row)))
}

/// Full replacement of a category's name and monthly limit.
pub async fn update(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<CategoryInput>,
) -> Result<Json<Category>, AppError> {
    let (name, limit_currency) = validation::category(&input)?;
    let row: Option<Category> = sqlx::query_as(
        "UPDATE categories SET name = $3, monthly_limit_cents = $4, limit_currency = $5
         WHERE id = $1 AND user_id = $2
         RETURNING id, name, monthly_limit_cents, limit_currency",
    )
    .bind(id)
    .bind(user_id)
    .bind(&name)
    .bind(input.monthly_limit_cents)
    .bind(&limit_currency)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        if is_unique_violation(&e) {
            duplicate_name()
        } else {
            AppError::Database(e)
        }
    })?;
    Ok(Json(super::not_found_if_none(row)?))
}

/// Deletes a category. Its expenses are kept and become uncategorized.
pub async fn delete(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM categories WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
