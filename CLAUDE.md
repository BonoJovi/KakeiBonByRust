# KakeiBon Project Context

## Project

- **Type**: Tauri v2 desktop app (Rust backend + Vanilla JS frontend + SQLite)
- **Purpose**: Household budget app (家計簿) with bilingual support (JP/EN)
- **Version**: see `Cargo.toml` (not repeated here, so it cannot go stale)
- **Branch**: `dev` for development, `main` for releases
- **Size**: 60,000+ lines. Search for the symbol first; do not read the large files (`src/services/transaction.rs`, `src/sql_queries.rs`, `src/lib.rs`) whole

## Essential Rules

1. **All code changes on `dev` branch** — merge to `main` for releases only
2. **Bilingual**: All user-facing text via i18n (never hardcode strings)
3. **i18n RESOURCE_ID**: Always check MAX ID before adding — `INSERT OR IGNORE` silently skips duplicates (use `/i18n-add`)
4. **Release**: Edit 3 version files manually (Cargo.toml, tauri.conf.json, package.json); `Cargo.lock` is the 4th, rewritten automatically by `cargo build` — stage the diff. Then run `check-release-docs.sh` and `check-release.sh` (use `/release`)
5. **SQL**: All queries in `src/sql_queries.rs`, prepared statements only
6. **No `unwrap()` in production Rust** — always use `Result<T, E>`
7. **ES Modules**: Include `.js` extension in imports
8. **Commit messages**: English, conventional format `type(scope): description`
9. **Tauri app**: Tell user to "restart app" not "reload browser"
10. **Password**: Min 16 chars, validated in both frontend and backend

## Automatic Checks

Hooks in `.claude/settings.json` enforce these automatically:

| When | What |
|------|------|
| Before an edit or `git commit` | Blocked while `main` is checked out (rule 1). Files changed through the shell are only stopped at the commit |
| After an edit | JS / JSON / shell syntax, duplicate RESOURCE_ID (rule 3) |
| End of a turn | If related files changed: clippy `unwrap_used` (rule 6) and Rust naming style, `cargo test`, Jest (`project-rules.test.js`: rules 5 and 7, ja/en text for every i18n key, JS naming style, no new constants, types or Rust tests outside their place, no file growing past the split limit). Hardcoded strings, abbreviations and magic numbers are not detected |

- When a check fails, fix the cause. Never skip, delete or loosen a test, or raise a number in `project-rules.test.js`, to get past it. Lower the number when you move something to its place
- Run them by hand: `.claude/hooks/run-checks.sh [rust|frontend]`
- What runs is set in `.claude/checks.conf`; how the hooks work: `.claude/hooks/README.md`

## Naming

| What | Rust | JavaScript |
|------|------|------------|
| Function, variable, argument | `snake_case` | `camelCase` |
| Struct, enum, class | `PascalCase` | `PascalCase` |
| Constant | `UPPER_SNAKE_CASE` | `UPPER_SNAKE_CASE` |
| File | `snake_case.rs` | `kebab-case.js` |

- **Same thing, same word**: before naming something, search for the word already in use. Request and response fields match the DB column name
- **No private abbreviations**: `category1_code`, not `cat1_code` or `c2`. Fine to shorten: `id`, `db`, `tx`, `i18n`, `lang`, `e` (caught error), `_dt` (timestamp column), JS `Btn` / `El` suffixes for DOM elements
- **A digit in a name** is only for a domain term (`category1` to `category3` are the category levels). Never number variables to tell them apart (`data1`, `data2`): say what differs
- **Functions start with a verb**: `get`, `add`, `update`, `delete`, `validate`; JS also `handle` (event), `setup` (attach listeners), `load` (fetch and show), `render` (draw), `init` (not `initialize`)
- **Booleans** read as yes/no: `is_`, `has_`, `can_`, `should_`
- **Units** go in the name when the type does not show them: `DEBOUNCE_MS`, `MAX_NAME_LEN`
- **SQL constants**: `{TABLE_OR_SCOPE}_{ACTION}`, such as `CATEGORY2_UPDATE`; test-only ones start with `TEST_`
- **Tests**: `should_{result}_when_{condition}` in Rust, `'should ... when ...'` in Jest

## Where Definitions Live

