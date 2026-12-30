# Account Management API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the account management screen (account-management.html). Everyone, administrators included, works only on their own accounts.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## Account template API

### get_account_templates

Lists the kinds of account.

**Parameters:** None

**Returns:** `Vec<AccountTemplate>`

**Behavior:**
- Fixed to six entries: `CASH`, `BANK`, `CREDIT`, `EMONEY`, `OTHER` and `NONE` (unspecified).

---

## Account API

### get_accounts

Lists your accounts.

**Parameters:**
- `include_disabled` (bool): `true` also returns disabled ones

**Returns:** `Vec<Account>`

### get_account_balances_as_of

Returns the balance of each account at the end of a date. Used by the dashboard.

**Parameters:**
- `as_of_date` (String): Date (`YYYY-MM-DD`), inclusive

**Returns:** `Vec<AccountBalance>`

**Behavior:**
- The initial balance plus and minus actual transactions. Scheduled ones are not counted.
- A disabled account is returned only while its balance is not zero.

### add_account

Adds an account.

**Parameters:**
- `account_code` (String): Account code (50 characters or less). Trimmed and saved in upper case
- `account_name` (String): Account name (128 characters or less)
- `template_code` (String): Account template code
- `initial_balance` (i64): Initial balance (yen)
- `is_disabled` (`Option<i64>`): 0=enabled, 1=disabled. Defaults to 0

**Returns:** `String`: `"Account added successfully"`

**Behavior:**
- A disabled account with the same code is reused with the new contents.

**Errors:**
- `duplicate_code`: An enabled account already has that code
- `validation`: Blank, too long, or `NONE`

### update_account

Changes an account.

**Parameters:**
- `account_code` (String): Code of the account. The code itself cannot be changed
- `account_name` (String): New account name
- `template_code` (String): Account template code
- `initial_balance` (i64): Initial balance (yen)
- `display_order` (i64): Display order
- `is_disabled` (i64): 0=enabled, 1=disabled

**Returns:** `String`: `"Account updated successfully"`

**Errors:**
- `not_found`: No such account
- `validation`: Invalid input, or `NONE`

### delete_account

Deletes an account.

**Parameters:**
- `account_code` (String): Account code

**Returns:** `String`: `"Account deleted successfully"`

**Behavior:**
- The row is really removed. An account in use cannot be deleted, so disable it instead.

**Errors:**
- `in_use`: A transaction or recurring rule uses it
- `not_found`: No such account

---

## Data structures

### AccountTemplate

```rust
pub struct AccountTemplate {
    pub template_id: i64,
    pub template_code: String,
    pub template_name_ja: String,
    pub template_name_en: String,
    pub display_order: i64,
    pub entry_dt: String,
}
```

### Account

```rust
pub struct Account {
    pub account_id: i64,
    pub user_id: i64,
    pub account_code: String,
    pub account_name: String,
    pub template_code: String,
    pub initial_balance: i64,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### AccountBalance

```rust
pub struct AccountBalance {
    pub account_code: String,
    pub account_name: String,
    pub balance: i64,
    pub display_order: i64,
    pub is_disabled: i64,
}
```

---

## Implementation files

- `src/commands/account.rs`
- `src/services/account.rs`
- `src/types/account.rs`
