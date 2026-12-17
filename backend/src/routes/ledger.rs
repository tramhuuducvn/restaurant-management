//! Money lent to others or held for others. Separate from expenses and budgets.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{auth::AuthUser, currency, error::AppError, state::AppState, validation};

const KINDS: &[&str] = &["lent", "held"];
const MAX_LEDGER_AMOUNT: i64 = 1_000_000_000_000;

#[derive(Debug, Serialize)]
pub struct Settlement {
    pub id: Uuid,
    pub amount_cents: i64,
    pub settled_on: NaiveDate,
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct LedgerEntry {
    pub id: Uuid,
    /// 'lent' (they owe you) or 'held' (they are holding your money).
    pub kind: String,
    pub counterparty: String,
    pub currency: String,
    pub amount_cents: i64,
    pub entry_date: NaiveDate,
    pub note: String,
    pub created_at: DateTime<Utc>,
    pub settled_cents: i64,
    pub outstanding_cents: i64,
    pub settlements: Vec<Settlement>,
}

#[derive(Debug, Deserialize)]
pub struct LedgerInput {
    pub kind: String,
    pub counterparty: String,
    pub currency: String,
    pub amount_cents: i64,
    pub entry_date: NaiveDate,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct SettlementInput {
    pub amount_cents: i64,
    pub settled_on: NaiveDate,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct LedgerFilter {
    /// `open` (outstanding > 0), `settled` (fully paid back), or omitted for all.
    pub status: Option<String>,
}

/// Checks a ledger payload and returns the normalized currency and trimmed text fields.
fn validate(input: &LedgerInput) -> Result<(String, String, String), AppError> {
    if !KINDS.contains(&input.kind.as_str()) {
        return Err(AppError::bad_request("kind must be 'lent' or 'held'"));
    }
    let name = input.counterparty.trim();
    if !(1..=100).contains(&name.chars().count()) {
        return Err(AppError::bad_request(
            "counterparty must be 1-100 characters",
        ));
    }
    if !(1..=MAX_LEDGER_AMOUNT).contains(&input.amount_cents) {
        return Err(AppError::bad_request("amount must be greater than 0"));
    }
    let code = currency::normalize(&input.currency)?;
    let note = input.note.trim().to_string();
    if note.chars().count() > 500 {
        return Err(AppError::bad_request("note must be at most 500 characters"));
    }
    Ok((name.to_string(), code, note))
}

fn validate_settlement(input: &SettlementInput) -> Result<String, AppError> {
    if input.amount_cents <= 0 {
        return Err(AppError::bad_request(
            "settlement amount must be greater than 0",
        ));
    }
    let note = input.note.trim().to_string();
    if note.chars().count() > 500 {
        return Err(AppError::bad_request("note must be at most 500 characters"));
    }
    Ok(note)
}

/// One ledger entry row, with its computed settled total.
type EntryRow = (
    Uuid,
    String,
    String,
    String,
    i64,
    NaiveDate,
    String,
    DateTime<Utc>,
    i64,
);

/// Loads entries (optionally one) with their settlements, for one user.
async fn load(
    state: &AppState,
    user_id: Uuid,
    only: Option<Uuid>,
) -> Result<Vec<LedgerEntry>, AppError> {
    let rows: Vec<EntryRow> = sqlx::query_as(
        "SELECT e.id, e.kind, e.counterparty, e.currency, e.amount_cents, e.entry_date,
                    e.note, e.created_at,
                    COALESCE((SELECT SUM(s.amount_cents) FROM ledger_settlements s
                              WHERE s.entry_id = e.id), 0)::BIGINT AS settled_cents
             FROM ledger_entries e
             WHERE e.user_id = $1 AND ($2::uuid IS NULL OR e.id = $2)
             ORDER BY e.entry_date DESC, e.created_at DESC",
    )
    .bind(user_id)
    .bind(only)
    .fetch_all(&state.db)
    .await?;

    let settlement_rows: Vec<(Uuid, Uuid, i64, NaiveDate, String)> = sqlx::query_as(
        "SELECT s.entry_id, s.id, s.amount_cents, s.settled_on, s.note
         FROM ledger_settlements s
         JOIN ledger_entries e ON e.id = s.entry_id
         WHERE e.user_id = $1 AND ($2::uuid IS NULL OR e.id = $2)
         ORDER BY s.settled_on, s.created_at",
    )
    .bind(user_id)
    .bind(only)
    .fetch_all(&state.db)
    .await?;

    Ok(rows
        .into_iter()
        .map(
            |(id, kind, counterparty, currency, amount, entry_date, note, created_at, settled)| {
                let settlements = settlement_rows
                    .iter()
                    .filter(|s| s.0 == id)
                    .map(|s| Settlement {
                        id: s.1,
                        amount_cents: s.2,
                        settled_on: s.3,
                        note: s.4.clone(),
                    })
                    .collect();
                LedgerEntry {
                    id,
                    kind,
                    counterparty,
                    currency,
                    amount_cents: amount,
                    entry_date,
                    note,
                    created_at,
                    settled_cents: settled,
                    outstanding_cents: amount - settled,
                    settlements,
                }
            },
        )
        .collect())
}

async fn load_one(state: &AppState, user_id: Uuid, id: Uuid) -> Result<LedgerEntry, AppError> {
    let mut entries = load(state, user_id, Some(id)).await?;
    super::not_found_if_none(entries.pop())
}

pub async fn list(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<LedgerFilter>,
) -> Result<Json<Vec<LedgerEntry>>, AppError> {
    let mut entries = load(&state, user_id, None).await?;
    match filter.status.as_deref() {
        None | Some("") | Some("all") => {}
        Some("open") => entries.retain(|e| e.outstanding_cents > 0),
        Some("settled") => entries.retain(|e| e.outstanding_cents == 0),
        Some(_) => {
            return Err(AppError::bad_request(
                "status must be open, settled, or all",
            ));
        }
    }
    Ok(Json(entries))
}

pub async fn create(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<LedgerInput>,
) -> Result<(StatusCode, Json<LedgerEntry>), AppError> {
    let (name, code, note) = validate(&input)?;
    if input.entry_date > validation::today() + chrono::Days::new(1) {
        return Err(AppError::bad_request("entry_date cannot be in the future"));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO ledger_entries (user_id, kind, counterparty, currency, amount_cents, entry_date, note)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(user_id)
    .bind(&input.kind)
    .bind(&name)
    .bind(&code)
    .bind(input.amount_cents)
    .bind(input.entry_date)
    .bind(&note)
    .fetch_one(&state.db)
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(load_one(&state, user_id, id).await?),
    ))
}

/// Full replacement. The amount cannot drop below what has already been settled.
pub async fn update(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<LedgerInput>,
) -> Result<Json<LedgerEntry>, AppError> {
    let (name, code, note) = validate(&input)?;
    let result = sqlx::query(
        "UPDATE ledger_entries
         SET kind = $3, counterparty = $4, currency = $5, amount_cents = $6,
             entry_date = $7, note = $8, updated_at = now()
         WHERE id = $1 AND user_id = $2
           AND $6 >= COALESCE((SELECT SUM(s.amount_cents) FROM ledger_settlements s
                               WHERE s.entry_id = ledger_entries.id), 0)",
    )
    .bind(id)
    .bind(user_id)
    .bind(&input.kind)
    .bind(&name)
    .bind(&code)
    .bind(input.amount_cents)
    .bind(input.entry_date)
    .bind(&note)
    .execute(&state.db)
    .await?;
    if result.rows_affected() == 0 {
        // Either the entry does not exist, or the new amount is below what was already settled.
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM ledger_entries WHERE id = $1 AND user_id = $2)",
        )
        .bind(id)
        .bind(user_id)
        .fetch_one(&state.db)
        .await?;
        return Err(if exists {
            AppError::Conflict("amount is less than what has already been settled".into())
        } else {
            AppError::NotFound
        });
    }
    Ok(Json(load_one(&state, user_id, id).await?))
}

