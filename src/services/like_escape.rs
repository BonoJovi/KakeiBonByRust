//! Shared LIKE-pattern escaping for user-supplied search text.
//!
//! Fable-5 review #23: `search_products_by_name` used to pass the
//! user's query straight into `format!("%{}%", trimmed)`, so a
//! product name containing `%` or `_` matched unintended candidates
//! (`%` → any-substring wildcard, `_` → any-single-char wildcard).
//! The keyword-search path in `transaction.rs` had already fixed
//! this with a private `escape_like_pattern`; extracting it here
//! and pairing every callsite with `LIKE ? ESCAPE '\'` keeps the
//! contract in one place for future search additions.
//!
//! Pair with `LIKE ? ESCAPE '\'` in the SQL — SQLite's default
//! LIKE has no escape character, so the query must declare `'\'`
//! explicitly for the escapes we emit here to be recognised.

/// Escape SQL LIKE metacharacters so user-supplied text matches
/// literally. Backslash is escaped first so we don't re-escape the
/// escapes we just added.
///
/// The returned string is meant to be wrapped in `%...%` (or `%...`,
/// `...%`) by the caller depending on match kind, then bound to a
/// `LIKE ? ESCAPE '\'` parameter.
pub fn escape_like_pattern(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

#[cfg(test)]
#[path = "unit_tests/like_escape.rs"]
mod tests;
