# AI Context: KakeiBon Project Structure

**Purpose**: Find the right file without reading the whole codebase.
**Kept in sync by**: the `docs-sync` skill. `docs/docs-sync.json` makes the check fail when a source file below is added or removed without updating this page.
**Related**: @core/QUICK_REFERENCE.md, @development/TESTING_STRATEGY.md, @workflows/I18N_MANAGEMENT.md

Versions and test counts are not repeated here, so they cannot go stale: the version is in `Cargo.toml`, dependencies in `Cargo.toml` and `tests/frontend/package.json`.

---

## Layers

```
res/*.html + res/js/*.js        screens (Vanilla JS, ES modules)
        │  invoke('command_name', { camelCaseArgs })
src/lib.rs                      startup, state, command registration
src/commands/<area>.rs          Tauri commands: read the session, call a service
src/services/<area>.rs          business rules and SQL execution
src/sql_queries.rs              every SQL statement
        │  sqlx
~/.kakeibon/KakeiBonCommon.sqlite3   SQLite (WAL, foreign keys on): users and keys
~/.kakeibon/users/<USER_ID>.sqlite3  SQLCipher, one per user: that user's data
```

- A command takes the user from the session (`commands::get_session_user_id`), never from an argument.
- Errors: most commands return `ApiError { code, message, entity }` (`src/api_error.rs`); the screen chooses the text by `code`.
- The API is documented per area in `docs/developer/{ja,en}/api/`, the tables in `docs/developer/{ja,en}/design/DATABASE_DESIGN*.md`.

---

## Backend: `src/`

| File | Responsibility |
|------|----------------|
| `main.rs` | Calls `app_lib::run` |
| `lib.rs` | Startup: database, migrations, services, `AppState`, `generate_handler!` |
| `db.rs` | Connection, `dbaccess.sql` at startup, migrations of existing databases, `get_db_path` |
| `sql_queries.rs` | All SQL constants, grouped by service (`{TABLE}_{ACTION}`; test-only ones start with `TEST_`) |
| `consts.rs` | Constants grouped by responsibility (roles, tax codes, limits). Mirrors `res/js/consts.js` |
| `api_error.rs` | `ApiError` and the error codes |
| `validation.rs` | Shared input checks (password, username, lengths) |
| `security.rs` | Argon2id password hashing |
| `crypto.rs` | AES-256-GCM encryption |
| `database_key.rs` | Keys of the per-user encrypted databases (wrap with password, seal for admin, recovery code) |
| `user_database.rs` | Each user's encrypted database (`users/<USER_ID>.sqlite3`): create at registration, open at login |
| `legacy_database.rs` | Upgrade from the single `KakeiBonDB.sqlite3`: copy the users at startup, move each user's rows at their first login, delete the old file when all have moved |
| `settings.rs` | `~/.kakeibon/KakeiBon.json` (language, font size) |

### `src/commands/`

One file per area. Each command checks the session and permission, then calls the service.

| File | Commands |
|------|----------|
| `mod.rs` | `get_session_user_id` and shared helpers |
| `auth.rs` | Setup checks, admin and first user registration, login, DB check, password validation |
| `user.rs` | User list, create, rename, password change and reset, delete |
| `session.rs` | Session user and screen state |
| `settings.rs` | Language, font size, user settings |
| `period.rs` | Aggregation period settings and month bounds |
| `i18n.rs` | Translations and language names |
| `encryption.rs` | Encrypted field registry |
| `window.rs` | Window size and position, fcitx, quit |
| `category.rs` | Category tree and category 2/3 edits |
| `account.rs` | Accounts, templates, balances |
| `shop.rs`, `manufacturer.rs`, `product.rs` | Master data |
| `transaction.rs` | Transaction list, headers, cancel, delete, scheduled confirmation |
| `transaction_detail.rs` | Details and total recalculation |
| `aggregation.rs` | Monthly, daily, weekly, period, yearly aggregation |
| `recurring.rs` | Recurring rules |

### `src/services/`

| File | Responsibility |
|------|----------------|
| `auth.rs` | Registration and login |
| `user_management.rs` | User CRUD, re-encryption on password change |
| `session.rs` | In-memory session |
| `i18n.rs` | Text lookup with Japanese fallback |
| `encryption.rs` | Field encryption, key derivation per user |
| `category.rs` | `CategoryService` and shared helpers |
| `category/tree.rs`, `category/edit.rs`, `category/order.rs` | Tree reading, add and rename, ordering and hiding |
| `account.rs` | Accounts and balances |
| `master_data.rs` | Query helpers shared by the master services |
| `shop.rs`, `manufacturer.rs`, `product.rs` | Master data, product suggestions |
| `like_escape.rs` | Escaping of `%` and `_` in search text |
| `key_store.rs` | Key tables of the common database (per-user database keys, administrator keys, password reset record) |
| `transaction.rs` | `TransactionService` and shared helpers |
| `transaction/header.rs` | Header save, update, cancel |
| `transaction/detail.rs` | Detail CRUD |
| `transaction/list.rs` | Filtered, paged list |
| `transaction/memo.rs` | Memo reuse |
| `transaction/totals.rs` | Recommended totals, bulk recalculation and restore |
| `aggregation.rs` | Aggregation entry points |
| `aggregation/request.rs`, `aggregation/sql.rs` | Request validation and period bounds, SQL building |
| `recurring.rs` | Recurring rule save, list, delete |
| `recurring/dates.rs`, `recurring/columns.rs` | Occurrence dates, rule columns |
| `holiday.rs` | Japanese holidays and the holiday shift |
| `period.rs` | Month and year arithmetic for periods |

