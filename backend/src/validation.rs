//! Input validation for request bodies. Returns `AppError::BadRequest` with a
//! message that is safe to show to the client.

use chrono::{Datelike, NaiveDate, Utc};

use crate::{
    error::AppError,
    models::{BudgetInput, CategoryInput, ExpenseInput},
};

pub const PASSWORD_MIN: usize = 12;
pub const PASSWORD_MAX: usize = 128;
/// Largest single expense: 1,000,000.00 in cents.
pub const MAX_AMOUNT_CENTS: i64 = 100_000_000;
/// Largest category limit or monthly budget: 10,000,000.00 in cents.
pub const MAX_BUDGET_CENTS: i64 = 1_000_000_000;
pub const MAX_LIST_LIMIT: i64 = 500;
pub const DEFAULT_LIST_LIMIT: i64 = 100;

/// Trims and lowercases an email, then checks its basic shape.
pub fn normalize_email(raw: &str) -> Result<String, AppError> {
    let email = raw.trim().to_ascii_lowercase();
    let valid = email.len() <= 254
        && email.len() >= 3
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        })
        && !email.chars().any(char::is_whitespace);
    if valid {
        Ok(email)
    } else {
        Err(AppError::bad_request("email is not valid"))
    }
}

pub fn display_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();
    if (1..=100).contains(&name.chars().count()) {
        Ok(name.to_string())
    } else {
        Err(AppError::bad_request(
            "display_name must be 1-100 characters",
        ))
    }
}

pub fn password(raw: &str) -> Result<(), AppError> {
    let len = raw.chars().count();
    if (PASSWORD_MIN..=PASSWORD_MAX).contains(&len) {
        Ok(())
    } else {
        Err(AppError::bad_request(format!(
            "password must be {PASSWORD_MIN}-{PASSWORD_MAX} characters"
        )))
    }
}

/// Validates an expense payload. Returns the normalized currency and trimmed merchant and note.
pub fn expense(
    input: &ExpenseInput,
    today: NaiveDate,
) -> Result<(String, String, String), AppError> {
    let currency = crate::currency::normalize(&input.currency)?;
    if !(1..=MAX_AMOUNT_CENTS).contains(&input.amount_cents) {
        return Err(AppError::bad_request(
            "amount must be greater than 0 and at most 1000000.00",
        ));
    }
    let earliest = NaiveDate::from_ymd_opt(2000, 1, 1).expect("valid date");
    let latest = today + chrono::Days::new(1);
    if input.spent_on < earliest || input.spent_on > latest {
        return Err(AppError::bad_request(
            "spent_on must be between 2000-01-01 and tomorrow",
        ));
    }
    let merchant = input.merchant.trim().to_string();
    if merchant.chars().count() > 100 {
        return Err(AppError::bad_request(
            "merchant must be at most 100 characters",
        ));
    }
    let note = input.note.trim().to_string();
    if note.chars().count() > 500 {
        return Err(AppError::bad_request("note must be at most 500 characters"));
    }
    Ok((currency, merchant, note))
}

/// Validates a category payload. Returns the trimmed name and the normalized limit currency.
pub fn category(input: &CategoryInput) -> Result<(String, Option<String>), AppError> {
    let name = input.name.trim();
    if !(1..=50).contains(&name.chars().count()) {
        return Err(AppError::bad_request(
            "category name must be 1-50 characters",
        ));
    }
    validate_optional_budget(input.monthly_limit_cents, "monthly_limit_cents")?;
    let limit_currency = match (input.monthly_limit_cents, input.limit_currency.as_deref()) {
        (None, None) => None,
        (Some(_), Some(code)) => Some(crate::currency::normalize(code)?),
        _ => {
            return Err(AppError::bad_request(
                "monthly_limit_cents and limit_currency must be set together",
            ));
        }
    };
    Ok((name.to_string(), limit_currency))
}

pub fn budget(input: &BudgetInput) -> Result<(), AppError> {
    if (1..=MAX_BUDGET_CENTS).contains(&input.amount_cents) {
        Ok(())
    } else {
        Err(AppError::bad_request(
            "amount must be greater than 0 and at most 10000000.00",
        ))
    }
}

fn validate_optional_budget(value: Option<i64>, field: &str) -> Result<(), AppError> {
    match value {
        None => Ok(()),
        Some(v) if (1..=MAX_BUDGET_CENTS).contains(&v) => Ok(()),
        Some(_) => Err(AppError::bad_request(format!(
            "{field} must be greater than 0 and at most 10000000.00, or null"
        ))),
    }
}

