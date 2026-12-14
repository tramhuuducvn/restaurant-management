use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use uuid::Uuid;

use super::{LIST_LIMIT, not_found_if_none};
use crate::{
    auth::AuthUser,
    error::AppError,
    models::{Issue, IssueRow, Priority, Status},
    state::AppState,
    validation,
};

// Queries are literal strings with bind parameters (sqlx rejects dynamic SQL).
const SELECT_ISSUE_BY_ID: &str = "
    SELECT i.id, i.project_id, p.key AS project_key, i.number, i.title,
           i.description, i.status, i.priority, i.reporter_id,
           i.created_at, i.updated_at
    FROM issues i
    JOIN projects p ON p.id = i.project_id
    WHERE i.id = $1";

const SELECT_ISSUES_FOR_PROJECT: &str = "
    SELECT i.id, i.project_id, p.key AS project_key, i.number, i.title,
           i.description, i.status, i.priority, i.reporter_id,
           i.created_at, i.updated_at
    FROM issues i
    JOIN projects p ON p.id = i.project_id
    WHERE i.project_id = $1
      AND ($2::text IS NULL OR i.status = $2)
      AND ($3::text IS NULL OR i.priority = $3)
    ORDER BY i.number
    LIMIT $4";

#[derive(Deserialize)]
pub struct ListFilter {
    pub status: Option<Status>,
    pub priority: Option<Priority>,
}

#[derive(Deserialize)]
pub struct CreateIssueRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_status")]
    pub status: Status,
    #[serde(default = "default_priority")]
    pub priority: Priority,
}

#[derive(Deserialize)]
pub struct UpdateIssueRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<Status>,
    pub priority: Option<Priority>,
}

fn default_status() -> Status {
    Status::Todo
}

fn default_priority() -> Priority {
    Priority::Medium
}

async fn fetch_issue(db: &sqlx::PgPool, id: Uuid) -> Result<Issue, AppError> {
    let row: Option<IssueRow> = sqlx::query_as(SELECT_ISSUE_BY_ID)
        .bind(id)
        .fetch_optional(db)
        .await?;
    not_found_if_none(row)?.try_into()
}

pub async fn list(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
    Query(filter): Query<ListFilter>,
) -> Result<Json<Vec<Issue>>, AppError> {
    let rows: Vec<IssueRow> = sqlx::query_as(SELECT_ISSUES_FOR_PROJECT)
        .bind(project_id)
        .bind(filter.status.map(Status::as_str))
        .bind(filter.priority.map(Priority::as_str))
        .bind(LIST_LIMIT)
        .fetch_all(&state.db)
        .await?;

    let issues = rows
        .into_iter()
        .map(Issue::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(issues))
}

pub async fn create(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
    Json(req): Json<CreateIssueRequest>,
) -> Result<(StatusCode, Json<Issue>), AppError> {
    let title = validation::issue_title(&req.title)?;
    let description = validation::issue_description(&req.description)?;

    let mut tx = state.db.begin().await?;

    // Allocate the next issue number atomically; the row lock serialises
    // concurrent creators within the same project.
    let allocated: Option<(i32,)> = sqlx::query_as(
        "UPDATE projects
         SET next_issue_number = next_issue_number + 1
         WHERE id = $1
         RETURNING next_issue_number - 1",
    )
    .bind(project_id)
    .fetch_optional(&mut *tx)
    .await?;
    let (number,) = not_found_if_none(allocated)?;

    let issue_id: Uuid = sqlx::query_scalar(
        "INSERT INTO issues (project_id, number, title, description, status, priority, reporter_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(project_id)
    .bind(number)
    .bind(&title)
    .bind(&description)
    .bind(req.status.as_str())
    .bind(req.priority.as_str())
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    let issue = fetch_issue(&state.db, issue_id).await?;
    Ok((StatusCode::CREATED, Json(issue)))
}

pub async fn get(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Issue>, AppError> {
    Ok(Json(fetch_issue(&state.db, id).await?))
}

pub async fn update(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateIssueRequest>,
) -> Result<Json<Issue>, AppError> {
    let title = req
        .title
        .as_deref()
        .map(validation::issue_title)
        .transpose()?;
    let description = req
        .description
        .as_deref()
        .map(validation::issue_description)
        .transpose()?;

    let result = sqlx::query(
        "UPDATE issues SET
            title       = COALESCE($2, title),
            description = COALESCE($3, description),
            status      = COALESCE($4, status),
            priority    = COALESCE($5, priority),
            updated_at  = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(title)
    .bind(description)
    .bind(req.status.map(Status::as_str))
    .bind(req.priority.map(Priority::as_str))
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(fetch_issue(&state.db, id).await?))
}

pub async fn delete(
    _user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM issues WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
