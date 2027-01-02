//! Unit tests for `validation.rs`.
//!
//! Wired from `src/validation.rs` via `#[path]` so these test-only fixtures (dummy
//! passwords and keys) live under `unit_tests/`, where the CodeQL workflow
//! drops results instead of reporting them as production findings.

use super::*;
use crate::validation_tests::password_tests;

// Use the common password test suite
#[test]
fn test_all_password_validations() {
    // Execute common test suite and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::run_all_tests();
    });
    assert!(result.is_ok(), "Common password test suite should not panic");
}

// Keep individual tests for backwards compatibility and granular failure reporting
#[test]
fn test_empty_password() {
    // Execute common test and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::test_empty_passwords();
    });
    assert!(result.is_ok(), "Empty password test should pass without panic");
}

#[test]
fn test_whitespace_only_password() {
    // Execute common test and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::test_whitespace_only_passwords();
    });
    assert!(result.is_ok(), "Whitespace-only password test should pass without panic");
}

#[test]
fn test_password_too_short() {
    // Execute common test and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::test_short_passwords();
    });
    assert!(result.is_ok(), "Short password test should pass without panic");
}

#[test]
fn test_single_character_password() {
    assert!(validate_password("a").is_err());
    assert_eq!(
        validate_password("a").unwrap_err(),
        "Password must be at least 16 characters long!"
    );
}

#[test]
fn test_password_exactly_15_characters() {
    let password = "123456789012345"; // 15 characters
    assert_eq!(password.len(), 15);
    assert!(validate_password(password).is_err());
    assert_eq!(
        validate_password(password).unwrap_err(),
        "Password must be at least 16 characters long!"
    );
}

#[test]
fn test_password_exactly_16_characters() {
    let password = "1234567890123456"; // 16 characters
    assert_eq!(password.len(), 16);
    assert!(validate_password(password).is_ok());
}

#[test]
fn test_password_more_than_16_characters() {
    let password = "thisIsAVerySecurePassword";
    assert!(password.len() > 16);
    assert!(validate_password(password).is_ok());
}

#[test]
fn test_password_with_spaces() {
    let password = "my secure password 16";
    assert!(password.len() >= 16);
    assert!(validate_password(password).is_ok());
}

#[test]
fn test_password_with_special_characters() {
    let password = "p@ssw0rd!#$12345";
    assert!(password.len() >= 16);
    assert!(validate_password(password).is_ok());
}

#[test]
fn test_password_with_unicode() {
    // 16 chars of BMP Japanese input. `.chars().count()` == 16 here,
    // even though `.len()` (UTF-8 bytes) is much larger.
    let password = "パスワード12345678901";
    assert_eq!(password.chars().count(), 16);
    assert!(validate_password(password).is_ok());
}

/// Fable-5 review #9 — regression guard against `password.len()` (byte
/// count) sneaking back in. A 15-char Japanese password is 15 chars
/// but ~25 bytes; before the fix it satisfied `len() >= 16` and slipped
/// through the backend gate while the frontend correctly rejected it.
#[test]
fn test_multibyte_password_below_min_length_rejected() {
    let password = "パスワード1234567890"; // 15 chars, ~25 UTF-8 bytes
    assert_eq!(password.chars().count(), 15);
    assert!(
        password.len() >= consts::MIN_PASSWORD_LENGTH,
        "test premise: byte count should be >= min length so a bytes-based check would incorrectly accept"
    );
    assert!(validate_password(password).is_err());
}

/// The boundary in Unicode scalar values: a 16-char JA password must
/// pass (the mirror of the above test at the acceptance boundary).
#[test]
fn test_multibyte_password_at_min_length_accepted() {
    let password = "あ".repeat(consts::MIN_PASSWORD_LENGTH);
    assert_eq!(password.chars().count(), consts::MIN_PASSWORD_LENGTH);
    assert!(validate_password(&password).is_ok());
}

#[test]
fn test_very_long_password() {
    let password = "a".repeat(1000);
    assert!(validate_password(&password).is_ok());
}

#[test]
fn test_password_confirmation_matching() {
    // Execute common test and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::test_password_confirmation_logic();
    });
    assert!(result.is_ok(), "Password confirmation test should pass without panic");
}

#[test]
fn test_password_confirmation_not_matching() {
    let password1 = "1234567890123456";
    let password2 = "6543210987654321";
    assert!(validate_password_confirmation(password1, password2).is_err());
    assert_eq!(
        validate_password_confirmation(password1, password2).unwrap_err(),
        "Passwords do not match!"
    );
}

#[test]
fn test_password_confirmation_case_sensitive() {
    let password1 = "Password12345678";
    let password2 = "password12345678";
    assert!(validate_password_confirmation(password1, password2).is_err());
}

#[test]
fn test_full_validation_with_valid_passwords() {
    let password = "securePassword123";
    assert!(validate_password_with_confirmation(password, password).is_ok());
}

#[test]
fn test_full_validation_with_empty_password() {
    let result = validate_password_with_confirmation("", "");
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Password cannot be empty!");
}

#[test]
fn test_full_validation_with_short_password() {
    let password = "short";
    let result = validate_password_with_confirmation(password, password);
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        "Password must be at least 16 characters long!"
    );
}

#[test]
fn test_full_validation_with_non_matching_passwords() {
    let password1 = "validPassword1234567";
    let password2 = "differentPassword123";
    let result = validate_password_with_confirmation(password1, password2);
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Passwords do not match!");
}

