# Developer Guide

**Last Updated**: 2026-12-31 JST

## Overview

The starting point for anyone joining KakeiBon development. The rules themselves live in `CLAUDE.md` at the repository root and in the specialist documents; this page points to them.

---

## Project overview

- A Tauri v2 household budget desktop app (Rust + plain JavaScript + SQLite)
- Japanese and English. Every screen text comes from the i18n resources
- Tested on Linux and Windows. macOS is untested
- MIT license
- Versions and dependencies are in `Cargo.toml`, `package.json` and `tests/frontend/package.json` (not copied into documents)

The overall design is in the [architecture design](../design/ARCHITECTURE_en.md), the role of each file in the [project structure](../../../../.ai-context/architecture/PROJECT_STRUCTURE.md).

---

## Development environment

The steps are in the [development setup](../../ja/setup/DEVELOPMENT_SETUP.md) (Japanese). In short:

- Install Rust with `rustup`. The required version is `rust-version` in `Cargo.toml`
- Use a Node.js version that matches `engines` in `package.json`
- Linux needs the WebKitGTK development packages

---

## Common commands

```bash
cargo tauri dev                    # Run for development
cargo test                         # Rust tests
cd tests/frontend && npm test      # Screen tests (Jest)
./scripts/run-all-tests.sh         # Both, as CI runs them
python3 .claude/skills/docs-sync/scripts/docs_check.py   # Docs match the code
./scripts/check-release-docs.sh    # Versions and dates agree
./scripts/check-release.sh         # Pre-release checks
cargo tauri build                  # Release build
```

To see a screen change, restart the app rather than reloading a browser.

---

## Rules

`CLAUDE.md` lists them. The main ones:

- All work happens on the `dev` branch. `main` is for releases only
- All SQL lives in `src/sql_queries.rs` and runs as prepared statements
- No `unwrap()` in production Rust code
- JavaScript imports include the `.js` extension
- Screen texts come from the i18n resources. Check the highest RESOURCE_ID before adding one (`/i18n-add`)
- Input is validated with the same rules on the screen and in the backend
- Commit messages are English, `type(scope): description`
- Naming, where definitions live and when to split a file are also in `CLAUDE.md`

See the [coding standards](CODING_STANDARDS_en.md) for details.

---

## Automatic checks

Most rules are checked without anyone having to remember them.

| When | What | Configured in |
|------|------|---------------|
| End of a Claude Code turn | clippy, Rust and Jest tests, the documentation check (only those related to the changed files) | `.claude/checks.conf` |
| Push to a feature branch, pull request to dev | clippy and tests | `.github/workflows/feature-branch-test.yml` |
| Pull request | The documentation check | `.github/workflows/docs-check.yml` |

`tests/frontend/project-rules.test.js` checks rules such as where SQL lives and naming, inside Jest.

---

## Common tasks

| Task | How |
|------|-----|
| Add a command | Write it in `src/commands/<area>.rs` and register it in `generate_handler!` in `src/lib.rs`. Add a section to the API reference in both languages |
| Change a table | [Database migration guide](DATABASE_MIGRATION.md) |
| Add a text | [Translation guide](translation-guide.md), `/i18n-add` |
| Release | `/release`. Align the three version files (`Cargo.toml`, `tauri.conf.json`, `package.json`) and include the `Cargo.lock` change |
| Update documents | The `docs-sync` skill (`.claude/skills/docs-sync/SKILL.md`) |

---

## Tests

- Rust: in `unit_tests/` beside each module. Shared helpers are in `src/unit_tests/test_helpers.rs`
- Screens: `tests/frontend/`. `pages/` loads the real HTML and screen modules
- When fixing a bug, write a failing test first

See the [test overview](../../../testing/en/TEST_OVERVIEW.md) for details.

---

## Related documents

- [Documentation index](../../../INDEX_en.md)
- [Architecture design](../design/ARCHITECTURE_en.md)
- [API reference](../api/API_COMMON.md)
- [Database design](../design/DATABASE_DESIGN_en.md)
- [Coding standards](CODING_STANDARDS_en.md)
- [Contributing](../../../../CONTRIBUTING_en.md)
