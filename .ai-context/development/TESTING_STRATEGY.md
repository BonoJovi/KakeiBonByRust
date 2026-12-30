# KakeiBon - Testing Strategy

**Last Updated**: 2026-12-31 JST
**Purpose**: How KakeiBon is tested, and what runs automatically
**Keywords**: testing strategy, テスト戦略, cargo test, Jest, jsdom, unit_tests, latent_audit, page harness, hooks, CI, TDD, regression test, テスト駆動開発
**Related**: `CLAUDE.md` (rules), `docs/testing/en/TEST_OVERVIEW.md` (human-facing overview), `.claude/hooks/README.md` (hooks)

Test counts change with every PR and are not kept here. Run the suites to see them.

---

## What Runs Automatically

| When | What | Set in |
|------|------|--------|
| After an edit (Claude Code) | JS / JSON / shell syntax, duplicate i18n RESOURCE_ID | `.claude/checks.conf` (`on_edit`) |
| End of a Claude Code turn, if related files changed | `rust`: clippy (`unwrap_used`, naming) + `cargo test`; `frontend`: Jest; `docs`: the docs check | `.claude/checks.conf` (`suite`) |
| Push to a feature branch | clippy, `cargo test`, Jest | `.github/workflows/feature-branch-test.yml` |
| Pull request to `dev` / `main` | The docs check | `.github/workflows/docs-check.yml` |

Run by hand: `.claude/hooks/run-checks.sh [rust|frontend|docs]`, or `./scripts/run-all-tests.sh` for both test suites as CI does.

When a check fails, fix the cause. Never skip, delete or loosen a test, or raise a number in `tests/frontend/project-rules.test.js`, to get past it.

---

## Backend (Rust)

### Where tests live

- **Unit tests**: `unit_tests/<module>.rs` beside the module, attached with
  `#[cfg(test)] #[path = "unit_tests/<module>.rs"] mod tests;` so private functions stay testable.
  No new tests inside a production file.
- **Latent audit tests**: `latent_audit/<module>.rs` beside the module (for example `src/services/latent_audit/`), attached the same way. They pin down fixes for issues found in the latent audit.
- **Shared helpers**: `src/unit_tests/test_helpers.rs` (test databases and users).
- **Validation suites**: `src/unit_tests/validation_tests.rs` holds reusable suites that each field's tests call.

### Naming

`should_{result}_when_{condition}`, for example `should_reject_when_password_has_15_characters`.

### Running

```bash
cargo test                      # all
cargo test validation           # by name
cargo test -- --nocapture       # with output
```

Linux needs the GTK / WebKit development packages to build (see `docs/developer/en/setup/DEVELOPMENT_SETUP.md`).

---

## Frontend (JavaScript)

### Jest + jsdom

Run with `cd tests/frontend && npm test`. Tests boot the real page module, not a copy of its rules:

```javascript
// tests/frontend/pages/index-setup-validation.test.js
const { invoke } = mockPageModules(jest, { keepMenu: true, invoke: (cmd) => ... });
loadPageBody('index.html');
await import('../../../res/js/menu.js');
await bootPage();

test('should refuse with the right message and not register when the password has 15 characters', async () => {
    // fill in #admin-setup-form and dispatch submit
    expect(document.getElementById('setup-message').textContent).toBe('error.password_too_short');
    expect(callsOf(invoke, 'register_admin')).toHaveLength(0);
});
```

- `tests/frontend/pages/_page-harness.js`: boots a real page with mocked Tauri, i18n and session
- `tests/frontend/pages/*.test.js`: tests on the real screens
- `tests/frontend/project-rules.test.js`: project rules (SQL only in `sql_queries.rs`, `.js` in imports, ja/en text for every i18n key, naming, file size limits, definitions in their place)
- Full list: `docs/testing/en/FRONTEND_TEST_INDEX.md` (the docs check fails if a test file is missing from it)

Naming: `'should ... when ...'`.

### What tests do not cover

How a screen looks. For that, use the `testing-kakeibon-gui` skill and check in the running app.

---

## Practices

1. **Bug fix**: write a failing test first, then fix
2. **New feature**: write the tests with it, backend and frontend together when both change
3. **Validation**: change the frontend and the backend together, and test both
4. **Refactoring and file splits**: all tests pass before and after; a split commit only moves code

### Test data

- **ASCII for length boundaries**: one character is one unit everywhere, so the boundary is plain to read. Both sides count characters (code points), not UTF-16 units or bytes; see `CONVENTIONS_OVERVIEW.md`
- **Multi-byte text for character support**: Japanese and emoji, to check that names and passwords accept them

---

## Security Checks Covered by Tests

- Passwords are hashed with Argon2id and never stored or logged in plain text
- All SQL is in `src/sql_queries.rs` as prepared statements (enforced by `project-rules.test.js`)
- Non-admin users cannot reach admin features; users cannot reach other users' data