#[test]
fn test_full_validation_error_priority() {
    // Execute common test and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::test_validation_error_priority();
    });
    assert!(result.is_ok(), "Validation error priority test should pass without panic");
}

#[test]
fn test_password_with_leading_trailing_spaces() {
    // Execute common test and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::test_passwords_with_spaces();
    });
    assert!(result.is_ok(), "Password with spaces test should pass without panic");
}

#[test]
fn test_numeric_password() {
    let password = "1234567890123456";
    assert!(validate_password(password).is_ok());
}

#[test]
fn test_password_boundary_cases() {
    // Execute common test and verify it doesn't panic
    let result = std::panic::catch_unwind(|| {
        password_tests::test_boundary_cases();
    });
    assert!(result.is_ok(), "Boundary cases test should pass without panic");
}

#[test]
fn max_chars_counts_characters_not_bytes() {
    // Japanese is 3 bytes per char in UTF-8.
    let name = "あ".repeat(consts::MAX_NAME_LEN);
    assert!(validate_max_chars("Shop name", &name, consts::MAX_NAME_LEN).is_ok());

    let too_long = "あ".repeat(consts::MAX_NAME_LEN + 1);
    assert_eq!(
        validate_max_chars("Shop name", &too_long, consts::MAX_NAME_LEN).unwrap_err(),
        format!("Shop name must be {} characters or less", consts::MAX_NAME_LEN)
    );
}

#[test]
fn optional_max_chars_accepts_none() {
    assert!(validate_optional_max_chars("Memo", None, consts::MAX_MEMO_LEN).is_ok());
    assert!(validate_memo("Memo", None).is_ok());
    assert!(validate_memo("Memo", Some(&"メ".repeat(consts::MAX_MEMO_LEN))).is_ok());
    assert!(validate_memo("Memo", Some(&"メ".repeat(consts::MAX_MEMO_LEN + 1))).is_err());
}

#[test]
fn master_name_rejects_empty_and_whitespace_only() {
    assert_eq!(
        validate_master_name("Shop name", "   ").unwrap_err(),
        "Shop name cannot be empty"
    );
    assert!(validate_master_name("Shop name", "イオン新宿店").is_ok());
}

#[test]
fn period_start_day_accepts_valid_range() {
    assert_eq!(validate_period_start_day(1).unwrap(), 1);
    assert_eq!(validate_period_start_day(15).unwrap(), 15);
    assert_eq!(validate_period_start_day(31).unwrap(), 31);
}

#[test]
fn period_start_day_rejects_out_of_range() {
    assert!(validate_period_start_day(0).is_err());
    assert!(validate_period_start_day(32).is_err());
    assert!(validate_period_start_day(-1).is_err());
    assert!(validate_period_start_day(100).is_err());
}

#[test]
fn period_start_month_accepts_valid_range() {
    assert_eq!(validate_period_start_month(1).unwrap(), 1);
    assert_eq!(validate_period_start_month(6).unwrap(), 6);
    assert_eq!(validate_period_start_month(12).unwrap(), 12);
}

#[test]
fn period_start_month_rejects_out_of_range() {
    assert!(validate_period_start_month(0).is_err());
    assert!(validate_period_start_month(13).is_err());
    assert!(validate_period_start_month(-1).is_err());
    assert!(validate_period_start_month(100).is_err());
}

#[test]
fn month_period_holiday_shift_accepts_valid_values() {
    assert_eq!(validate_month_period_holiday_shift(0).unwrap(), 0);
    assert_eq!(validate_month_period_holiday_shift(1).unwrap(), 1);
    assert_eq!(validate_month_period_holiday_shift(2).unwrap(), 2);
}

#[test]
fn month_period_holiday_shift_rejects_out_of_range() {
    assert!(validate_month_period_holiday_shift(-1).is_err());
    assert!(validate_month_period_holiday_shift(3).is_err());
    assert!(validate_month_period_holiday_shift(100).is_err());
}

#[test]
fn should_accept_amount_when_within_zero_and_max() {
    assert!(validate_amount("Amount", 0).is_ok());
    assert!(validate_amount("Amount", consts::MAX_AMOUNT).is_ok());
}

#[test]
fn should_reject_amount_when_negative_or_over_max() {
    assert!(validate_amount("Amount", -1).is_err());
    assert!(validate_amount("Amount", consts::MAX_AMOUNT + 1).is_err());
}

#[test]
fn should_accept_tax_settings_when_known_codes() {
    for rounding in [consts::TAX_ROUND_DOWN, consts::TAX_ROUND_HALF_UP, consts::TAX_ROUND_UP] {
        for included in [consts::TAX_INCLUDED, consts::TAX_EXCLUDED] {
            assert!(validate_tax_settings(rounding, included).is_ok());
        }
    }
}

#[test]
fn should_reject_tax_settings_when_unknown_code() {
    assert!(validate_tax_settings(99, consts::TAX_EXCLUDED).is_err());
    assert!(validate_tax_settings(consts::TAX_ROUND_DOWN, 99).is_err());
}

#[test]
fn should_reject_detail_tax_when_rate_out_of_range_or_amount_negative() {
    assert!(validate_detail_tax(0, 0).is_ok());
    assert!(validate_detail_tax(consts::MAX_TAX_RATE_PERCENT, 0).is_ok());
    assert!(validate_detail_tax(-1, 0).is_err());
    assert!(validate_detail_tax(consts::MAX_TAX_RATE_PERCENT + 1, 0).is_err());
    assert!(validate_detail_tax(10, -1).is_err());
}
