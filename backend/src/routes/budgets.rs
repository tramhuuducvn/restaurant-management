//! Monthly budgets (one per currency) and the month summary, grouped by currency.
//! Amounts are never converted between currencies.

use std::collections::{BTreeSet, HashMap};

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    currency,
    error::AppError,
    models::{BudgetInput, CategoryTotal, DayTotal},
    state::AppState,
    validation,
};

#[derive(Serialize)]
pub struct Budget {
    pub month: String,
    pub currency: String,
    pub amount_cents: i64,
}

/// Everything about one currency in one month.
#[derive(Serialize)]
pub struct CurrencySummary {
    pub currency: String,
    pub total_spent_cents: i64,
    pub budget_cents: Option<i64>,
    /// Budget minus spending; negative when over budget. `None` if no budget is set.
    pub remaining_cents: Option<i64>,
    pub expense_count: i64,
    /// Spending in this currency that has no category.
    pub uncategorized_cents: i64,
    pub categories: Vec<CategoryTotal>,
    /// One entry per day that had spending, in date order.
    pub daily: Vec<DayTotal>,
}

#[derive(Serialize)]
pub struct Summary {
    pub month: String,
    /// One block per currency with spending or a budget this month. Sorted by currency code.
    pub currencies: Vec<CurrencySummary>,
}

#[derive(Deserialize)]
pub struct MonthQuery {
    pub month: String,
}

fn month_string(first_day: NaiveDate) -> String {
    first_day.format("%Y-%m").to_string()
}

/// All budgets set for a month, one entry per currency.
pub async fn list_budgets(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(month): Path<String>,
) -> Result<Json<Vec<Budget>>, AppError> {
    let first = validation::month(&month)?;
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT currency::TEXT, amount_cents FROM monthly_budgets
         WHERE user_id = $1 AND month = $2 ORDER BY currency",
    )
    .bind(user_id)
    .bind(first)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|(currency, amount_cents)| Budget {
                month: month_string(first),
                currency,
                amount_cents,
            })
            .collect(),
    ))
}

pub async fn set_budget(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path((month, currency_raw)): Path<(String, String)>,
    Json(input): Json<BudgetInput>,
) -> Result<Json<Budget>, AppError> {
    let first = validation::month(&month)?;
    let code = currency::normalize(&currency_raw)?;
    validation::budget(&input)?;
    sqlx::query(
        "INSERT INTO monthly_budgets (user_id, month, currency, amount_cents)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (user_id, month, currency)
         DO UPDATE SET amount_cents = EXCLUDED.amount_cents",
    )
    .bind(user_id)
    .bind(first)
    .bind(&code)
    .bind(input.amount_cents)
    .execute(&state.db)
    .await?;
    Ok(Json(Budget {
        month: month_string(first),
        currency: code,
        amount_cents: input.amount_cents,
    }))
}

pub async fn delete_budget(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path((month, currency_raw)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let first = validation::month(&month)?;
    let code = currency::normalize(&currency_raw)?;
    sqlx::query("DELETE FROM monthly_budgets WHERE user_id = $1 AND month = $2 AND currency = $3")
        .bind(user_id)
        .bind(first)
        .bind(&code)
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

    // Spending totals per currency.
    let totals: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT currency::TEXT, COALESCE(SUM(amount_cents), 0)::BIGINT, COUNT(*)::BIGINT
         FROM expenses
         WHERE user_id = $1 AND spent_on >= $2 AND spent_on < $3
         GROUP BY currency",
    )
    .bind(user_id)
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    let budgets: Vec<(String, i64)> = sqlx::query_as(
        "SELECT currency::TEXT, amount_cents FROM monthly_budgets
         WHERE user_id = $1 AND month = $2",
    )
    .bind(user_id)
    .bind(start)
    .fetch_all(&state.db)
    .await?;

    // Every category is returned, even with no spending, so limits stay visible.
    let categories: Vec<(Uuid, String, Option<i64>, Option<String>)> = sqlx::query_as(
        "SELECT id, name, monthly_limit_cents, limit_currency::TEXT
         FROM categories WHERE user_id = $1 ORDER BY name",
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await?;

    let category_spend: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT category_id, currency::TEXT, SUM(amount_cents)::BIGINT
         FROM expenses
         WHERE user_id = $1 AND spent_on >= $2 AND spent_on < $3 AND category_id IS NOT NULL
         GROUP BY category_id, currency",
    )
    .bind(user_id)
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    let daily: Vec<(String, NaiveDate, i64)> = sqlx::query_as(
        "SELECT currency::TEXT, spent_on, SUM(amount_cents)::BIGINT
         FROM expenses
         WHERE user_id = $1 AND spent_on >= $2 AND spent_on < $3
         GROUP BY currency, spent_on
         ORDER BY currency, spent_on",
    )
    .bind(user_id)
    .bind(start)
    .bind(end)
    .fetch_all(&state.db)
    .await?;

    let spend: HashMap<(Uuid, &str), i64> = category_spend
        .iter()
        .map(|(id, code, sum)| ((*id, code.as_str()), *sum))
        .collect();

    let codes: BTreeSet<&str> = totals
        .iter()
        .map(|t| t.0.as_str())
        .chain(budgets.iter().map(|b| b.0.as_str()))
        .collect();

    let currencies = codes
        .into_iter()
        .map(|code| {
            let (total, count) = totals
                .iter()
                .find(|t| t.0 == code)
                .map_or((0, 0), |t| (t.1, t.2));
            let budget = budgets.iter().find(|b| b.0 == code).map(|b| b.1);

            let mut cats: Vec<CategoryTotal> = categories
                .iter()
                .map(|(id, name, limit, limit_currency)| CategoryTotal {
                    category_id: *id,
                    name: name.clone(),
                    spent_cents: spend.get(&(*id, code)).copied().unwrap_or(0),
                    limit_cents: if limit_currency.as_deref() == Some(code) {
                        *limit
                    } else {
                        None
                    },
                })
                .collect();
            cats.sort_by(|a, b| {
                b.spent_cents
                    .cmp(&a.spent_cents)
                    .then_with(|| a.name.cmp(&b.name))
            });
            let categorized: i64 = cats.iter().map(|c| c.spent_cents).sum();

            let days = daily
                .iter()
                .filter(|d| d.0 == code)
                .map(|d| DayTotal {
                    date: d.1,
                    spent_cents: d.2,
                })
                .collect();

            CurrencySummary {
                currency: code.to_string(),
                total_spent_cents: total,
                budget_cents: budget,
                remaining_cents: budget.map(|b| b - total),
                expense_count: count,
                uncategorized_cents: total - categorized,
                categories: cats,
                daily: days,
            }
        })
        .collect();

    Ok(Json(Summary {
        month: month_string(start),
        currencies,
    }))
}