pub async fn delete(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM ledger_entries WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Records a repayment or return. Refuses anything above the outstanding balance.
pub async fn add_settlement(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<SettlementInput>,
) -> Result<(StatusCode, Json<Settlement>), AppError> {
    let note = validate_settlement(&input)?;
    if input.settled_on > validation::today() + chrono::Days::new(1) {
        return Err(AppError::bad_request("settled_on cannot be in the future"));
    }

    let mut tx = state.db.begin().await?;
    // Lock the entry so two concurrent settlements cannot both pass the balance check.
    let amount: Option<i64> = sqlx::query_scalar(
        "SELECT amount_cents FROM ledger_entries WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    let amount = super::not_found_if_none(amount)?;

    let settled: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT FROM ledger_settlements WHERE entry_id = $1",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    let outstanding = amount - settled;
    if input.amount_cents > outstanding {
        return Err(AppError::bad_request(format!(
            "settlement exceeds the outstanding balance of {outstanding} (minor units)"
        )));
    }

    let row: (Uuid, i64, NaiveDate, String) = sqlx::query_as(
        "INSERT INTO ledger_settlements (entry_id, amount_cents, settled_on, note)
         VALUES ($1, $2, $3, $4)
         RETURNING id, amount_cents, settled_on, note",
    )
    .bind(id)
    .bind(input.amount_cents)
    .bind(input.settled_on)
    .bind(&note)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(Settlement {
            id: row.0,
            amount_cents: row.1,
            settled_on: row.2,
            note: row.3,
        }),
    ))
}

pub async fn delete_settlement(
    AuthUser { user_id }: AuthUser,
    State(state): State<AppState>,
    Path((id, settlement_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query(
        "DELETE FROM ledger_settlements s
         USING ledger_entries e
         WHERE s.id = $1 AND s.entry_id = e.id AND e.id = $2 AND e.user_id = $3",
    )
    .bind(settlement_id)
    .bind(id)
    .bind(user_id)
    .execute(&state.db)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
