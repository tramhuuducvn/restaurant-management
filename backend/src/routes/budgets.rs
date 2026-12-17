//! Monthly budget and the month summary (spent vs. budget, per category, per day).

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::AppError,
    models::{BudgetInput, CategoryTotal, DayTotal},
    state::AppState,
    validation,
};

#[derive(Serialize)]
pub struct Budget {
    pub month: String,
    pub amount_cents: Option<i64>,
}

#[derive(Serialize)]
pub struct Summary {
    pub month: String,
    pub total_spent_cents: i64,
    pub budget_cents: Option<i64>,
    /// Budget minus spending; negative when over budget. `None` if no budget is set.
    pub remaining_cents: Option<i64>,
    pub expense_count: i64,
    /// Spending that has no category (category deleted or never set).
    pub uncategorized_cents: i64,
    pub categories: Vec<CategoryTotal>,
    /// One entry per day that had spending, in date order.
    pub daily: Vec<DayTotal>,
}

#[derive(Deserialize)]
pub struct MonthQuery {
    pub month: String,
}

fn month_string(first_day: NaiveDate) -> String {
    first_day.format("%Y-%m").to_string()
}

pub async fn get_budget(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(month): Path<String>,
) -> Result<Json<Budget>, AppError> {
    let first = validation::month(&month)?;
    let amount: Option<i64> = sqlx::query_scalar(
        "SELECT amount_cents FROM monthly_budgets WHERE user_id = $1 AND month = $2",
    )
    .bind(user_id)
    .bind(first)
    .fetch_optional(&state.db)
    .await?;
    Ok(Json(Budget {
        month: month_string(first),
        amount_cents: amount,
    }))
}

pub async fn set_budget(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(month): Path<String>,
    Json(input): Json<BudgetInput>,
) -> Result<Json<Budget>, AppError> {
    let first = validation::month(&month)?;
    validation::budget(&input)?;
    sqlx::query(
        "INSERT INTO monthly_budgets (user_id, month, amount_cents)
         VALUES ($1, $2, $3)
         ON CONFLICT (user_id, month) DO UPDATE SET amount_cents = EXCLUDED.amount_cents",
    )
    .bind(user_id)
    .bind(first)
    .bind(input.amount_cents)
    .execute(&state.db)
    .await?;
    Ok(Json(Budget {
        month: month_string(first),
        amount_cents: Some(input.amount_cents),
    }))
}

pub async fn delete_budget(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(month): Path<String>,
) -> Result<StatusCode, AppError> {
    let first = validation::month(&month)?;
    sqlx::query("DELETE FROM monthly_budgets WHERE user_id = $1 AND month = $2")
        .bind(user_id)
        .bind(first)
        .execute(&state.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn summary(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Query(q): Query<MonthQuery>,
) -> Result<Json<Summary>, AppError> {
    let start = validation::month(&q.month)?;
    let end = validation::next_month(start);

    let (total_spent_cents, expense_count): (i64, i64) = sqlx::query_as(
        "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT, COUNT(*)::BIGINT
         FROM expenses
         WHERE user_id = $1 AND spent_on >= $2 AND spent_on < $3",
    )
    .bind(user_id)
    .bind(start)
    .bind(end)
    .fetch_one(&state.db)
    .await?;

    let budget_cents: Option<i64> = sqlx::query_scalar(
        "SELECT amount_cents FROM monthly_budgets WHERE user_id = $1 AND month = $2",
    )
    .bind(user_id)
    .bind(start)
    .fetch_optional(&state.db)
    .await?;

    // Every category is listed, even with no spending, so limits are visible.
    let categories: Vec<CategoryTotal> = sqlx::query_as(
        "SELECT c.id AS category_id, c.name,
                COALESCE(SUM(e.amount_cents), 0)::BIGINT AS spent_cents,
                c.monthly_limit_cents AS limit_cents
         FROM categories c
         LEFT JOIN expenses e
           ON e.category_id = c.id AND e.spent_on >= $2 AND e.spent_on < $3
         WHERE c.user_id = $1
         GROUP BY c.id, c.name, c.monthly_limit_cents
         ORDER BY spent_cents DESC, c.name",
    )
    .bind(user_id)
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    let daily: Vec<DayTotal> = sqlx::query_as(
        "SELECT spent_on AS date, SUM(amount_cents)::BIGINT AS spent_cents
         FROM expenses
         WHERE user_id = $1 AND spent_on >= $2 AND spent_on < $3
         GROUP BY spent_on
         ORDER BY spent_on",
    )
    .bind(user_id)
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    let categorized: i64 = categories.iter().map(|c| c.spent_cents).sum();
    Ok(Json(Summary {
        month: month_string(start),
        total_spent_cents,
        budget_cents,
        remaining_cents: budget_cents.map(|b| b - total_spent_cents),
        expense_count,
        uncategorized_cents: total_spent_cents - categorized,
        categories,
        daily,
    }))
}
