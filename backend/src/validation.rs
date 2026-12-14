//! Input validation for request bodies. Returns `AppError::BadRequest` with a
//! message that is safe to show to the client.

use crate::error::AppError;

pub const PASSWORD_MIN: usize = 12;
pub const PASSWORD_MAX: usize = 128;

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

/// Project keys: 2-10 chars, uppercase letter first, then uppercase letters or digits.
pub fn project_key(raw: &str) -> Result<String, AppError> {
    let key = raw.trim().to_string();
    let bytes = key.as_bytes();
    let valid = (2..=10).contains(&bytes.len())
        && bytes[0].is_ascii_uppercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    if valid {
        Ok(key)
    } else {
        Err(AppError::bad_request(
            "project key must be 2-10 characters: an uppercase letter, then uppercase letters or digits",
        ))
    }
}

pub fn project_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();
    if (1..=100).contains(&name.chars().count()) {
        Ok(name.to_string())
    } else {
        Err(AppError::bad_request("name must be 1-100 characters"))
    }
}

pub fn issue_title(raw: &str) -> Result<String, AppError> {
    let title = raw.trim();
    if (1..=200).contains(&title.chars().count()) {
        Ok(title.to_string())
    } else {
        Err(AppError::bad_request("title must be 1-200 characters"))
    }
}

pub fn issue_description(raw: &str) -> Result<String, AppError> {
    if raw.chars().count() <= 10_000 {
        Ok(raw.to_string())
    } else {
        Err(AppError::bad_request(
            "description must be at most 10000 characters",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn project_key_rules() {
        assert!(project_key("DEMO").is_ok());
        assert!(project_key("A1").is_ok());
        assert!(project_key("A").is_err());
        assert!(project_key("demo").is_err());
        assert!(project_key("1ABC").is_err());
        assert!(project_key("ABCDEFGHIJK").is_err());
        assert!(project_key("AB-C").is_err());
    }

    #[test]
    fn password_length_rules() {
        assert!(password("short").is_err());
        assert!(password("exactly12chr").is_ok());
    }
}
