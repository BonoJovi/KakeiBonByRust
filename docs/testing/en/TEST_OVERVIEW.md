# Test Overview

**Last Updated**: 2026-12-31 JST

## Overview

The big picture of KakeiBon's tests. Test counts change all the time, so they are not written here: running the tests prints them.

---

## Kinds of tests

| Kind | Location | Tool | What it covers |
|------|----------|------|----------------|
| Rust unit tests | `unit_tests/` beside each module | `cargo test` | Services, commands, migrations, validation |
| Latent-bug regression tests | `src/latent_audit/`, `src/services/latent_audit/` | `cargo test` (filtered by `scripts/run-latent-audit-tests.sh`) | Bugs found by the audit stay fixed |
| Screen tests | `tests/frontend/pages/` | Jest + jsdom | Load the real HTML and screen modules, operate them and check the result |
| Shared module tests | `tests/frontend/*.test.js` | Jest | Parts such as tax arithmetic, dates and modals |
| Project rules | `tests/frontend/project-rules.test.js` | Jest | Where SQL lives, imports, naming, file size |

Shared Rust helpers:

- `src/unit_tests/test_helpers.rs`: test database setup (`setup_test_db`, `create_test_admin`, ...)
- `src/unit_tests/validation_tests.rs`: password test suites reused by several modules

---

## Running tests

```bash
./scripts/run-all-tests.sh          # Rust and Jest (as CI does)
cargo test                          # All Rust tests
cargo test services::account        # One module
cargo test should_reject -- --nocapture   # By name, with output
cd tests/frontend && npm install    # Once
cd tests/frontend && npm test       # All Jest tests
cd tests/frontend && npm test -- pages/recurring-rule   # By file name
```

Run Jest with `npm test`, not `npx jest`: it adds `--experimental-vm-modules` for ES modules. The supported Node.js versions are in `engines` of `tests/frontend/package.json`.

---

## When tests run by themselves

| When | What | Configured in |
|------|------|---------------|
| End of a Claude Code turn | Tests related to the changed files | `.claude/checks.conf` |
| Push to a feature branch, pull request to dev | clippy, Rust and Jest tests | `.github/workflows/feature-branch-test.yml` |

---

## Adding tests

### Rust

Tests do not go in the production file but in `unit_tests/<module>.rs` beside it. The end of the production file attaches them like this, so private functions stay testable:

```rust
#[cfg(test)]
#[path = "unit_tests/account.rs"]
mod tests;
```

Name tests `should_<result>_when_<condition>`. When fixing a bug, write a failing test first.

### JavaScript

Test the real screen, not a copy of its rules. Boot the page with `tests/frontend/pages/_page-harness.js`, fill in the form, submit it, and check the message shown and the commands sent to `invoke`.

```javascript
// tests/frontend/pages/new-screen.test.js
import { jest } from '@jest/globals';
import { mockPageModules, loadPageBody, bootPage, flush, callsOf } from './_page-harness.js';

const { invoke } = mockPageModules(jest, {
    invoke: (cmd) => (cmd === 'save_something' ? 1 : null),
});

loadPageBody('new-screen.html');
await import('../../../res/js/new-screen.js');
await bootPage();

test('should show the required message and not save when the name is blank', async () => {
    document.getElementById('name').value = '   ';
    document.getElementById('new-form').dispatchEvent(
        new Event('submit', { cancelable: true, bubbles: true })
    );
    await flush(10);

    const nameError = document.getElementById('name').parentElement.querySelector('.validation-error');
    expect(nameError.textContent).toBe('validation.required');
    expect(callsOf(invoke, 'save_something')).toHaveLength(0);
});
```

Checks shared by several screens go in a helper next to the tests that use them (e.g. `pages/_user-self-edit-checks.js`). Name tests `'should ... when ...'`.

### Test indexes

List the main tests in the [backend test index](BACKEND_TEST_INDEX.md) and the [frontend test index](FRONTEND_TEST_INDEX.md). Listing every test is not required. When a listed test is renamed or moved, the `docs-sync` check reports it.

---

## Related documents

- [Test design](TEST_DESIGN.md)
- [Backend test index](BACKEND_TEST_INDEX.md)
- [Frontend test index](FRONTEND_TEST_INDEX.md)
- [Developer guide](../../developer/en/guides/DEVELOPER_GUIDE.md)