New definitions go here. Existing ones elsewhere move during refactoring, not as a side effect of other work.

| What | Where |
|------|-------|
| SQL | `src/sql_queries.rs`, under its service's heading |
| Constants | `src/consts.rs` / `res/js/consts.js`, under a heading per responsibility. A value both sides use has the same name in both. Error codes: `src/api_error.rs`; page names: `res/js/html-files.js` |
| Enums and data structs | `src/types/<responsibility>.rs`, such as `types/transaction.rs` (create it when first needed) |
| Rust tests | `unit_tests/<module>.rs` beside the module, attached with `#[cfg(test)] #[path = "unit_tests/<module>.rs"] mod tests;` so private functions stay testable. No new tests inside a production file |
| JS tests | `tests/frontend/`, screens in `tests/frontend/pages/` |

- **No magic numbers**: limits, codes, durations and positions get a named constant. Exempt: 0, 1 and arithmetic that explains itself (12 months, 7 days)
- **No positions**: read DB columns by name (`row.get("ROLE")`, not `row.get(3)`) and find DOM elements by id, not `items[3]`
- **Codes that form a set** (roles, rounding types) are an enum in Rust rather than loose numbers
- **Long comments** about a value or field go on its definition, not where it is used
- **Local variables stay in their function.** Never move one to a shared or global variable to tidy up. If it needs explaining, give it a better name or split the function
- A service struct (`XxxService`) and its methods stay in the service file, and so does JS screen state

## When to Split a File

Count code lines: no blank lines, comments or inline test module. The same limits apply to Rust and JavaScript.

| Size | File | Function |
|------|------|----------|
| Consider a split | over 500 | over 60 |
| Split before adding a feature | over 800 | over 100 |

Size only says when to look. **Where to cut is decided by responsibility**:

- **Split when** parts change for different reasons, use different tables or screens, or already sit under separate section headings. If describing the file takes an "and", it is two files
- **Keep together** what calls each other or shares private state. A good cut leaves few names to export and no circular import
- **Do not split** by line count alone (`part2`, `utils`, `misc`), a single algorithm that reads top to bottom, or a file that only lists definitions (`sql_queries.rs`, `consts.rs`, `types/`): those are searched, not read
- **Test files**: over 1,000, split by the feature tested, along the same lines as the production file

How to split:

- **Service**: `services/transaction.rs` keeps the struct and shared helpers; `services/transaction/<part>.rs` each hold an `impl TransactionService` block
- **Tauri commands**: from `lib.rs` to `src/commands/<responsibility>.rs`; `lib.rs` keeps startup and registration
- **Screen script**: `<screen>.js` keeps startup and state; `<screen>-<part>.js` (form, list, filter) get what they need as arguments
- **Separate commits**: a split only moves code. Renames and behaviour changes go in another commit, and all tests pass before and after

## Working Practices

- **Bug fix**: write a failing test first, then fix
- **Validation**: change the frontend and the backend together (rule 10 applies to every field)
- **Schema change**: existing databases must migrate too, in `src/db.rs`, not only `res/sql/dbaccess.sql`
- **New Tauri command**: register it in `src/lib.rs`
- **GUI check**: use the `testing-kakeibon-gui` skill; tests do not cover how a screen looks

## Key Constants

```
ROLE_ADMIN = 0, ROLE_USER = 1, MIN_PASSWORD_LENGTH = 16
DB: ~/.kakeibon/KakeiBonCommon.sqlite3 (common) + ~/.kakeibon/users/<USER_ID>.sqlite3 (per user, SQLCipher)
```

## Commands

```bash
cargo tauri dev          # Development
cargo test               # Backend tests
cd tests/frontend && npm test # Frontend tests (Jest)
./scripts/run-all-tests.sh  # Both, as CI does
./scripts/check-release-docs.sh  # Versions and dates agree
./scripts/check-release.sh  # Pre-release verification
```

## On-Demand Context

Load with `@` when needed:
- Architecture: `@.ai-context/architecture/PROJECT_STRUCTURE.md`
- Conventions (detailed): `@.ai-context/development/archive/CONVENTIONS_DETAILED.md`
- Testing: `@.ai-context/development/TESTING_STRATEGY.md`
- i18n details: `@.ai-context/workflows/I18N_MANAGEMENT.md`
