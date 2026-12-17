//! Domain types exposed through the API, and the row types they are read from.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub monthly_limit_cents: Option<i64>,
}

/// Expense as returned by the API, with the category name resolved for display.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Expense {
    pub id: Uuid,
    pub amount_cents: i64,
    pub spent_on: NaiveDate,
    pub merchant: String,
    pub note: String,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct CategoryTotal {
    pub category_id: Uuid,
    pub name: String,
    pub spent_cents: i64,
    pub limit_cents: Option<i64>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DayTotal {
    pub date: NaiveDate,
    pub spent_cents: i64,
}

/// Request body for creating or replacing an expense (PUT semantics: all fields sent).
#[derive(Debug, Deserialize)]
pub struct ExpenseInput {
    pub amount_cents: i64,
    pub spent_on: NaiveDate,
    #[serde(default)]
    pub category_id: Option<Uuid>,
    #[serde(default)]
    pub merchant: String,
    #[serde(default)]
    pub note: String,
}

/// Request body for creating or replacing a category (PUT semantics).
#[derive(Debug, Deserialize)]
pub struct CategoryInput {
    pub name: String,
    #[serde(default)]
    pub monthly_limit_cents: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct BudgetInput {
    pub amount_cents: i64,
}
