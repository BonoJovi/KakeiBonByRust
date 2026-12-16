# [Book] KakeiBon (Household Budget App)

<div align="center">

> **A Modern Household Budget App with Focus on Readability and Usability**

[![Version](https://img.shields.io/badge/Version-2.9.0-blue)](https://github.com/BonoJovi/KakeiBonByRust/releases/tag/v2.9.0)
[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-v2.11.1-blue.svg)](https://tauri.app/)
[![Tests](https://img.shields.io/badge/tests-1254%20passing-brightgreen.svg)](#test-results)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[[J][P] Japanese Version](README_ja.md) | [[Globe] Bilingual README](README.md)

</div>

---

## [Love] Message from Developer

<div style="border: 3px solid #4a90e2; padding: 20px; margin: 20px 0; background-color: #f8f9fa; font-size: 1.1em;">

### To All Beloved KakeiBon Users

Thank you for your continued interest in KakeiBon.
I'm BonoJovi (Yoshihiro NAKAHARA), the project initiator.

**We have officially released Ver.2.9.0!**

Ver.2.9.0 is the Fable-5 review rollup. Fifteen fixes across three surfaces (money / date correctness, transactional atomicity, and i18n) plus two user-visible additions: administrators can now edit other users, and a transfer whose FROM and TO accounts are identical is refused instead of silently double-counting. Money inputs now explicitly reject decimals, locale commas, and full-width digits; the aggregation banner no longer leaks Japanese "指定なし" onto the English UI; product autocomplete matches `%` and `_` literally; and the recurring-rule modal's date defaults respect the browser's local timezone so a pre-09:00 JST session no longer shows yesterday's date.

Key changes:

- **Referenced masters are refused deletion and guided to disable**: accounts, shops, manufacturers, and products can no longer be deleted while any of the following names them. You get a toast saying *"Cannot delete this X because it is still used by Y. Disable it instead."*
  - **Accounts**: transactions (FROM/TO) and recurring rules (FROM/TO)
  - **Shops**: transactions and recurring rules
  - **Manufacturers**: products (disabled products still count as a reference)
  - **Products**: transaction details
- **Unused masters still delete the same way**: nothing changes if the row is not referenced anywhere — the delete button still performs a logical delete. Only the "referenced but you tried to delete anyway" case changes.
- **Cross-user references do NOT block your delete**: masters are user-scoped, so a same-name / same-id row belonging to another user does not affect your delete (this is a safety enhancement — your own actions stay free).

Under the hood:

- A shared delete-lock guard (`ApiError::in_use`) is added across all four masters — same pattern everywhere
- Reference presence is checked with `SELECT EXISTS(...)` early-termination SQL
- Test total: 535 → 551 (+16), all passing. Each master pins both "referenced → refused" and "cross-user reference → still succeeds"

If you would like to use the stable release version, please refer to the [main branch](https://github.com/BonoJovi/KakeiBonByRust/tree/main).

The dev branch you are currently viewing is the development version, where we are working on features for the next release.
If you want to try the latest features early, please use this dev branch.

We welcome messages via GitHub issues or email, whether it's words of encouragement or suggestions for features you'd like to see in the future — any feedback is appreciated.

Thank you for your continued support of KakeiBon.

**2026-08-26 (JST) Written by Yoshihiro NAKAHARA**

</div>

---

## [Bookmark] Table of Contents

- [[WIP] Development Status](#-development-status)
- [[Chart] Repository Statistics](#-repository-statistics)
- [[Books] Legacy Version](#-legacy-version)
- [✨ Key Features](#-key-features)
- [[Rocket] Current Features](#-current-features)
- [[PC] Technology Stack](#-technology-stack)
- [[Package] Installation](#-installation)
- [[Test] Test Results](#-test-results)
- [[Books] Documentation](#-documentation)
- [[Handshake] Contributing](#-contributing)
- [[Doc] License](#-license)
- [[Star] Development Roadmap](#-development-roadmap)

---

## [WIP] Development Status

**[Fire] Actively Under Development**

Development is progressing smoothly, and we strive to update daily!

**Project Started**: 2025-10-22 (JST)  
**Last Updated**: 2026-01-26 (JST)

> **[Robot] AI-Assisted Development**  
> This project's source code and documentation are **100% generated** with the assistance of generative AI (GitHub Copilot, Claude), supervised and reviewed by the developer. This demonstrates the potential of AI-assisted development.
> 
> [Chart] **[See AI Development Metrics & Quality Analysis →](docs/etc/AI_DEVELOPMENT_METRICS.md)**

<!-- STATS_START -->
## [Chart] Repository Statistics

<div align="center">

### [TrendUp] Daily Traffic

![Daily Traffic Stats](docs/stats_graph_daily.png)

### [Chart] Cumulative Traffic

![Cumulative Traffic Stats](docs/stats_graph_cumulative.png)

| Metric | Count |
|--------|-------|
| [Eye]️ **Total Views** | **660** |
| [Package] **Total Clones** | **214** |

*Last Updated: 2025-11-30 12:09 UTC*

</div>
<!-- STATS_END -->

---

## [Books] Legacy Version

**Looking for the stable Lazarus/Free Pascal version?**

[Point] **[KakeiBon (Original)](https://github.com/BonoJovi/KakeiBon)** - Ready to use now!

The original KakeiBon is a **fully functional household budget app** ready to use right now!

**Key Differences:**
- ✅ **Stable & Production-Ready**
- [Package] **Pre-built Binaries Available** ([Releases](https://github.com/BonoJovi/KakeiBon/releases/))
- [J][P] **Japanese Interface Only**
- [Desktop]️ **Linux & Windows Support**
- [Text] **Large Fonts & Accessibility**

**Why Rust Version?**

This Rust rewrite offers:
- ⚡ **Better Performance**
- [Lock] **Enhanced Security** (Argon2 + AES-256-GCM)
- [Globe] **Full Multilingual Support**
- [Art] **Modern Architecture**
- [Crystal] **Future Expandability**

[Idea] **Try both and choose what works best for you!**

---

## ✨ Key Features

### [Art] NOT Vibe Coding
Built with **proper planning and documentation first**, not vibes

### [User] Clear User-First Policy
Every feature is designed with **explicit user needs and usability** in mind

### [Text] Large, Easy-to-Read Text
Designed with high visibility in mind - comfortable for long-term use

### [Build]️ Enterprise-Grade Architecture
**Session-Based Authentication** throughout all 52 API functions

- [Key] **Secure Session Management**
- [Users] **User Isolation**
- ✅ **Zero Hardcoded User IDs**
- [Test] **527 Tests (100% Pass)**

### [Target] Intuitive User Interface
Simple and clear UI that anyone can master quickly

### ♿ Accessibility Support
- **Font Size Adjustment**: Small/Medium/Large/Custom (10-30px)
- **Keyboard Navigation**: Fully supported
- **Focus Indicators**: Clear visual feedback

### [Globe] Multilingual Support
Switch between Japanese and English seamlessly

### [Lock] Strong Security
- Argon2id password hashing
- AES-256-GCM data encryption
- Role-based access control

---

## [Rocket] Current Features

| Feature | Description | Status |
|---------|-------------|--------|
| [Key] **Session Management** | In-memory session state management | ✅ Complete |
| [Money] **Category Management** | Hierarchical category system (Major/Middle/Minor) | ✅ Complete |
| [Users] **User Management** | Multi-user support (Admin/General) | ✅ Complete |
| [Bank] **Account Management** | Account master data management | ✅ Complete |
| [Shop] **Shop Management** | Shop master data management | ✅ Complete |
| [Factory] **Manufacturer Management** | Manufacturer master data with IS_DISABLED feature | ✅ Complete |
| [Package] **Product Management** | Product master data with manufacturer linkage | ✅ Complete |
| [World] **Multilingual** | Dynamic language switching (JP/EN) - 992 resources | ✅ Complete |
| [Fix] **Customization** | Font size, language preferences | ✅ Complete |
| [Note] **Transaction Management** | Header-level CRUD, filters, pagination | ✅ Complete |
| [Receipt] **Transaction Details** | CRUD operations with smart tax calculation, automatic rounding detection | ✅ Complete |
| [Chart] **Reports** | Monthly/annual summaries, graphs | [WIP] In Progress |

---

## [PC] Technology Stack

| Category | Technology | Details |
|----------|------------|---------|
| **Frontend** | Vanilla JavaScript + HTML5 + CSS3 | ES6 Modules |
| **Backend** | Rust + Tauri | v2.8.5 |
| **Database** | SQLite | WAL mode |
| **Security** | Argon2id + AES-256-GCM | Password hashing + Data encryption |
| **Testing** | Jest + Cargo Test | 1013 tests passing (Rust: 390, JS: 623) |
| **i18n Resources** | JSON-based | 984 resources (505 unique keys, 2 languages) |
| **Code Lines** | Total | ~49,789 lines (Rust: 20,173, JS: 11,796, HTML: 4,011, CSS: 6,683, SQL: 7,126) |

---

## [Package] Installation

### Windows: Installing a Release

1. Download `KakeiBon_x.y.z_x64-setup.exe` (or `KakeiBon_x.y.z_x64_en-US.msi`) from the [Releases page](https://github.com/BonoJovi/KakeiBonByRust/releases/latest). Download it only from this page.
2. Run the downloaded file.
3. If Windows shows **"Windows protected your PC"** (SmartScreen), click **"More info"**, then **"Run anyway"**.

The installer is not code-signed, so Windows shows this warning for it. The warning does not mean that a problem was found in the file.

To build from source instead, see below.

### Prerequisites
- Rust 1.70+ (Install via [rustup](https://rustup.rs/))
- Node.js 20+ (for Tauri CLI and the frontend tests)
- SQLite3 native library
  - **Windows**: Download and install from [sqlite.org](https://www.sqlite.org/download.html)
    - Download `sqlite-dll-win-x64-*.zip` (64-bit DLL)
    - Extract `sqlite3.dll` to `C:\Windows\System32\` (or add to PATH)
  - **macOS**: Pre-installed (or install via Homebrew: `brew install sqlite3`)
  - **Linux**: Install via package manager
    - Ubuntu/Debian: `sudo apt-get install libsqlite3-dev`
    - Fedora/RHEL: `sudo dnf install sqlite-devel`
    - Arch: `sudo pacman -S sqlite`

### Build & Run

```bash
# Clone repository
git clone https://github.com/BonoJovi/KakeiBonByRust.git
cd KakeiBonByRust

# Run in development mode
cargo tauri dev

# Production build
cargo tauri build
```

---

## [Test] Test Results

```
Backend (Rust):       390 passing ✅
Frontend (JavaScript): 623 passing ✅
Total Tests:          1013 passing ✅
Success Rate:         100%
```

**Recent Improvements**:
- ✅ **Test Coverage Expansion** (2026-05-19)
  - Total test count increased from 800 to 973 tests
  - Backend tests expanded from 201 to 350 tests (recurring rule logic + bounded-field validation)
  - Frontend tests expanded from 599 to 623 tests (toast component + validation coverage)

**Test Count Methodology**:
- **Current count (973)**: Counts only actual executable test cases (Rust: 350, JavaScript: 623)
- **Methodology**: Industry-standard test counting (test() and it() blocks only)
- **Note**: Test count increases reflect actual new test implementations, not measurement changes

See [Test Overview](docs/testing/en/TEST_OVERVIEW.md) for details

---

## [Books] Documentation

### [Book] Documentation Index
- [Files]️ **[Complete Documentation Index](docs/INDEX_en.md)** - Quick access to all documentation

### [Target] Getting Started

#### Installation & Setup
- [Package] **[Setup Guide](docs/user/en/SETUP_GUIDE.md)** - How to install the app

#### User Manual
- [Book] **[User Manual](docs/user/en/USER_MANUAL_en.md)** - How to use features
- [Fix] **[Troubleshooting](docs/user/en/TROUBLESHOOTING.md)** - Problem resolution guide

---

### [Man]‍[PC] For Developers

#### Design Documents
- [Build]️ **[Architecture](docs/design/ARCHITECTURE.md)** - System architecture overview (Japanese only)
- [Lock] **[Security Design](docs/design/SECURITY_DESIGN_en.md)** - Security implementation
- [Cabinet]️ **[Database Design](docs/developer/en/design/DATABASE_DESIGN_en.md)** - DB schema and ER diagrams
- [Art] **[UI Design](docs/design/en/UI_DESIGN_en.md)** - User interface design

#### Development Guides
- [Rocket] **[Development Setup](docs/developer/ja/setup/DEVELOPMENT_SETUP.md)** - Setting up dev environment (Japanese only)
- [Note] **[Coding Standards](docs/developer/en/guides/CODING_STANDARDS_en.md)** - Code style guide
- [Test] **Testing Documentation**
  - [Book] **[Test Overview](docs/testing/en/TEST_OVERVIEW.md)** - Test strategy and execution guide
  - [BlueBook] **[Backend Test Index](docs/testing/en/BACKEND_TEST_INDEX.md)** - Complete Rust test list (350 tests)
  - [GreenBook] **[Frontend Test Index](docs/testing/en/FRONTEND_TEST_INDEX.md)** - Complete JavaScript test list (623 tests)

#### API Documentation
- [Link] **[Common API](docs/developer/en/api/API_COMMON.md)** - Auth, session, i18n
- [Users] **[User Management API](docs/developer/en/api/API_USER.md)** - User CRUD operations
- [Folder] **[Category Management API](docs/developer/en/api/API_CATEGORY.md)** - Hierarchical category management
- [Money] **[Transaction Management API](docs/developer/en/api/API_TRANSACTION.md)** - Transaction data management
- [Bank] **[Account Management API](docs/developer/en/api/API_ACCOUNT.md)** - Account master management
- [Office] **[Master Data API](docs/developer/en/api/API_MASTER_DATA.md)** - Shops, manufacturers, products
- [Chart] **[Aggregation API](docs/developer/en/api/API_AGGREGATION.md)** - Reports and statistics
- ⚙️ **[Settings API](docs/developer/en/api/API_SETTINGS.md)** - User settings management

---

### [List] Project Information
- [Users] **[Project Participants](docs/etc/PROJECT_PARTICIPANTS.md)** - Contributors list
- [Chart] **[AI Development Metrics](docs/etc/AI_DEVELOPMENT_METRICS.md)** - AI-assisted development analysis

---

## [Handshake] Contributing

Contributions are welcome!

1. Fork this repository
2. Create a feature branch  
   `git checkout -b feature/AmazingFeature`
3. Commit your changes  
   `git commit -m 'Add some AmazingFeature'`
4. Push to the branch  
   `git push origin feature/AmazingFeature`
5. Open a Pull Request

See [CONTRIBUTING.md](CONTRIBUTING.md) for details

---

## [Doc] License

This project is licensed under the terms in the [LICENSE](LICENSE) file.

---

## [Star] Development Roadmap

- [x] User management
- [x] Category management
- [x] Multilingual support
- [x] Accessibility features
- [x] Transaction management
- [x] Monthly/annual reports
- [ ] Data export (CSV)
- [ ] Backup & restore

---

<div align="center">

**Made with ❤️ and Rust**

[Report Bug](https://github.com/BonoJovi/KakeiBonByRust/issues) · [Request Feature](https://github.com/BonoJovi/KakeiBonByRust/issues)

</div>
