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
    /// Currency the limit is expressed in. Always set when `monthly_limit_cents` is.
    pub limit_currency: Option<String>,
}

/// Expense as returned by the API, with the category name resolved for display.
/// `amount_cents` is in the minor unit of `currency`.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Expense {
    pub id: Uuid,
    pub amount_cents: i64,
    pub currency: String,
    pub spent_on: NaiveDate,
    pub merchant: String,
    pub note: String,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CategoryTotal {
    pub category_id: Uuid,
    pub name: String,
    pub spent_cents: i64,
    /// Set only when the category's limit is in this block's currency.
    pub limit_cents: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct DayTotal {
    pub date: NaiveDate,
    pub spent_cents: i64,
}

fn default_currency() -> String {
    "USD".to_string()
}

/// Request body for creating or replacing an expense (PUT semantics: all fields sent).
#[derive(Debug, Deserialize)]
pub struct ExpenseInput {
    pub amount_cents: i64,
    #[serde(default = "default_currency")]
    pub currency: String,
    pub spent_on: NaiveDate,
    #[serde(default)]
    pub category_id: Option<Uuid>,
    #[serde(default)]
    pub merchant: String,
    #[serde(default)]
    pub note: String,
}

/// Request body for creating or replacing a category (PUT semantics).
/// Limit and its currency are both null or both set.
#[derive(Debug, Deserialize)]
pub struct CategoryInput {
    pub name: String,
    #[serde(default)]
    pub monthly_limit_cents: Option<i64>,
    #[serde(default)]
    pub limit_currency: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BudgetInput {
    pub amount_cents: i64,
}
