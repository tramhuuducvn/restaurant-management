use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use uuid::Uuid;

use super::{LIST_LIMIT, not_found_if_none};
use crate::{
    auth::AuthUser,
    error::{AppError, is_unique_violation},
    models::Project,
    state::AppState,
    validation,
};

#[derive(Deserialize)]
pub struct CreateProjectRequest {
    pub key: String,
    pub name: String,
}

pub async fn list(
    _user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Project>>, AppError> {
    let projects = sqlx::query_as::<_, Project>(
        "SELECT id, key, name, created_at FROM projects ORDER BY key LIMIT $1",
    )
    .bind(LIST_LIMIT)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(projects))
}

pub async fn create(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<CreateProjectRequest>,
) -> Result<(StatusCode, Json<Project>), AppError> {
    let key = validation::project_key(&req.key)?;
    let name = validation::project_name(&req.name)?;

    let project = sqlx::query_as::<_, Project>(
        "INSERT INTO projects (key, name, created_by)
         VALUES ($1, $2, $3)
         RETURNING id, key, name, created_at",
    )
    .bind(&key)
    .bind(&name)
    .bind(user_id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        if is_unique_violation(&e) {
            AppError::Conflict(format!("project key {key} is already in use"))
        } else {
            AppError::Database(e)
        }
    })?;

    Ok((StatusCode::CREATED, Json(project)))
}

pub async fn get(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Project>, AppError> {
    let project = sqlx::query_as::<_, Project>(
        "SELECT id, key, name, created_at FROM projects WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?;
    Ok(Json(not_found_if_none(project)?))
}
