# Architecture Design

**Last Updated**: 2026-12-31 JST

## Overview

KakeiBon is a Tauri v2 desktop app. Screens are HTML with plain JavaScript (ES modules), the logic is Rust, and the data lives in one SQLite file. It uses no network: everything runs on the local computer.

The role of each file is in the [project structure](../../../../.ai-context/architecture/PROJECT_STRUCTURE.md), the commands in the [API reference](../api/API_COMMON.md), and the tables in the [database design](./DATABASE_DESIGN_en.md).

---

## Layers

```
Screens     res/*.html, res/js/*.js
              │ invoke('command_name', { args })   Tauri IPC
Commands    src/commands/<area>.rs     check session and permission, call a service
              │
Services    src/services/<area>.rs     business rules, SQL from src/sql_queries.rs
              │ sqlx
Data        ~/.kakeibon/KakeiBonCommon.sqlite3 (shared) and users/<USER_ID>.sqlite3 (per user, encrypted)
```

| Layer | Rules |
|-------|-------|
| Screens | One HTML file per screen. Shared parts (menu, modals, texts) are shared modules in `res/js/`. Input is checked with the same rules as the backend |
| Commands | The user comes from the session (`commands::get_session_user_id`), never from an argument. Administrator-only commands check the role here |
| Services | One file per area, split into `services/<area>/` when large. Data structs in `src/types/`, constants in `src/consts.rs` |
| Data | All SQL is in `src/sql_queries.rs` and runs as prepared statements |

---

## Startup

`run` in `src/lib.rs` goes through these steps.

1. Connect to the database (WAL, foreign keys on for each connection)
2. Run `res/sql/dbaccess.sql` to create tables and seed data
3. Run the migrations in `src/db.rs` in order (bringing an existing database up to date)
4. Create the services and gather them in `AppState`
5. Register the commands with `generate_handler!` and open the login screen (`index.html`)

See the [database design](./DATABASE_DESIGN_en.md#what-happens-at-startup) for the tables and migrations.

---

## Authentication and session

- There is one administrator and any number of general users. With no user, the app shows administrator registration; with no general user, it shows general user registration
- Passwords have at least 16 characters, and only their Argon2id hash is stored
- The logged-in user is kept in memory in `SessionState`. It is gone when the app closes, and it never times out
- Temporary state across screens (the screen to return to, the selected category 1, a half-filled modal) also lives in the session

---

## Errors

- Most commands fail with `ApiError { code, message, entity }` (`src/api_error.rs`). The screen uses `code` to choose a message in the display language
- Some commands, such as the session, I18n, settings and aggregation ones, fail with a string
- Production code never calls `unwrap()`: errors are returned as `Result`

The codes are listed in the [Common API](../api/API_COMMON.md#error-format).

---

## Internationalization

- Screen texts are in the `I18N_RESOURCES` table and are refreshed from `res/sql/dbaccess.sql` at every start
- `i18n.js` loads every text of the current language and fills the elements with a `data-i18n` attribute. Switching the language also redraws the lists on screen
- Category names are in `CATEGORY*_I18N`, per user and per language
- The language and font size are saved in `~/.kakeibon/KakeiBon.json`

---

## Security

| Subject | Method |
|---------|--------|
| Passwords | Argon2id hash |
| Data file encryption | Each user's file is encrypted with SQLCipher. The key is random per user; the common file stores it only wrapped with the password and sealed with the administrator's public key. See [Security Design](../../../design/SECURITY_DESIGN_en.md#data-file-encryption) |
| Field encryption | Old mechanism. Fields would be registered in `ENCRYPTED_FIELDS`, but none is, and it will be removed |
| SQL | Prepared statements only |
| Data separation | Every query and update is filtered by `USER_ID` |
| Screens | User input is HTML-escaped before display (`escape-html.js`) |

See the [security design](../../../design/SECURITY_DESIGN_en.md) for details.

---

## Tests and automatic checks

| Kind | Location | Run |
|------|----------|-----|
| Rust unit tests | `unit_tests/` beside each module | `cargo test` |
| Screen tests | `tests/frontend/` (Jest; `pages/` loads the real screens) | `cd tests/frontend && npm test` |
| Project rules | `tests/frontend/project-rules.test.js` | With Jest |
| Docs match the code | `.claude/skills/docs-sync/` | `python3 .claude/skills/docs-sync/scripts/docs_check.py` |

GitHub Actions runs the tests on pushes to feature branches and pull requests to dev, and the documentation check on pull requests. When working with Claude Code, `.claude/checks.conf` also runs them at the end of each turn.

---

## Related documents

- [Project structure](../../../../.ai-context/architecture/PROJECT_STRUCTURE.md)
- [API reference](../api/API_COMMON.md)
- [Database design](./DATABASE_DESIGN_en.md)
- [Security design](../../../design/SECURITY_DESIGN_en.md)
- [Developer guide](../guides/DEVELOPER_GUIDE.md)
