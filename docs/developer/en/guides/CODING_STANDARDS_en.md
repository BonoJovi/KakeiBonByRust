# Coding Standards

**Audience**: Developers and contributors  
**Last Updated**: 2026-12-31 JST

---

## Table of Contents
1. [What this document is](#what-this-document-is)
2. [Essential rules](#essential-rules)
3. [Naming](#naming)
4. [Where definitions live](#where-definitions-live)
5. [Splitting files](#splitting-files)
6. [Rust](#rust)
7. [JavaScript](#javascript)
8. [Validation](#validation)
9. [Tests](#tests)
10. [Automatic checks](#automatic-checks)
11. [Database file](#database-file)
12. [Documentation](#documentation)
13. [Related documents](#related-documents)

---

## What this document is

The authoritative rules are in [CLAUDE.md](../../../../CLAUDE.md) at the repository root. This document explains them with reasons and examples. When the two disagree, follow CLAUDE.md and fix this document.

Most rules are enforced by automatic checks (see [Automatic checks](#automatic-checks)). The numbers those checks use (such as per-file limits) live in `tests/frontend/project-rules.test.js` and are not repeated here.

---

## Essential rules

| Rule | What it means |
|------|---------------|
| Branch | Change code on `dev`. `main` only receives release merges |
| Bilingual | Every text shown on screen comes from the i18n resources. Never hardcode strings |
| i18n ID | Check the highest RESOURCE_ID before adding one. `INSERT OR IGNORE` silently drops duplicates (see `/i18n-add`) |
| SQL | All in `src/sql_queries.rs`, run as prepared statements |
| `unwrap()` | Not in production Rust. Return `Result<T, E>` |
| ES Modules | Imports include the `.js` extension |
| Commits | English, in the form `type(scope): description` |
| Password | At least 16 characters, checked by both frontend and backend |
| Release | Follow the `/release` steps |

---

## Naming

### Common principles

| What | Rust | JavaScript |
|------|------|------------|
| Function, variable, argument | `snake_case` | `camelCase` |
| Struct, enum, class | `PascalCase` | `PascalCase` |
| Constant | `UPPER_SNAKE_CASE` | `UPPER_SNAKE_CASE` |
| File | `snake_case.rs` | `kebab-case.js` |

- **Same thing, same word**: search for the word already in use before naming something. Request and response fields match the DB column name.
- **No private abbreviations**: write `category1_code`, not `cat1_code` or `c2`. Fine to use: `id`, `db`, `tx`, `i18n`, `lang`, `e` (caught error), `_dt` (timestamp column), and the JS `Btn` / `El` suffixes for DOM elements.
- **A digit in a name** is only for a domain term (the category levels `category1` to `category3`). Never number variables to tell them apart (`data1`, `data2`): say what differs.
- **Booleans** read as yes/no: `is_`, `has_`, `can_`, `should_`.
- **Units** go in the name when the type does not show them: `DEBOUNCE_MS`, `MAX_NAME_LEN`.
- **SQL constants** are `{TABLE_OR_SCOPE}_{ACTION}` (for example `CATEGORY2_UPDATE`). Test-only ones start with `TEST_`.

### Verbs for function names

Function names start with a verb: `get`, `add`, `update`, `delete`, `validate`. JavaScript also uses:

| Verb | Used for |
|------|----------|
| `handle` | A function that receives an event |
| `setup` | A function that attaches event listeners |
| `load` | A function that fetches data and shows it |
| `render` | A function that draws the screen |
| `init` | Initialisation (never `initialize`) |

---

## Where definitions live

New definitions go in the places below. Existing ones elsewhere are moved during refactoring, not as a side effect of other work.

| What | Where |
|------|-------|
| SQL | `src/sql_queries.rs`, under its service's heading |
| Constants | `src/consts.rs` / `res/js/consts.js`, under a heading per responsibility. A value both sides use has the same name in both. Error codes: `src/api_error.rs`; page names: `res/js/html-files.js` |
| Enums and data structs | One file per responsibility under `src/types/` (for example `src/types/category.rs`) |
| Rust tests | `unit_tests/` beside the module (for example `src/services/unit_tests/category.rs`), attached with `#[cfg(test)] #[path = "unit_tests/<module>.rs"] mod tests;` so private functions stay testable. No new tests inside a production file |
| JS tests | `tests/frontend/`; per-screen tests in `tests/frontend/pages/` |

- Long explanations of a value or field go on its definition, not where it is used.
- A service struct (`XxxService`) and its methods stay in the service file, and JS screen state stays in the screen script.
- Local variables stay in their function. Never move one to a shared or global variable to tidy up. If it is hard to follow, give it a better name or split the function.

### Magic numbers and positions

- Limits, codes, durations and positions get a named constant. 0, 1 and arithmetic that explains itself (12 months, 7 days) are exempt.
- Read DB columns by name (`row.get("ROLE")`, not `row.get(3)`). Find DOM elements by id (not `items[3]`).
- Codes that form a set (roles, rounding types) are an enum in Rust rather than loose numbers.

---

## Splitting files

Count code lines (no blank lines, comments or inline test module). The same limits apply to Rust and JavaScript.

| Size | File | Function |
|------|------|----------|
| Consider a split | over 500 | over 60 |
| Split before adding a feature | over 800 | over 100 |

Size only says when to look. **Where to cut is decided by responsibility**:

- **Split** parts that change for different reasons, use different tables or screens, or already sit under separate headings. If describing the file takes an "and", it is two files.
- **Keep together** what calls each other or shares private state. A good cut leaves few names to export and no circular import.
- **Do not split** by line count alone (`part2`, `utils`, `misc`), a single algorithm that reads top to bottom, or a file that only lists definitions (`sql_queries.rs`, `consts.rs`, `types/`): those are searched, not read.
- **Test files** over 1,000 lines are split by the feature tested, along the same lines as the production file.

### How to split

| What | How |
|------|-----|
| Service | `src/services/transaction.rs` keeps the struct and shared helpers; each file under `src/services/transaction/` holds one `impl TransactionService` block |
| Tauri commands | One file per responsibility under `src/commands/`; `src/lib.rs` keeps only startup and registration |
| Screen script | `<screen>.js` keeps startup and state; `<screen>-<part>.js` (form, list, filter) get what they need as arguments |

A split commit only moves code. Renames and behaviour changes go in another commit, and all tests pass before and after.

---

## Rust

### Error handling

```rust
// ✓ Good - return a Result
pub async fn get_user(&self, user_id: i64) -> Result<UserInfo, UserManagementError> {
    // ...
}

// ✗ Bad - unwrap in production code
let user = query.fetch_one(&pool).await.unwrap();
```

### Tauri commands

- Write commands in the file for their responsibility under `src/commands/`, and register them in `src/lib.rs`.
- Take the logged-in user's ID from the session (`get_session_user_id`), never from the frontend. Check administrator-only operations with `require_admin_session`.
- Commands whose errors the screen must tell apart return `ApiError` (`src/api_error.rs`). The frontend picks the i18n message from its `code`.

```rust
#[tauri::command]
pub async fn get_shops(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::shop::Shop>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::shop::get_shops(db.pool(), user_id, include_disabled).await
}
```

### SQL

All SQL is a constant in `src/sql_queries.rs`, and values are always passed as parameters. Never build a string that embeds a value.

```rust
// src/sql_queries.rs
pub const CATEGORY2_UPDATE: &str = r#"
UPDATE CATEGORY2
SET CATEGORY2_NAME = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ?
"#;

// In the service
sqlx::query(sql_queries::CATEGORY2_UPDATE)
    .bind(name)
    .bind(user_id)
    .bind(category1_code)
    .bind(category2_code)
    .execute(&self.pool)
    .await?;
```

For a LIKE search, escape the text with `src/services/like_escape.rs` and write `LIKE ? ESCAPE '\'` in the SQL.

A schema change needs a migration in `src/db.rs` as well as the change in `res/sql/dbaccess.sql`, so existing databases get the new shape too.

---

## JavaScript

### ES Modules

```javascript
// ✓ Good
import { showToast } from './toast.js';

// ✗ Bad
import { showToast } from './toast';
```

### Async code and error messages

Wrap `invoke` and other async calls in try/catch and show the failure on screen. Do not show the backend's English message as it is: pick the i18n message from the error's `code`.

```javascript
// ✓ Good
async function deleteShop(shopId) {
    try {
        await invoke('delete_shop', { shopId });
    } catch (error) {
        // formatApiError (res/js/master-crud.js) picks the i18n text from the code
        showToast(i18n.t('shop_mgmt.failed_to_delete') + ': ' + formatApiError(error), { variant: 'error' });
    }
}
```

Ask for confirmation with `confirmDialog` (`res/js/confirm-dialog.js`), not `confirm()`.

---

## Validation

- Change the frontend and backend checks together. This applies to every field, not only the 16-character password.
- Limits live in `src/consts.rs` and `res/js/consts.js` under the same name (for example `MIN_PASSWORD_LENGTH`, `MAX_NAME_LEN`).
- Count characters (code points). Rust: `.chars().count()`; JavaScript: `[...text].length`. `.len()` (bytes in Rust) and `.length` (UTF-16 units in JavaScript) make the two sides disagree on Japanese text and emoji.
- Shared backend checks are in `src/validation.rs`.

---

## Tests

### Test names

| Language | Form |
|----------|------|
| Rust | `should_{result}_when_{condition}` |
| Jest | `'should ... when ...'` |

New tests use this form. Existing names such as `test_...` or `[ID] description` are renamed a few at a time, without changing what the tests do.

Write tests in AAA order: Arrange, Act, Assert.

### Locations and shared helpers

- Rust: locations as in [Where definitions live](#where-definitions-live). For shared setup use `src/unit_tests/test_helpers.rs` and `src/unit_tests/validation_tests.rs`.
- Jest: start the real screen with `tests/frontend/pages/_page-harness.js`. Checks shared by several screens go in a helper beside the tests that use them (for example `tests/frontend/pages/_user-self-edit-checks.js`).
- For a bug fix, write a failing test first, then fix.
- Counts are not written here. See [BACKEND_TEST_INDEX](../../../testing/en/BACKEND_TEST_INDEX.md) and [FRONTEND_TEST_INDEX](../../../testing/en/FRONTEND_TEST_INDEX.md).

---

## Automatic checks

When you work with Claude Code, the hooks in `.claude/settings.json` check the following automatically. People can run the same checks with `.claude/hooks/run-checks.sh`.

| When | What |
|------|------|
| Before an edit or a commit | Stopped while `main` is checked out |
| Right after an edit | JS / JSON / shell syntax, duplicate RESOURCE_ID |
| End of a turn (when related files changed) | clippy (`unwrap_used` and naming), `cargo test`, Jest (`tests/frontend/project-rules.test.js`: SQL and import rules, ja/en text for every i18n key, JS naming, where constants, types and tests live, split limits), documentation matching the code |

Hardcoded strings, abbreviations and magic numbers are not detected. Reviews catch those.

When a check fails, fix the cause. Never skip, delete or loosen a test, or raise a number in `project-rules.test.js`. Lower the number when you move a definition to its place. What runs is set in `.claude/checks.conf`; how the hooks work is in `.claude/hooks/README.md`.

---

## Database file

- Files live in `~/.kakeibon/`: the common file `KakeiBonCommon.sqlite3` (`COMMON_DB_FILE_NAME` in `src/consts.rs`) and each user's `users/<USER_ID>.sqlite3` (`src/user_database.rs`). Never use other names such as `kakeibo.db`.
- To look inside the common file, use `db.sh` at the repository root.

```bash
./db.sh "SELECT USER_ID, NAME, ROLE FROM USERS;"
```

---

## Documentation

- The policy is in [DOCUMENTATION_POLICY](DOCUMENTATION_POLICY.md). User-facing documents exist in Japanese and English with the same heading structure.
- Write dates in Japan time (JST).
- When code changes, fix the related documents in the same PR. Which documents are related, and how to check them, is in the docs-sync skill (`.claude/skills/docs-sync/SKILL.md`).
- Avoid writing values that change often, such as counts and versions. Link to where they are kept instead.

---

## Related documents

- [CLAUDE.md](../../../../CLAUDE.md) - the authoritative rules
- [Developer guide](DEVELOPER_GUIDE.md)
- [Development setup](../setup/DEVELOPMENT_SETUP.md)
- [Test overview](../../../testing/en/TEST_OVERVIEW.md)
- [Security design](../../../design/SECURITY_DESIGN_en.md)
