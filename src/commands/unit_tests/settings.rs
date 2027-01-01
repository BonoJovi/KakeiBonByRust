use super::*;
use crate::consts::{FONT_SIZE_LARGE, FONT_SIZE_MEDIUM, FONT_SIZE_SMALL, LANG_ENGLISH, LANG_JAPANESE};

#[test]
fn normalize_language_accepts_names_and_codes() {
    assert_eq!(normalize_language("en").unwrap(), LANG_ENGLISH);
    assert_eq!(normalize_language("English").unwrap(), LANG_ENGLISH);
    assert_eq!(normalize_language("ja").unwrap(), LANG_JAPANESE);
    assert_eq!(normalize_language("日本語").unwrap(), LANG_JAPANESE);
    assert_eq!(normalize_language("Japanese").unwrap(), LANG_JAPANESE);
}

#[test]
fn normalize_language_rejects_unknown_values() {
    assert!(normalize_language("fr").is_err());
    assert!(normalize_language("").is_err());
}

#[test]
fn normalize_font_size_accepts_keywords_and_percentages() {
    assert_eq!(normalize_font_size(FONT_SIZE_SMALL).unwrap(), FONT_SIZE_SMALL);
    assert_eq!(normalize_font_size(FONT_SIZE_MEDIUM).unwrap(), FONT_SIZE_MEDIUM);
    assert_eq!(normalize_font_size(FONT_SIZE_LARGE).unwrap(), FONT_SIZE_LARGE);
    assert_eq!(normalize_font_size("50").unwrap(), "50");
    assert_eq!(normalize_font_size("200").unwrap(), "200");
}

#[test]
fn normalize_font_size_rejects_out_of_range_and_garbage() {
    assert!(normalize_font_size("49").is_err());
    assert!(normalize_font_size("201").is_err());
    assert!(normalize_font_size("huge").is_err());
    assert!(normalize_font_size("").is_err());
}
