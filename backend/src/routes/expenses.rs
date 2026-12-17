use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::NaiveDate;
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    currency,
    error::AppError,
    models::{Expense, ExpenseInput},
    state::AppState,
    validation,
};

/// Query parameters shared by the list and export endpoints. All optional.
#[derive(Debug, Deserialize)]
pub struct ExpenseFilter {
    pub from: Option<String>,
    pub to: Option<String>,
    pub category_id: Option<Uuid>,
    /// Restrict to one currency code, e.g. `VND`.
    pub currency: Option<String>,
    /// Case-insensitive substring match on merchant or note.
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Validated filter values, ready to bind.
struct Filter {
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    category_id: Option<Uuid>,
    currency: Option<String>,
    q: Option<String>,
}

impl ExpenseFilter {
    fn validate(&self) -> Result<Filter, AppError> {
        let q = self
            .q
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| {
                if s.chars().count() > 100 {
                    Err(AppError::bad_request("q must be at most 100 characters"))
                } else {
                    Ok(s.to_string())
                }
            })
            .transpose()?;
        let currency = self
            .currency
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(currency::normalize)
            .transpose()?;
        Ok(Filter {
            from: validation::optional_date(self.from.as_deref())?,
            to: validation::optional_date(self.to.as_deref())?,
            category_id: self.category_id,
            currency,
            q,
        })
    }
}

/// Escapes LIKE wildcards so user input is matched literally.
fn like_pattern(q: &str) -> String {
    let escaped = q
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

pub async fn list(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<ExpenseFilter>,
) -> Result<Json<Vec<Expense>>, AppError> {
    let f = filter.validate()?;
    let limit = validation::list_limit(filter.limit)?;
    let offset = filter.offset.unwrap_or(0).max(0);
    let pattern = f.q.as_deref().map(like_pattern);

    let rows: Vec<Expense> = sqlx::query_as(
        "SELECT e.id, e.amount_cents, e.currency, e.spent_on, e.merchant, e.note,
                e.category_id, c.name AS category_name, e.created_at
         FROM expenses e
         LEFT JOIN categories c ON c.id = e.category_id
         WHERE e.user_id = $1
           AND ($2::date IS NULL OR e.spent_on >= $2)
           AND ($3::date IS NULL OR e.spent_on <= $3)
           AND ($4::uuid IS NULL OR e.category_id = $4)
           AND ($5::text IS NULL OR e.merchant ILIKE $5 OR e.note ILIKE $5)
           AND ($6::text IS NULL OR e.currency = $6)
         ORDER BY e.spent_on DESC, e.created_at DESC
         LIMIT $7 OFFSET $8",
    )
    .bind(user_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.category_id)
    .bind(pattern)
    .bind(f.currency)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

/// Confirms that a referenced category exists and belongs to the caller.
async fn ensure_owned_category(
    state: &AppState,
    user_id: Uuid,
    category_id: Option<Uuid>,
) -> Result<(), AppError> {
    let Some(id) = category_id else {
        return Ok(());
    };
    let owned: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM categories WHERE id = $1 AND user_id = $2)",
    )
    .bind(id)
    .bind(user_id)
    .fetch_one(&state.db)
    .await?;
    if owned {
        Ok(())
    } else {
        Err(AppError::bad_request("unknown category"))
    }
}

/// Re-reads an expense with its category name, for the response body.
async fn fetch_expense(state: &AppState, user_id: Uuid, id: Uuid) -> Result<Expense, AppError> {
    let row: Option<Expense> = sqlx::query_as(
        "SELECT e.id, e.amount_cents, e.currency, e.spent_on, e.merchant, e.note,
                e.category_id, c.name AS category_name, e.created_at
         FROM expenses e
         LEFT JOIN categories c ON c.id = e.category_id
         WHERE e.id = $1 AND e.user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?;
    super::not_found_if_none(row)
}

pub async fn create(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<ExpenseInput>,
) -> Result<(StatusCode, Json<Expense>), AppError> {
    let (currency, merchant, note) = validation::expense(&input, validation::today())?;
    ensure_owned_category(&state, user_id, input.category_id).await?;

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO expenses (user_id, category_id, amount_cents, currency, spent_on, merchant, note)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(user_id)
    .bind(input.category_id)
    .bind(input.amount_cents)
    .bind(&currency)
    .bind(input.spent_on)
    .bind(&merchant)
    .bind(&note)
    .fetch_one(&state.db)
    .await?;
    let expense = fetch_expense(&state, user_id, id).await?;
    Ok((StatusCode::CREATED, Json(expense)))
}

/// Full replacement of an expense (PUT semantics).
pub async fn update(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ExpenseInput>,
) -> Result<Json<Expense>, AppError> {
    let (currency, merchant, note) = validation::expense(&input, validation::today())?;
    ensure_owned_category(&state, user_id, input.category_id).await?;

    let result = sqlx::query(
        "UPDATE expenses
         SET category_id = $3, amount_cents = $4, currency = $5, spent_on = $6,
             merchant = $7, note = $8, updated_at = now()
         WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .bind(input.category_id)
    .bind(input.amount_cents)
    .bind(&currency)
    .bind(input.spent_on)
    .bind(&merchant)
    .bind(&note)
    .execute(&state.db)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(fetch_expense(&state, user_id, id).await?))
}

pub async fn delete(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM expenses WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Quotes a CSV field and neutralises spreadsheet formula injection.
fn csv_field(raw: &str) -> String {
    let needs_guard = raw.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let body = if needs_guard {
        format!("'{raw}")
    } else {
        raw.to_string()
    };
    if body.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", body.replace('"', "\"\""))
    } else {
        body
    }
}

/// Downloads the filtered expenses as CSV (no pagination).
pub async fn export_csv(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<ExpenseFilter>,
) -> Result<Response, AppError> {
    let f = filter.validate()?;
    let pattern = f.q.as_deref().map(like_pattern);
    let rows: Vec<Expense> = sqlx::query_as(
        "SELECT e.id, e.amount_cents, e.currency, e.spent_on, e.merchant, e.note,
                e.category_id, c.name AS category_name, e.created_at
         FROM expenses e
         LEFT JOIN categories c ON c.id = e.category_id
         WHERE e.user_id = $1
           AND ($2::date IS NULL OR e.spent_on >= $2)
           AND ($3::date IS NULL OR e.spent_on <= $3)
           AND ($4::uuid IS NULL OR e.category_id = $4)
           AND ($5::text IS NULL OR e.merchant ILIKE $5 OR e.note ILIKE $5)
           AND ($6::text IS NULL OR e.currency = $6)
         ORDER BY e.spent_on, e.created_at",
    )
    .bind(user_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.category_id)
    .bind(pattern)
    .bind(f.currency)
    .fetch_all(&state.db)
    .await?;

    let mut out = String::from("date,currency,amount,category,merchant,note\n");
    for e in rows {
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            e.spent_on,
            e.currency,
            currency::format_minor(e.amount_cents, &e.currency),
            csv_field(e.category_name.as_deref().unwrap_or("")),
            csv_field(&e.merchant),
            csv_field(&e.note),
        ));
    }

    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"expenses.csv\""),
            ),
        ],
        out,
    )
        .into_response())
}