/// Parses `YYYY-MM` and returns the first day of that month.
pub fn month(raw: &str) -> Result<NaiveDate, AppError> {
    let bad = || AppError::bad_request("month must be in the form YYYY-MM");
    let (y, m) = raw.split_once('-').ok_or_else(bad)?;
    if y.len() != 4 || m.len() != 2 {
        return Err(bad());
    }
    let year: i32 = y.parse().map_err(|_| bad())?;
    let month: u32 = m.parse().map_err(|_| bad())?;
    NaiveDate::from_ymd_opt(year, month, 1).ok_or_else(bad)
}

/// Returns the first day of the month after `start` (the exclusive upper bound of a month range).
pub fn next_month(start: NaiveDate) -> NaiveDate {
    let (y, m) = if start.month() == 12 {
        (start.year() + 1, 1)
    } else {
        (start.year(), start.month() + 1)
    };
    NaiveDate::from_ymd_opt(y, m, 1).expect("first of month is always valid")
}

/// Parses an optional `YYYY-MM-DD` query parameter.
pub fn optional_date(raw: Option<&str>) -> Result<Option<NaiveDate>, AppError> {
    match raw {
        None | Some("") => Ok(None),
        Some(s) => NaiveDate::parse_from_str(s, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| AppError::bad_request("dates must be in the form YYYY-MM-DD")),
    }
}

/// Clamps a requested page size into `1..=MAX_LIST_LIMIT`.
pub fn list_limit(raw: Option<i64>) -> Result<i64, AppError> {
    match raw {
        None => Ok(DEFAULT_LIST_LIMIT),
        Some(v) if (1..=MAX_LIST_LIMIT).contains(&v) => Ok(v),
        Some(_) => Err(AppError::bad_request(format!(
            "limit must be between 1 and {MAX_LIST_LIMIT}"
        ))),
    }
}

pub fn today() -> NaiveDate {
    Utc::now().date_naive()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn email_is_normalized() {
        assert_eq!(
            normalize_email("  Alice@Example.COM ").unwrap(),
            "alice@example.com"
        );
    }

    #[test]
    fn bad_emails_are_rejected() {
        for bad in [
            "",
            "no-at-sign",
            "@x.com",
            "a@",
            "a@nodot",
            "a b@x.com",
            "a@.x.com",
        ] {
            assert!(normalize_email(bad).is_err(), "{bad} should be rejected");
        }
    }

    #[test]
    fn password_length_rules() {
        assert!(password("short").is_err());
        assert!(password("exactly12chr").is_ok());
    }

    #[test]
    fn expense_amount_and_date_bounds() {
        let today = d(2026, 12, 17);
        let ok = ExpenseInput {
            amount_cents: 1250,
            currency: "USD".into(),
            spent_on: today,
            category_id: None,
            merchant: "  Cafe  ".into(),
            note: String::new(),
        };
        let (currency, merchant, _) = expense(&ok, today).unwrap();
        assert_eq!(currency, "USD");
        assert_eq!(merchant, "Cafe");

        let zero = ExpenseInput {
            amount_cents: 0,
            ..ok
        };
        assert!(expense(&zero, today).is_err());

        let future = ExpenseInput {
            amount_cents: 100,
            currency: "USD".into(),
            spent_on: d(2026, 12, 20),
            category_id: None,
            merchant: String::new(),
            note: String::new(),
        };
        assert!(expense(&future, today).is_err());
    }

    #[test]
    fn month_parsing() {
        assert_eq!(month("2026-02").unwrap(), d(2026, 2, 1));
        assert!(month("2026-13").is_err());
        assert!(month("26-02").is_err());
        assert!(month("2026-2").is_err());
        assert!(month("2026/02").is_err());
    }

    #[test]
    fn next_month_rolls_over_year() {
        assert_eq!(next_month(d(2026, 12, 1)), d(2027, 1, 1));
        assert_eq!(next_month(d(2026, 2, 1)), d(2026, 3, 1));
    }

    #[test]
    fn list_limit_bounds() {
        assert_eq!(list_limit(None).unwrap(), DEFAULT_LIST_LIMIT);
        assert!(list_limit(Some(0)).is_err());
        assert!(list_limit(Some(MAX_LIST_LIMIT + 1)).is_err());
    }

    #[test]
    fn category_limit_must_be_positive_when_set() {
        let ok = CategoryInput {
            name: "Food".into(),
            monthly_limit_cents: None,
            limit_currency: None,
        };
        assert!(category(&ok).is_ok());
        let zero = CategoryInput {
            name: "Food".into(),
            monthly_limit_cents: Some(0),
            limit_currency: Some("VND".into()),
        };
        assert!(category(&zero).is_err());
        let unpaired = CategoryInput {
            name: "Food".into(),
            monthly_limit_cents: Some(100),
            limit_currency: None,
        };
        assert!(category(&unpaired).is_err());
    }
}