### `src/types/`

Enums and data structs, one file per service (`types/transaction.rs` belongs to `services/transaction.rs`): `account.rs`, `aggregation.rs`, `auth.rs`, `category.rs`, `crypto.rs`, `database_key.rs`, `encryption.rs`, `holiday.rs`, `i18n.rs`, `key_store.rs`, `manufacturer.rs`, `master_data.rs`, `mod.rs`, `product.rs`, `recurring.rs`, `security.rs`, `session.rs`, `settings.rs`, `shop.rs`, `transaction.rs`, `user_database.rs`, `user_management.rs`.

### Rust tests

- `unit_tests/<module>.rs` beside each module (`src/unit_tests/`, `src/commands/unit_tests/`, `src/services/unit_tests/`), attached with `#[path]`.
- Shared helpers: `src/unit_tests/test_helpers.rs` (test database) and `src/unit_tests/validation_tests.rs` (reusable validation suites).
- `src/latent_audit/`, `src/services/latent_audit/`: regression tests from the latent-bug audit (`scripts/run-latent-audit-tests.sh`).

---

## Frontend: `res/`

### Screens

| Screen | HTML | Main scripts |
|--------|------|--------------|
| Login, first-run setup | `index.html` | `login-fit.js`, `login-ime.js`, `admin-recovery.js` |
| Dashboard | `dashboard.html` | `dashboard.js`, `dashboard-charts.js`, `header-recalc.js` |
| Users | `user-management.html` | `user-management.js`, `user-management-reset-log.js` |
| Categories | `category-management.html` | `category-management.js`, `category-management-actions.js` |
| Accounts | `account-management.html` | `account-management.js` |
| Shops, manufacturers, products | `shop-management.html`, `manufacturer-management.html`, `product-management.html` | `shop-management.js`, `manufacturer-management.js`, `product-management.js`, `master-crud.js` |
| Transactions | `transaction-management.html` | `transaction-management.js`, `transaction-management-modal.js` |
| Transaction details | `transaction-detail-management.html` | `transaction-detail-management.js`, `transaction-detail-autocomplete.js`, `detail-tax-calc.js` |
| Recurring rules | `recurring-rule.html` | `recurring-rule.js` |
| Aggregation | `aggregation.html` (monthly), `aggregation-daily.html`, `aggregation-weekly.html`, `aggregation-period.html`, `aggregation-yearly.html` | `aggregation.js`, `aggregation-daily.js`, `aggregation-weekly.js`, `aggregation-period.js`, `aggregation-yearly.js`, `aggregation-common.js` |

Each screen has a stylesheet of the same name in `res/css/`, plus the shared `menu.css`, `indicators.css` and `confirm-dialog.css`.

### Shared scripts

| File | Responsibility |
|------|----------------|
| `consts.js` | Constants shared with `src/consts.rs` |
| `html-files.js` | Page file names |
| `i18n.js` | Loads translations, fills `data-i18n` elements |
| `menu.js` | Menu bar, navigation, logout, auth errors |
| `admin-recovery.js` | Login page: recovery code shown once after setup, administrator password reset with the code |
| `language-menu.js`, `font-size.js` | Language and font size menus |
| `session.js` | Session and screen state helpers |
| `modal.js`, `modal-utils.js` | Modal dialogs, focus trap |
| `confirm-dialog.js` | Confirmation dialog (no native `confirm`) |
| `toast.js`, `indicators.js` | Messages and required/char-count indicators |
| `validation-display.js`, `custom-validity.js` | Field errors |
| `tax-calc.js` | Tax arithmetic shared with the backend rules |
| `parse-amount-strict.js` | Amount parsing |
| `required-accounts.js` | Which accounts a category needs |
| `period.js` | Period bounds from the backend |
| `format-local-date.js` | UTC to local time display |
| `escape-html.js` | HTML escaping |
| `single-flight.js` | Drops a second click while a save runs |
| `window-fit.js` | Window size per screen |

`res/vendor/` holds Chart.js. `res/js/package.json` only marks the folder as ES modules.

### SQL resources

- `res/sql/dbaccess.sql`: tables and seed data run at every start (i18n texts are upserted)
- `res/sql/default_categories_seed.sql`: default categories for a new user

The app does not read the `sql/` folder at the root. It holds old one-off scripts, and `scripts/init_db.sh` still builds a database from its outdated `sql/init/` (see `sql/README.md`).

---

## Frontend tests: `tests/frontend/`

- Jest with jsdom. `pages/` loads the real screen modules against the real HTML (`pages/_page-harness.js`).
- `project-rules.test.js` enforces the project rules (SQL location, imports, naming, file size).

---

## Scripts and CI

- `scripts/run-all-tests.sh`: Rust and Jest, as CI runs them
- `scripts/check-release-docs.sh`, `scripts/check-release.sh`: release checks
- `.github/workflows/feature-branch-test.yml`: tests on pushes and pull requests
- `.github/workflows/docs-check.yml`: documentation check (`docs-sync` skill)
- `.claude/hooks/`, `.claude/checks.conf`: checks that run while Claude Code works
