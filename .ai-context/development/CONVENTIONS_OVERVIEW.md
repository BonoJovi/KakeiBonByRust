# Coding Conventions Overview

**Purpose**: Quick reference for coding standards. The rules themselves are in `CLAUDE.md` (naming, where definitions live, when to split a file); this page only summarises. Older detail: `archive/CONVENTIONS_DETAILED.md`

## Naming

| Language | Functions | Structs/Classes | Constants | Files |
|----------|-----------|-----------------|-----------|-------|
| Rust | `snake_case` | `PascalCase` | `UPPER_SNAKE_CASE` | `snake_case.rs` |
| JavaScript | `camelCase` | `PascalCase` | `UPPER_SNAKE_CASE` | `kebab-case.js` |

## Critical Rules

- **File edits**: Surgical — modify only necessary parts, no full rewrites
- **DB files**: `~/.kakeibon/KakeiBonCommon.sqlite3` (common) and `~/.kakeibon/users/<USER_ID>.sqlite3` (per user, SQLCipher)
- **SQL queries**: Must be in `src/sql_queries.rs`, never hardcoded in services
- **Test SQL**: Prefix with `TEST_`
- **Constants**: `src/consts.rs` / `res/js/consts.js`; error codes in `src/api_error.rs`
- **Types**: `src/types/<responsibility>.rs`
- **Commands**: `src/commands/<responsibility>.rs`, registered in `src/lib.rs`
- **Rust tests**: `unit_tests/<module>.rs` beside the module

## Patterns

### Tauri Command
```rust
#[tauri::command]
pub async fn get_shops(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::shop::Shop>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    services::shop::get_shops(state.db.pool(), user_id, include_disabled).await
}
```

### Tauri Invoke
```javascript
const shops = await invoke('get_shops', { includeDisabled: false });
```

## Error Handling

- Rust: Always `Result<T, E>`, never `unwrap()` in production. Commands return `ApiError` (a code the frontend maps to an i18n message; see `docs/developer/en/api/API_COMMON.md`)
- JavaScript: Always `try/catch` with async functions

## Validation

- Frontend + Backend must enforce same rules
- Unicode length limits count characters (code points) on both sides: JS `[...value].length`, Rust `value.chars().count()`. Not JS `.length` (UTF-16 units: an emoji counts 2) or Rust `.len()` (bytes).
