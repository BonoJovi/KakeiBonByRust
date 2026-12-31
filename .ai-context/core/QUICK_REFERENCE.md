# KakeiBon - Quick Reference

**Version**: v2.10.0 | **Status**: Released
**Last Updated**: 2026-12-31 JST

The version line and the date above are checked by `scripts/check-release-docs.sh` at release time. The stack versions below are checked against `Cargo.toml` by the docs check (`docs/docs-sync.json`, `values`).

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Framework | Tauri v2.13.1 |
| Backend | Rust 1.96+ |
| Frontend | Vanilla JS/HTML/CSS (ES modules) |
| Database | SQLite (sqlx 0.8.6) |
| Security | Argon2id password hashes, AES-256-GCM for registered fields |

## Features

- User management (one administrator, general users with separate data)
- Categories in three levels (major fixed; medium and minor bilingual)
- Accounts, shops, manufacturers, products
- Transactions with details, scheduled transactions and cancellations
- Recurring rules that generate scheduled transactions
- Aggregation (daily, weekly, monthly, yearly, period) with per-user period start days
- Dashboard charts and header total recalculation with rollback
- Japanese and English, switchable at run time

## Tests

Counts change with every PR, so they are not kept here. Run `./scripts/run-all-tests.sh`; see `.ai-context/development/TESTING_STRATEGY.md`.

## Project Links

- **GitHub**: https://github.com/BonoJovi/KakeiBonByRust
- **GitHub Projects**: https://github.com/users/BonoJovi/projects/5
