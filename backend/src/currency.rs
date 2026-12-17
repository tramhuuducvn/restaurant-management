//! Supported currencies and how their minor units are written.

use crate::error::AppError;

/// Currency codes the app accepts. Keep in sync with the CHECK constraints in the migrations
/// and with `frontend/src/lib/money.ts`.
pub const SUPPORTED: &[&str] = &[
    "USD", "EUR", "GBP", "JPY", "KRW", "VND", "SGD", "THB", "CNY", "AUD", "CAD",
];

/// Trims and upper-cases a currency code, and rejects anything unsupported.
pub fn normalize(raw: &str) -> Result<String, AppError> {
    let code = raw.trim().to_ascii_uppercase();
    if SUPPORTED.contains(&code.as_str()) {
        Ok(code)
    } else {
        Err(AppError::bad_request(format!(
            "unsupported currency; supported: {}",
            SUPPORTED.join(", ")
        )))
    }
}

/// Number of decimal places in the currency's display form (0 for yen, won, and dong).
pub fn minor_digits(code: &str) -> u32 {
    match code {
        "JPY" | "KRW" | "VND" => 0,
        _ => 2,
    }
}

/// Formats a minor-unit amount as a plain decimal, e.g. 1205 USD → "12.05", 1205 VND → "1205".
pub fn format_minor(amount: i64, code: &str) -> String {
    if minor_digits(code) == 0 {
        amount.to_string()
    } else {
        format!("{}.{:02}", amount / 100, amount % 100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_rejects() {
        assert_eq!(normalize(" vnd ").unwrap(), "VND");
        assert!(normalize("XYZ").is_err());
        assert!(normalize("").is_err());
    }

    #[test]
    fn zero_decimal_currencies_format_without_fraction() {
        assert_eq!(format_minor(1205, "USD"), "12.05");
        assert_eq!(format_minor(1205, "VND"), "1205");
        assert_eq!(format_minor(500, "JPY"), "500");
    }
}
