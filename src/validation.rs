//! Validation module
//!
//! Provides validation logic for passwords and for bounded text fields
//! (names, item names, memos) shared by every service.

use crate::consts;

/// Rejects text longer than `max_len` characters. Counts characters, not
/// bytes, so multibyte input (Japanese) is not implicitly clipped.
///
/// # Arguments
/// * `label` - Field name used in the error message (e.g. `"Shop name"`)
pub fn validate_max_chars(label: &str, value: &str, max_len: usize) -> Result<(), String> {
    if value.chars().count() > max_len {
        return Err(format!("{} must be {} characters or less", label, max_len));
    }
    Ok(())
}

/// Same as [`validate_max_chars`] but for optional fields; `None` is valid.
pub fn validate_optional_max_chars(
    label: &str,
    value: Option<&String>,
    max_len: usize,
) -> Result<(), String> {
    match value {
        Some(value) => validate_max_chars(label, value, max_len),
        None => Ok(()),
    }
}

/// Rejects an empty (or whitespace-only) required text field.
pub fn validate_not_empty(label: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{} cannot be empty", label));
    }
    Ok(())
}

/// Master-data name guard: required and at most [`consts::MAX_NAME_LEN`] characters.
pub fn validate_master_name(label: &str, name: &str) -> Result<(), String> {
    validate_not_empty(label, name)?;
    validate_max_chars(label, name, consts::MAX_NAME_LEN)
}

/// Username guard shared by setup, registration and user management: a
/// master-data name that also has no leading or trailing whitespace. A
/// stored "bono " could not be logged into with the visible "bono", and the
/// edit screen (which trims) silently renamed it (latent-scan2 C1).
pub fn validate_username(label: &str, name: &str) -> Result<(), String> {
    validate_master_name(label, name)?;
    if name.trim() != name {
        return Err(format!("{} must not start or end with whitespace", label));
    }
    Ok(())
}

/// Memo guard shared by master data, transactions and recurring rules.
pub fn validate_memo(label: &str, memo: Option<&String>) -> Result<(), String> {
    validate_optional_max_chars(label, memo, consts::MAX_MEMO_LEN)
}

/// Validates a password according to security requirements
/// 
/// # Arguments
/// * `password` - The password string to validate
/// 
/// # Returns
/// * `Ok(())` if the password is valid
/// * `Err(String)` with an error message if validation fails
pub fn validate_password(password: &str) -> Result<(), String> {
    // Check if password is empty or only whitespace
    if password.trim().is_empty() {
        return Err("Password cannot be empty!".to_string());
    }

    // Count characters, not UTF-8 bytes. Using `password.len()` here would
    // let a 6-char Japanese password (18 bytes) satisfy the "16 characters"
    // rule while the frontend (which counts UTF-16 code units and matches
    // char count for BMP text) rejects the same input — a policy split the
    // user could stumble across only after a failed login. See
    // `consts::MIN_PASSWORD_LENGTH`.
    if password.chars().count() < consts::MIN_PASSWORD_LENGTH {
        return Err(format!(
            "Password must be at least {} characters long!",
            consts::MIN_PASSWORD_LENGTH
        ));
    }

    Ok(())
}

/// Validates password confirmation
/// 
/// # Arguments
/// * `password` - The original password
/// * `password_confirm` - The confirmation password
/// 
/// # Returns
/// * `Ok(())` if passwords match
/// * `Err(String)` with an error message if they don't match
pub fn validate_password_confirmation(password: &str, password_confirm: &str) -> Result<(), String> {
    if password != password_confirm {
        return Err("Passwords do not match!".to_string());
    }
    Ok(())
}

/// Validates both password and confirmation together
/// 
/// # Arguments
/// * `password` - The password to validate
/// * `password_confirm` - The confirmation password
/// 
/// # Returns
/// * `Ok(())` if all validations pass
/// * `Err(String)` with the first error encountered
#[allow(dead_code)]
pub fn validate_password_with_confirmation(password: &str, password_confirm: &str) -> Result<(), String> {
    validate_password(password)?;
    validate_password_confirmation(password, password_confirm)?;
    Ok(())
}

pub fn validate_period_start_day(day: i64) -> Result<u32, String> {
    if !(1..=31).contains(&day) {
        return Err(format!(
            "Period start day must be between 1 and 31 (got {})",
            day
        ));
    }
    Ok(day as u32)
}

pub fn validate_period_start_month(month: i64) -> Result<u32, String> {
    if !(1..=12).contains(&month) {
        return Err(format!(
            "Period start month must be between 1 and 12 (got {})",
            month
        ));
    }
    Ok(month as u32)
}

/// v2.4.0: 月次起算日の休日シフト設定 (0=None, 1=Prev, 2=Next) を検証する。
pub fn validate_month_period_holiday_shift(value: i64) -> Result<i32, String> {
    if !(0..=2).contains(&value) {
        return Err(format!(
            "Month period holiday shift must be 0 (None), 1 (Prev), or 2 (Next) (got {})",
            value
        ));
    }
    Ok(value as i32)
}

#[cfg(test)]
#[path = "unit_tests/validation.rs"]
mod tests;
