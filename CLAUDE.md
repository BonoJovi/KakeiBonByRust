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
| End of a turn | If related files changed: clippy `unwrap_used` (rule 6), `cargo test`, Jest (`project-rules.test.js`: rules 5 and 7, and ja/en text exists for every i18n key; hardcoded strings are not detected) |

- When a check fails, fix the cause. Never skip, delete or loosen a test, or raise a number in `project-rules.test.js`, to get past it
- Run them by hand: `.claude/hooks/run-checks.sh [rust|frontend]`
- What runs is set in `.claude/checks.conf`; how the hooks work: `.claude/hooks/README.md`

## Working Practices

- **Bug fix**: write a failing test first, then fix
- **Validation**: change the frontend and the backend together (rule 10 applies to every field)
- **Schema change**: existing databases must migrate too, in `src/db.rs`, not only `res/sql/dbaccess.sql`
- **New Tauri command**: register it in `src/lib.rs`
- **GUI check**: use the `testing-kakeibon-gui` skill; tests do not cover how a screen looks

## Key Constants

```
ROLE_ADMIN = 0, ROLE_USER = 1, MIN_PASSWORD_LENGTH = 16
DB: ~/.kakeibon/KakeiBonDB.sqlite3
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
