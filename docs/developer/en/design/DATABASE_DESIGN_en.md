# Database Design

**Last Updated**: 2026-12-31 JST

## Overview

KakeiBon keeps its data in a common file shared by all users and one encrypted file per user. Every file is created with the same tables (`Database::migrate_all`); the common file holds the users and keys, and each user's file holds only that user's budget rows. For the encryption, see [Security Design](../../../design/SECURITY_DESIGN_en.md#data-file-encryption). This document describes the tables the app creates at startup, after every migration has run.

| Item | Value |
|------|-------|
| File | Common: `~/.kakeibon/KakeiBonCommon.sqlite3` (`get_common_db_path` in `src/db.rs`). Per user: `~/.kakeibon/users/<USER_ID>.sqlite3` (`src/user_database.rs`, SQLCipher). The older `KakeiBonDB.sqlite3` (`get_db_path`) stays until the move is done |
| Mode | WAL. Foreign keys are switched on for each connection (`PRAGMA foreign_keys = ON`) |
| Table definitions | `res/sql/dbaccess.sql` (new databases) and `src/db.rs` (migrating existing ones) |
| SQL | All in `src/sql_queries.rs`, run as prepared statements |

### What happens at startup

1. `res/sql/dbaccess.sql` runs as one batch and creates missing tables and seed data (texts, account kinds). Texts are overwritten, so a corrected text also reaches existing databases
2. The migrations in `src/db.rs` run in order. Each does nothing once it has run
   - `migrate_transactions`: gives details USER_ID, CATEGORY1_CODE, AMOUNT_INCLUDING_TAX and PRODUCT_ID (rebuilding the table), and adds IS_SCHEDULED to headers
   - `migrate_recurring`: adds RULE_ID to headers and the holiday locale and week start to USERS, and rebuilds the holiday data
   - `migrate_period_customization`, `migrate_period_holiday_shift`: add the aggregation start-day columns to USERS
   - `migrate_encryption_salt`: adds ENCRYPTION_SALT to USERS and fills it for existing users
   - `migrate_shops_unique`, `migrate_shops_user_id_cascade`: merge duplicate shop names and delete shops together with their user
   - `cleanup_orphan_user_categories`: removes categories of deleted users

When you change a table, add a migration for existing databases to `src/db.rs`, not only a change to `dbaccess.sql`.

### Shared rules

- Almost every table has `USER_ID`, so data is kept apart per user. Commands read and write only the logged-in user's data
- Amounts are whole yen
- Dates and times are strings (`YYYY-MM-DD HH:MM:SS`)
- A master that is no longer used can be hidden with `IS_DISABLED = 1` instead of being deleted
- "Unspecified" is the account code `NONE` for accounts, and NULL for shops and products

---

## Tables

| Table | Contents |
|---|---|
| [USERS](#users-table) | Users and security: Users: one administrator and the general users |
| [ENCRYPTED_FIELDS](#encrypted_fields-table) | Users and security: Fields registered for encryption. Empty by default |
| [CATEGORY1](#category1-table) | Categories: Category 1: EXPENSE, INCOME and TRANSFER for each user |
| [CATEGORY2](#category2-table) | Categories: Category 2 |
| [CATEGORY3](#category3-table) | Categories: Category 3 |
| [ACCOUNT_TEMPLATES](#account_templates-table) | Accounts and masters: Kinds of account. Fixed to CASH, BANK, CREDIT, EMONEY, OTHER and NONE |
| [ACCOUNTS](#accounts-table) | Accounts and masters: Accounts. The code is unique for each user |
| [SHOPS](#shops-table) | Accounts and masters: Shops. The name is unique for each user |
| [MANUFACTURERS](#manufacturers-table) | Accounts and masters: Manufacturers. The name is unique for each user |
| [PRODUCTS](#products-table) | Accounts and masters: Products. The name is unique for each user |
| [MEMOS](#memos-table) | Transactions: Memos of transactions and recurring rules. The same text is shared |
| [TRANSACTIONS_HEADER](#transactions_header-table) | Transactions: Transaction headers, one row per transaction |
| [TRANSACTIONS_DETAIL](#transactions_detail-table) | Transactions: Transaction details, zero or more per header |
| [TRANSACTION_CANCELLATIONS](#transaction_cancellations-table) | Transactions: Pairs of a cancelled expense and its refund (income) |
| [RECALCULATION_JOURNALS](#recalculation_journals-table) | Transactions: What a bulk recalculation of header totals changed, for its rollback |
| [RECURRING_RULES](#recurring_rules-table) | Recurring rules: Recurring rules |
| [RECURRING_RULE_DETAILS](#recurring_rule_details-table) | Recurring rules: Detail template of a recurring rule, one row per rule |
| [HOLIDAYS_STANDARD](#holidays_standard-table) | Holidays: Japanese holidays, rebuilt at every start for five years back to ten years ahead |
| [HOLIDAYS_USER_CUSTOM](#holidays_user_custom-table) | Holidays: Holidays added by a user, used by the holiday shift. No screen adds them yet |
| [I18N_RESOURCES](#i18n_resources-table) | Internationalization: Screen texts in Japanese and English |
| [CATEGORY1_I18N](#category1_i18n-table) | Internationalization: Per-language names of category 1 |
| [CATEGORY2_I18N](#category2_i18n-table) | Internationalization: Per-language names of category 2 |
| [CATEGORY3_I18N](#category3_i18n-table) | Internationalization: Per-language names of category 3 |

---

## Users and security

### USERS table

Users: one administrator and the general users.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_ID | INTEGER | Yes | Primary key. User id |
| NAME | VARCHAR(128) | Yes | Username (unique) |
| PAW | VARCHAR(128) | Yes | Argon2 hash of the password |
| ROLE | INTEGER | Yes | 0=administrator, 1=general user |
| HOLIDAY_LOCALE | TEXT |  | Holiday locale (only JP today) (default 'JP') |
| WEEK_START_DAY | INTEGER |  | First day of the week (unused today) (default 1) |
| MONTH_PERIOD_START_DAY | INTEGER |  | Start day of the monthly period (1-31) (default 1) |
| MONTH_PERIOD_HOLIDAY_SHIFT | INTEGER |  | When the start day is a weekend or holiday: 0=keep, 1=previous business day, 2=next business day (default 0) |
| YEAR_PERIOD_START_MONTH | INTEGER |  | Start month of the yearly period (1-12) (default 1) |
| YEAR_PERIOD_START_DAY | INTEGER |  | Start day of the yearly period (1-31) (default 1) |
| ENCRYPTION_SALT | BLOB |  | 16 random bytes used to derive the encryption key |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- Unique: (NAME)

### ENCRYPTED_FIELDS table

Fields registered for encryption. Empty by default.

| Column | Type | Required | Description |
|---|---|---|---|
| FIELD_ID | INTEGER | Yes | Primary key. Id |
| TABLE_NAME | VARCHAR(128) | Yes | Table name |
| COLUMN_NAME | VARCHAR(128) | Yes | Column name |
| DESCRIPTION | VARCHAR(256) |  | Description |
| IS_ACTIVE | INTEGER | Yes | 1=active (default 1) |
| ENTRY_DT | DATETIME | Yes | Created at |

- Unique: (TABLE_NAME, COLUMN_NAME)

---

## Categories

### CATEGORY1 table

Category 1: EXPENSE, INCOME and TRANSFER for each user.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_ID | INTEGER | Yes | Primary key. Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(64) | Yes | Primary key. Category 1 code (EXPENSE / INCOME / TRANSFER) |
| DISPLAY_ORDER | INTEGER | Yes | Display order |
| CATEGORY1_NAME | VARCHAR(128) | Yes | Name (per-language names are in CATEGORY1_I18N) |
| IS_DISABLED | INTEGER | Yes | 0=enabled, 1=disabled (hidden) (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- Indexes: `idx_category1_disabled` (USER_ID, IS_DISABLED)
- Indexes: `idx_category1_order` (USER_ID, DISPLAY_ORDER)

### CATEGORY2 table

Category 2.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_ID | INTEGER | Yes | Primary key. Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(64) | Yes | Primary key. Category 1 code (EXPENSE / INCOME / TRANSFER) |
| CATEGORY2_CODE | VARCHAR(64) | Yes | Primary key. Category 2 code (e.g. C2_E_1) |
| DISPLAY_ORDER | INTEGER | Yes | Display order |
| CATEGORY2_NAME | VARCHAR(128) | Yes | Name (per-language names are in CATEGORY2_I18N) |
| IS_DISABLED | INTEGER | Yes | 0=enabled, 1=disabled (hidden) (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE), on delete CASCADE
- Indexes: `idx_category2_disabled` (USER_ID, IS_DISABLED)
- Indexes: `idx_category2_order` (USER_ID, CATEGORY1_CODE, DISPLAY_ORDER)
- Indexes: `idx_category2_parent` (USER_ID, CATEGORY1_CODE)

### CATEGORY3 table

Category 3.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_ID | INTEGER | Yes | Primary key. Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(64) | Yes | Primary key. Category 1 code (EXPENSE / INCOME / TRANSFER) |
| CATEGORY2_CODE | VARCHAR(64) | Yes | Primary key. Category 2 code (e.g. C2_E_1) |
| CATEGORY3_CODE | VARCHAR(64) | Yes | Primary key. Category 3 code (e.g. C3_E_1_1) |
| DISPLAY_ORDER | INTEGER | Yes | Display order |
| CATEGORY3_NAME | VARCHAR(128) | Yes | Name (per-language names are in CATEGORY3_I18N) |
| IS_DISABLED | INTEGER | Yes | 0=enabled, 1=disabled (hidden) (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) → CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE), on delete CASCADE
- Indexes: `idx_category3_disabled` (USER_ID, IS_DISABLED)
- Indexes: `idx_category3_order` (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER)
- Indexes: `idx_category3_parent` (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE)

---

## Accounts and masters

### ACCOUNT_TEMPLATES table

Kinds of account. Fixed to CASH, BANK, CREDIT, EMONEY, OTHER and NONE.

| Column | Type | Required | Description |
|---|---|---|---|
| TEMPLATE_ID | INTEGER | Yes | Primary key. Id |
| TEMPLATE_CODE | VARCHAR(50) | Yes | Kind code (unique) |
| TEMPLATE_NAME_JA | TEXT | Yes | Japanese name |
| TEMPLATE_NAME_EN | TEXT | Yes | English name |
| DISPLAY_ORDER | INTEGER |  | Display order |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |

- Unique: (TEMPLATE_CODE)

### ACCOUNTS table

Accounts. The code is unique for each user.

| Column | Type | Required | Description |
|---|---|---|---|
| ACCOUNT_ID | INTEGER | Yes | Primary key. Id |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| ACCOUNT_CODE | VARCHAR(50) | Yes | Account code (upper case). NONE means unspecified |
| ACCOUNT_NAME | TEXT | Yes | Account name |
| TEMPLATE_CODE | VARCHAR(50) | Yes | Kind (ACCOUNT_TEMPLATES.TEMPLATE_CODE) |
| INITIAL_BALANCE | INTEGER |  | Initial balance (yen) (default 0) |
| DISPLAY_ORDER | INTEGER |  | Display order |
| IS_DISABLED | INTEGER |  | 0=enabled, 1=disabled (hidden) (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (TEMPLATE_CODE) → ACCOUNT_TEMPLATES(TEMPLATE_CODE)
- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_accounts_template` (TEMPLATE_CODE)
- Indexes: `idx_accounts_user_order` (USER_ID, DISPLAY_ORDER)
- Indexes: `idx_accounts_user` (USER_ID, ACCOUNT_CODE)
- Unique: (USER_ID, ACCOUNT_CODE)

### SHOPS table

Shops. The name is unique for each user.

| Column | Type | Required | Description |
|---|---|---|---|
| SHOP_ID | INTEGER | Yes | Primary key. Shop (SHOPS.SHOP_ID) |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| SHOP_NAME | TEXT | Yes | Shop name |
| MEMO | TEXT |  | Memo |
| DISPLAY_ORDER | INTEGER | Yes | Display order (default 0) |
| IS_DISABLED | INTEGER |  | 0=enabled, 1=disabled (hidden) (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_shops_user_unique_name` (USER_ID, SHOP_NAME) Unique
- Indexes: `idx_shops_user` (USER_ID, DISPLAY_ORDER)
- Unique: (USER_ID, SHOP_NAME)

### MANUFACTURERS table

Manufacturers. The name is unique for each user.

| Column | Type | Required | Description |
|---|---|---|---|
| MANUFACTURER_ID | INTEGER | Yes | Primary key. Id |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| MANUFACTURER_NAME | TEXT | Yes | Manufacturer name |
| MEMO | TEXT |  | Memo |
| DISPLAY_ORDER | INTEGER | Yes | Display order (default 0) |
| IS_DISABLED | INTEGER |  | 0=enabled, 1=disabled (hidden) (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_manufacturers_user` (USER_ID, DISPLAY_ORDER)
- Unique: (USER_ID, MANUFACTURER_NAME)

### PRODUCTS table

Products. The name is unique for each user.

| Column | Type | Required | Description |
|---|---|---|---|
| PRODUCT_ID | INTEGER | Yes | Primary key. Id |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| PRODUCT_NAME | TEXT | Yes | Product name |
| MANUFACTURER_ID | INTEGER |  | Manufacturer. Set to NULL when the manufacturer is deleted |
| MEMO | TEXT |  | Memo |
| DISPLAY_ORDER | INTEGER | Yes | Display order (default 0) |
| IS_DISABLED | INTEGER |  | 0=enabled, 1=disabled (hidden) (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (MANUFACTURER_ID) → MANUFACTURERS(MANUFACTURER_ID), on delete SET NULL
- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_products_manufacturer` (MANUFACTURER_ID)
- Indexes: `idx_products_user` (USER_ID, DISPLAY_ORDER)
- Unique: (USER_ID, PRODUCT_NAME)

---

## Transactions

### MEMOS table

Memos of transactions and recurring rules. The same text is shared.

| Column | Type | Required | Description |
|---|---|---|---|
| MEMO_ID | INTEGER | Yes | Primary key. Memo (MEMOS.MEMO_ID) |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| MEMO_TEXT | TEXT | Yes | Text (not empty) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_memos_text` (USER_ID, MEMO_TEXT)
- Indexes: `idx_memos_user` (USER_ID)

### TRANSACTIONS_HEADER table

Transaction headers, one row per transaction.

| Column | Type | Required | Description |
|---|---|---|---|
| TRANSACTION_ID | INTEGER | Yes | Primary key. Transaction id |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| SHOP_ID | INTEGER |  | Shop (SHOPS.SHOP_ID) |
| CATEGORY1_CODE | VARCHAR(50) | Yes | Category 1 code (EXPENSE / INCOME / TRANSFER) |
| FROM_ACCOUNT_CODE | VARCHAR(50) | Yes | Source account code. NONE when not used |
| TO_ACCOUNT_CODE | VARCHAR(50) | Yes | Destination account code. NONE when not used |
| TRANSACTION_DATE | DATETIME | Yes | Date and time (YYYY-MM-DD HH:MM:SS) |
| TOTAL_AMOUNT | INTEGER | Yes | Total (yen) |
| TAX_ROUNDING_TYPE | INTEGER |  | Tax rounding: 0=down, 1=half up, 2=up (default 0) |
| TAX_INCLUDED_TYPE | INTEGER | Yes | 0=tax included, 1=tax excluded (default 1) |
| MEMO_ID | INTEGER |  | Memo (MEMOS.MEMO_ID) |
| IS_DISABLED | INTEGER |  | Nothing sets it, so it is always 0 (default 0) |
| IS_SCHEDULED | INTEGER |  | 0=actual, 1=scheduled (default 0) |
| RULE_ID | INTEGER |  | Recurring rule that created it. NULL when entered by hand or after the rule is deleted |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (RULE_ID) → RECURRING_RULES(RULE_ID), on delete SET NULL
- References: (MEMO_ID) → MEMOS(MEMO_ID)
- References: (USER_ID, TO_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- References: (USER_ID, FROM_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- References: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE)
- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_transactions_header_date` (TRANSACTION_DATE)
- Indexes: `idx_transactions_header_category` (CATEGORY1_CODE)
- Indexes: `idx_transactions_header_accounts` (FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE)
- Indexes: `idx_transactions_header_user` (USER_ID, TRANSACTION_DATE)

### TRANSACTIONS_DETAIL table

Transaction details, zero or more per header.

| Column | Type | Required | Description |
|---|---|---|---|
| DETAIL_ID | INTEGER | Yes | Primary key. Detail id |
| TRANSACTION_ID | INTEGER | Yes | Header. Deleted together with the header |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(50) | Yes | Category 1 code, the same as the header |
| CATEGORY2_CODE | VARCHAR(50) |  | Category 2 code (e.g. C2_E_1) |
| CATEGORY3_CODE | VARCHAR(50) |  | Category 3 code (e.g. C3_E_1_1) |
| ITEM_NAME | TEXT | Yes | Item name (not empty) |
| AMOUNT | INTEGER | Yes | Amount without tax (yen) |
| TAX_AMOUNT | INTEGER |  | Tax amount (yen) (default 0) |
| TAX_RATE | INTEGER |  | Tax rate (%) (default 8) |
| AMOUNT_INCLUDING_TAX | INTEGER |  | Amount with tax (yen) |
| PRODUCT_ID | INTEGER |  | Product. Set to NULL when the product is deleted |
| MEMO_ID | INTEGER |  | Memo (MEMOS.MEMO_ID) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (MEMO_ID) → MEMOS(MEMO_ID)
- References: (PRODUCT_ID) → PRODUCTS(PRODUCT_ID), on delete SET NULL
- References: (TRANSACTION_ID) → TRANSACTIONS_HEADER(TRANSACTION_ID), on delete CASCADE

### TRANSACTION_CANCELLATIONS table

Pairs of a cancelled expense and its refund (income).

| Column | Type | Required | Description |
|---|---|---|---|
| CANCELLATION_ID | INTEGER | Yes | Primary key. Id |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| EXPENSE_TRANSACTION_ID | INTEGER | Yes | Cancelled expense (unique) |
| REFUND_TRANSACTION_ID | INTEGER | Yes | Refund (unique) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |

- References: (REFUND_TRANSACTION_ID) → TRANSACTIONS_HEADER(TRANSACTION_ID), on delete CASCADE
- References: (EXPENSE_TRANSACTION_ID) → TRANSACTIONS_HEADER(TRANSACTION_ID), on delete CASCADE
- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_transaction_cancellations_user` (USER_ID)
- Unique: (REFUND_TRANSACTION_ID)
- Unique: (EXPENSE_TRANSACTION_ID)

### RECALCULATION_JOURNALS table

What one bulk recalculation of the header totals changed, so it can be rolled back. It stays inside the user's encrypted database instead of a plain file beside the backup, because it holds amounts.

| Column | Type | Required | Description |
|---|---|---|---|
| BACKUP_NAME | TEXT | Yes | Primary key. File name of the backup taken before the run |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| JOURNAL | TEXT | Yes | The changed headers, before and after (JSON) |
| ENTRY_DT | DATETIME | No | Created at (default CURRENT_TIMESTAMP) |

- References: (USER_ID) → USERS(USER_ID), on delete CASCADE

---

## Recurring rules

### RECURRING_RULES table

Recurring rules.

| Column | Type | Required | Description |
|---|---|---|---|
| RULE_ID | INTEGER | Yes | Primary key. Rule id |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| RULE_NAME | TEXT |  | Rule name |
| PERIOD_UNIT | TEXT | Yes | Cycle unit (DAY / WEEK / MONTH / YEAR) |
| PERIOD_INTERVAL | INTEGER | Yes | Interval (1-999) |
| ANCHOR_DATE | DATE |  | First day for DAY |
| DAY_OF_WEEK | INTEGER |  | Day of the week (1=Monday to 7=Sunday) |
| MONTH_DAY_RULE_TYPE | TEXT |  | How the day of the month is chosen (DAY / DAY_OR_END / END / NTH_WEEKDAY) |
| DAY_OF_MONTH | INTEGER |  | Day (1-31) |
| WEEK_OF_MONTH | INTEGER |  | Week of the month (1-5, 5 is the last) |
| MONTH_OF_YEAR | INTEGER |  | Month for YEAR (1-12) |
| HOLIDAY_SHIFT_TYPE | INTEGER |  | On a weekend or holiday: 0=keep, 1=previous business day, 2=next business day (default 0) |
| START_DATE | DATE | Yes | First date |
| END_DATE | DATE | Yes | Last date |
| SHOP_ID | INTEGER |  | Shop (SHOPS.SHOP_ID) |
| CATEGORY1_CODE | VARCHAR(50) | Yes | Category 1 code (EXPENSE / INCOME / TRANSFER) |
| FROM_ACCOUNT_CODE | VARCHAR(50) | Yes | Source account code. NONE when not used |
| TO_ACCOUNT_CODE | VARCHAR(50) | Yes | Destination account code. NONE when not used |
| TOTAL_AMOUNT | INTEGER | Yes | Total (yen) |
| TAX_ROUNDING_TYPE | INTEGER |  | Tax rounding: 0=down, 1=half up, 2=up (default 0) |
| TAX_INCLUDED_TYPE | INTEGER | Yes | 0=tax included, 1=tax excluded (default 1) |
| MEMO_ID | INTEGER |  | Memo (MEMOS.MEMO_ID) |
| IS_DISABLED | INTEGER |  | Nothing sets it, so it is always 0 (default 0) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID, TO_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- References: (USER_ID, FROM_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- References: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE)
- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_recurring_rules_user` (USER_ID, IS_DISABLED)

### RECURRING_RULE_DETAILS table

Detail template of a recurring rule, one row per rule.

| Column | Type | Required | Description |
|---|---|---|---|
| RULE_DETAIL_ID | INTEGER | Yes | Primary key. Id |
| RULE_ID | INTEGER | Yes | Rule (unique). Deleted together with the rule |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(50) | Yes | Category 1 code (EXPENSE / INCOME / TRANSFER) |
| CATEGORY2_CODE | VARCHAR(50) |  | Category 2 code (e.g. C2_E_1) |
| CATEGORY3_CODE | VARCHAR(50) |  | Category 3 code (e.g. C3_E_1_1) |
| ITEM_NAME | TEXT | Yes | Item name (not empty) |
| AMOUNT | INTEGER | Yes | Amount without tax (yen) |
| TAX_AMOUNT | INTEGER |  | Tax amount (yen) (default 0) |
| TAX_RATE | INTEGER |  | Tax rate (%) (default 8) |
| AMOUNT_INCLUDING_TAX | INTEGER |  | Amount with tax (yen) |
| MEMO_ID | INTEGER |  | Memo (MEMOS.MEMO_ID) |
| ENTRY_DT | DATETIME | Yes | Created at (default datetime('now')) |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (MEMO_ID) → MEMOS(MEMO_ID)
- References: (RULE_ID) → RECURRING_RULES(RULE_ID), on delete CASCADE
- Unique: (RULE_ID)

---

## Holidays

### HOLIDAYS_STANDARD table

Japanese holidays, rebuilt at every start for five years back to ten years ahead.

| Column | Type | Required | Description |
|---|---|---|---|
| STANDARD_HOLIDAY_ID | INTEGER | Yes | Primary key. Id |
| LOCALE | TEXT | Yes | Locale (JP) |
| HOLIDAY_DATE | DATE | Yes | Date (YYYY-MM-DD) |
| HOLIDAY_NAME | TEXT | Yes | Holiday name |

- Indexes: `idx_holidays_standard_locale_date` (LOCALE, HOLIDAY_DATE)
- Unique: (LOCALE, HOLIDAY_DATE)

### HOLIDAYS_USER_CUSTOM table

Holidays added by a user, used by the holiday shift. No screen adds them yet.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_HOLIDAY_ID | INTEGER | Yes | Primary key. Id |
| USER_ID | INTEGER | Yes | Owner (USERS.USER_ID) |
| HOLIDAY_DATE | DATE | Yes | Date (YYYY-MM-DD) |
| HOLIDAY_NAME | TEXT | Yes | Holiday name |

- References: (USER_ID) → USERS(USER_ID), on delete CASCADE
- Indexes: `idx_holidays_user_custom_user_date` (USER_ID, HOLIDAY_DATE)
- Unique: (USER_ID, HOLIDAY_DATE)

---

## Internationalization

### I18N_RESOURCES table

Screen texts in Japanese and English.

| Column | Type | Required | Description |
|---|---|---|---|
| RESOURCE_ID | INTEGER | Yes | Primary key. Id. Check the current maximum before adding one |
| RESOURCE_KEY | VARCHAR(256) | Yes | Key (e.g. common.save) |
| LANG_CODE | VARCHAR(10) | Yes | Language code (ja / en) |
| RESOURCE_VALUE | TEXT | Yes | Text |
| CATEGORY | VARCHAR(64) |  | Group |
| DESCRIPTION | VARCHAR(512) |  | Description |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- Indexes: `idx_i18n_category` (CATEGORY)
- Indexes: `idx_i18n_lang_key` (LANG_CODE, RESOURCE_KEY)
- Unique: (RESOURCE_KEY, LANG_CODE)

### CATEGORY1_I18N table

Per-language names of category 1.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_ID | INTEGER | Yes | Primary key. Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(64) | Yes | Primary key. Category 1 code (EXPENSE / INCOME / TRANSFER) |
| LANG_CODE | VARCHAR(10) | Yes | Primary key. Language code (ja / en) |
| CATEGORY1_NAME_I18N | VARCHAR(256) | Yes | Name in that language |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE), on delete CASCADE
- Indexes: `idx_category1_i18n_lang` (LANG_CODE)

### CATEGORY2_I18N table

Per-language names of category 2.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_ID | INTEGER | Yes | Primary key. Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(64) | Yes | Primary key. Category 1 code (EXPENSE / INCOME / TRANSFER) |
| CATEGORY2_CODE | VARCHAR(64) | Yes | Primary key. Category 2 code (e.g. C2_E_1) |
| LANG_CODE | VARCHAR(10) | Yes | Primary key. Language code (ja / en) |
| CATEGORY2_NAME_I18N | VARCHAR(256) | Yes | Name in that language |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) → CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE), on delete CASCADE
- Indexes: `idx_category2_i18n_lang` (LANG_CODE)

### CATEGORY3_I18N table

Per-language names of category 3.

| Column | Type | Required | Description |
|---|---|---|---|
| USER_ID | INTEGER | Yes | Primary key. Owner (USERS.USER_ID) |
| CATEGORY1_CODE | VARCHAR(64) | Yes | Primary key. Category 1 code (EXPENSE / INCOME / TRANSFER) |
| CATEGORY2_CODE | VARCHAR(64) | Yes | Primary key. Category 2 code (e.g. C2_E_1) |
| CATEGORY3_CODE | VARCHAR(64) | Yes | Primary key. Category 3 code (e.g. C3_E_1_1) |
| LANG_CODE | VARCHAR(10) | Yes | Primary key. Language code (ja / en) |
| CATEGORY3_NAME_I18N | VARCHAR(256) | Yes | Name in that language |
| ENTRY_DT | DATETIME | Yes | Created at |
| UPDATE_DT | DATETIME |  | Updated at |

- References: (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE) → CATEGORY3(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE), on delete CASCADE
- Indexes: `idx_category3_i18n_lang` (LANG_CODE)

---

## Related documents

- [API reference](../api/API_COMMON.md)
- [Security design](../../../design/SECURITY_DESIGN_en.md)
- [Database migration guide](../guides/DATABASE_MIGRATION.md)
