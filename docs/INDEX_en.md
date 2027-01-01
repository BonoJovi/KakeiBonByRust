# KakeiBon by Rust Documentation Index

**Last Updated**: 2026-12-31 JST

A list of the KakeiBon by Rust documentation. The Japanese version is [INDEX_ja.md](INDEX_ja.md).

---

## Table of Contents

- [For Users](#for-users)
- [For Developers](#for-developers)
- [API Reference](#api-reference)
- [Design](#design)
- [Testing](#testing)
- [Screen Quick Reference](#screen-quick-reference)
- [Historical Records](#historical-records)
- [Keeping the Docs in Step with the Code](#keeping-the-docs-in-step-with-the-code)
- [Other](#other)

---

## For Users

| Document | Description |
|----------|-------------|
| [Installation Guide](user/en/INSTALLATION_GUIDE.md) | How to install on each OS |
| [Setup Guide](user/en/SETUP_GUIDE.md) | From installing to starting your budget |
| [Quick Start Guide](user/en/QUICK_START_GUIDE.md) | Your first transaction in five minutes |
| [User Manual](user/en/USER_MANUAL_en.md) | Every feature explained |
| [Aggregation User Guide](user/en/AGGREGATION_USER_GUIDE.md) | Daily, weekly, monthly, yearly and period aggregation |
| [FAQ](user/en/FAQ.md) | Common questions |
| [Troubleshooting](user/en/TROUBLESHOOTING.md) | Solving problems |

---

## For Developers

| Document | Description |
|----------|-------------|
| [Development Setup](developer/en/setup/DEVELOPMENT_SETUP.md) | Rust, Tauri CLI, Node.js and building |
| [Developer Guide](developer/en/guides/DEVELOPER_GUIDE.md) | How work is done, automatic checks, where files go |
| [Coding Standards](developer/en/guides/CODING_STANDARDS_en.md) | Naming, where definitions live, splitting files, how to write Rust and JavaScript |
| [Database Migration Guide](developer/en/guides/DATABASE_MIGRATION.md) | Steps for changing the schema |
| [Translation Guide](developer/en/guides/translation-guide.md) | Adding or changing screen text (Japanese and English) |
| [Documentation Policy](developer/en/guides/DOCUMENTATION_POLICY.md) | Rules for writing and syncing docs (bilingual) |

The project's rules are kept in [CLAUDE.md](../CLAUDE.md) at the repository root.

---

## API Reference

The Tauri commands the frontend calls. Every registered command is on one of these pages (the [automatic check](#keeping-the-docs-in-step-with-the-code) makes sure).

| Document | Contents | Main screens |
|----------|----------|--------------|
| [Common API](developer/en/api/API_COMMON.md) | Calling conventions, error shape, sessions, translations, encryption | All screens |
| [Authentication and Setup API](developer/en/api/API_AUTH.md) | Registering the administrator and general users, login | index.html |
| [User Management API](developer/en/api/API_USER.md) | Adding, editing and deleting users | user-management.html |
| [Category API](developer/en/api/API_CATEGORY.md) | The three category levels | category-management.html |
| [Account API](developer/en/api/API_ACCOUNT.md) | Accounts and templates | account-management.html |
| [Transaction API](developer/en/api/API_TRANSACTION.md) | Headers, details, scheduled transactions, cancellations, recalculation | transaction-management.html, transaction-detail-management.html |
| [Recurring Rule API](developer/en/api/API_RECURRING.md) | Recurring rules and generating scheduled transactions | recurring-rule.html |
| [Master Data API](developer/en/api/API_MASTER_DATA.md) | Shops, manufacturers, products | shop / manufacturer / product-management.html |
| [Aggregation API](developer/en/api/API_AGGREGATION.md) | Aggregation, dashboard, account balances | aggregation*.html, dashboard.html |
| [Settings API](developer/en/api/API_SETTINGS.md) | Language, font size, aggregation start days | All screens (menu), user-management.html |

---

## Design

| Document | Description |
|----------|-------------|
| [Architecture](developer/en/design/ARCHITECTURE_en.md) | Overall structure, modules, data flow |
| [Database Design](developer/en/design/DATABASE_DESIGN_en.md) | Every table's definition and indexes |
| [Security Design](design/SECURITY_DESIGN_en.md) | Authentication, passwords, encryption |
| [UI Design](design/en/UI_DESIGN_en.md) | How the screens are built |

---

## Testing

| Document | Description |
|----------|-------------|
| [Test Overview](testing/en/TEST_OVERVIEW.md) | Kinds of tests and how to run them |
| [Test Design](testing/en/TEST_DESIGN.md) | How to write tests |
| [Backend Test Index](testing/en/BACKEND_TEST_INDEX.md) | Rust tests (partial) |
| [Frontend Test Index](testing/en/FRONTEND_TEST_INDEX.md) | Jest test files |

---

## Screen Quick Reference

| Screen | API | For users |
|--------|-----|-----------|
| Login and initial setup (index.html) | [Authentication](developer/en/api/API_AUTH.md) | [Initial Setup](user/en/USER_MANUAL_en.md#initial-setup) |
| User Management (user-management.html) | [User Management](developer/en/api/API_USER.md), [Settings](developer/en/api/API_SETTINGS.md) | [User Management](user/en/USER_MANUAL_en.md#user-management) |
| Category Management (category-management.html) | [Category](developer/en/api/API_CATEGORY.md) | [Category Management](user/en/USER_MANUAL_en.md#category-management) |
| Account Management (account-management.html) | [Account](developer/en/api/API_ACCOUNT.md) | [Account Management](user/en/USER_MANUAL_en.md#account-management) |
| Shop, Manufacturer and Product Management | [Master Data](developer/en/api/API_MASTER_DATA.md) | [Shop Management](user/en/USER_MANUAL_en.md#shop-management) |
| Transaction Management (transaction-management.html) | [Transaction](developer/en/api/API_TRANSACTION.md) | [Transaction Management](user/en/USER_MANUAL_en.md#transaction-management) |
| Transaction Details (transaction-detail-management.html) | [Transaction](developer/en/api/API_TRANSACTION.md) | [Adding Transaction Details](user/en/USER_MANUAL_en.md#adding-transaction-details) |
| Recurring Rule (recurring-rule.html) | [Recurring Rule](developer/en/api/API_RECURRING.md) | [Recurring Rules](user/en/USER_MANUAL_en.md#recurring-rules) |
| Aggregation (aggregation*.html) | [Aggregation](developer/en/api/API_AGGREGATION.md) | [Aggregation User Guide](user/en/AGGREGATION_USER_GUIDE.md) |
| Dashboard (dashboard.html) | [Aggregation](developer/en/api/API_AGGREGATION.md) | [Dashboard](user/en/USER_MANUAL_en.md#dashboard) |

---

## Historical Records

Records of past work. Parts of them differ from the current code. Each page says "Historical record" at the top.

- **Screen implementation guides**: [User Management UI](developer/en/guides/USER_MANAGEMENT_UI.md), [Category Management UI](developer/en/guides/CATEGORY_MANAGEMENT_UI.md), [Account Management UI](developer/en/guides/ACCOUNT_MANAGEMENT_UI.md), [Transaction Management UI](developer/en/guides/TRANSACTION_MANAGEMENT_UI.md), [Transaction Management UI V2](developer/en/guides/TRANSACTION_MANAGEMENT_UI_V2.md), [IS_DISABLED Implementation Guide](developer/en/guides/IS_DISABLED_IMPLEMENTATION_GUIDE.md), [Frontend Design Phase 4](developer/en/guides/FRONTEND_DESIGN_PHASE4.md), [Input Screens Implementation](developer/en/guides/INPUT_SCREENS_IMPLEMENTATION.md)
- **Feature implementation records**: [I18N Implementation](developer/en/guides/I18N_IMPLEMENTATION.md), [I18N Resources](developer/en/guides/I18N_RESOURCES.md), [Dynamic Language Menu](developer/en/guides/DYNAMIC_LANGUAGE_MENU.md), [Font Size](developer/en/guides/font-size-implementation.md), [Settings Management](developer/en/guides/SETTINGS_MANAGEMENT.md), [User Management](developer/en/guides/USER_MANAGEMENT.md), [Encryption Management](developer/en/guides/ENCRYPTION_MANAGEMENT.md), [Database Configuration](developer/en/guides/DATABASE_CONFIGURATION.md)
- **Detailed design**: [Transaction Design V2](design/architecture/TRANSACTION_DESIGN_V2.md), [Session Management Spec](design/architecture/session-management-spec.md), [Tax Calculation Logic](design/architecture/tax-calculation-logic.md)
- **Requirements and decisions**: [Transaction Requirements](design/requirements/TRANSACTION_REQUIREMENTS.md), [Design Issues and Fixes](design/decisions/DESIGN_ISSUES_AND_FIXES.md)
- **Test results**: [Test Results](testing/en/TEST_RESULTS.md), [Session Management Test Report](testing/en/session-management-test-report.md)
- **Security alerts**: [Dependabot Alert #1](security/alerts/dependabot-alert-1-glib.md)

---

## Keeping the Docs in Step with the Code

An automatic check keeps the documentation from drifting away from the code.

- **The checker**: `python3 .claude/skills/docs-sync/scripts/docs_check.py check`. It finds broken links, files named that do not exist, commands missing from the API reference, tables missing from the database design, Japanese and English pages whose headings differ, and more
- **When it runs**: On every pull request in CI (`.github/workflows/docs-check.yml`), and at the end of each Claude Code turn (`docs` in `.claude/checks.conf`)
- **The procedure**: The `docs-sync` skill for Claude Code ([SKILL.md](../.claude/skills/docs-sync/SKILL.md)). KakeiBon's own settings are in [docs-sync.json](docs-sync.json)
- **The rules**: [Documentation Policy](developer/en/guides/DOCUMENTATION_POLICY.md)

---

## Other

| Document | Description |
|----------|-------------|
| [Project Participants](etc/PROJECT_PARTICIPANTS.md) | Developers and contributors |
| [AI Development Metrics](etc/AI_DEVELOPMENT_METRICS.md) | Statistics on AI-assisted development |
| [Accessibility Indicators](etc/ACCESSIBILITY_INDICATORS.md) | Accessibility status |
| [Root README](../README.md) | The project's front page |
| [English README](../README_en.md) | English navigation |
| [CHANGELOG](../CHANGELOG.md) | Change history |
| [CONTRIBUTING](../CONTRIBUTING_en.md) | How to contribute |
| [CODE_OF_CONDUCT](../CODE_OF_CONDUCT.md) | Code of conduct |
