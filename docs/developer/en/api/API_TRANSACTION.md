# Transaction Management API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the transaction screens (transaction-management.html, transaction-detail-management.html). A transaction is one header with zero or more details. Everyone works only on their own data.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## List and delete API

### get_transactions

Returns the matching transactions, newest first.

**Parameters:**
- `start_date` (`Option<String>`): First date
- `end_date` (`Option<String>`): Last date. `YYYY-MM-DD` includes the whole day
- `category1_code` (`Option<String>`): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (`Option<String>`): Category 2 code. Keeps transactions with a detail in it
- `category3_code` (`Option<String>`): Category 3 code. Keeps transactions with a detail in it
- `min_amount` (`Option<i64>`): Lowest total
- `max_amount` (`Option<i64>`): Highest total
- `keyword` (`Option<String>`): Text in the memo of the header or a detail
- `include_scheduled` (`Option<bool>`): `true` also returns scheduled ones. Defaults to `false`
- `page` (i64): Page number, from 1
- `per_page` (i64): Entries per page (limited to 1-500)

**Returns:** `TransactionListResponse`

### delete_transaction

Deletes a transaction with its details.

**Parameters:**
- `transaction_id` (i64): Transaction id

**Returns:** None

**Behavior:**
- The rows are really removed.
- Deleting a cancelled expense also deletes its refund. Deleting only the refund undoes the cancellation.

**Errors:**
- `not_found`: No such transaction

### cancel_transaction

Cancels an expense in full: creates a refund (income) of the same amount and pairs the two.

**Parameters:**
- `transaction_id` (i64): Id of the expense
- `refund_date` (String): Date and time of the refund (`YYYY-MM-DD HH:MM:SS`)

**Returns:** `i64`: Id of the refund

**Behavior:**
- Neither of the pair counts in any aggregation. Both stay in the account balance, where they cancel out.
- Partial refunds are not supported.

**Errors:**
- `cancellation_not_allowed`: Not an actual expense, or already in a pair
- `cancellation_date_before_expense`: The refund date is before the expense date

---

## Header API

### save_transaction_header

Saves a new header.

**Parameters:**
- `shop_id` (`Option<i64>`): Shop id
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `from_account_code` (String): Source account code. `NONE` on the side that is not used
- `to_account_code` (String): Destination account code. `NONE` on the side that is not used
- `transaction_date` (String): Date and time (`YYYY-MM-DD HH:MM:SS`)
- `total_amount` (i64): Total (0 to 999,999,999)
- `tax_rounding_type` (i64): Tax rounding: 0=down, 1=half up, 2=up
- `tax_included_type` (i64): 0=tax included, 1=tax excluded
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `is_scheduled` (`Option<i64>`): 1 for scheduled, 0 for actual. Defaults to 0

**Returns:** `i64`: Id of the new transaction

**Errors:**
- `account_required`: The account the category needs is `NONE` (source for an expense, destination for an income, both for a transfer)
- `transfer_same_account`: A transfer has the same source and destination
- `validation`: The date, amount, a type or the shop is invalid

### get_transaction_header

Returns one header for editing.

**Parameters:**
- `transaction_id` (i64): Transaction id

**Returns:** `Value`: The fields of `TransactionHeader` plus `memo` (the memo text), `cancel_role` and `cancel_partner_date`

**Errors:**
- `not_found`: No such transaction

### get_transaction_header_with_info

Returns one header with the shop and account names. Used by the detail screen.

**Parameters:**
- `transaction_id` (i64): Transaction id

**Returns:** `TransactionHeaderWithInfo`

**Errors:**
- `not_found`: No such transaction

### select_transaction_headers

Returns several headers. No screen uses it today.

**Parameters:**
- `transaction_ids` (`Vec<i64>`): Array of ids. Ids that are not found are skipped

**Returns:** `Vec<TransactionHeader>`

### update_transaction_header

Changes a header.

**Parameters:**
- `transaction_id` (i64): Transaction id
- `shop_id` (`Option<i64>`): Shop id
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `from_account_code` (String): Source account code. `NONE` on the side that is not used
- `to_account_code` (String): Destination account code. `NONE` on the side that is not used
- `transaction_date` (String): Date and time (`YYYY-MM-DD HH:MM:SS`)
- `total_amount` (i64): Total (0 to 999,999,999)
- `tax_rounding_type` (i64): Tax rounding: 0=down, 1=half up, 2=up
- `tax_included_type` (i64): 0=tax included, 1=tax excluded
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `is_scheduled` (`Option<i64>`): 1 for scheduled, 0 for actual. Keeps the current value when omitted

**Returns:** None

**Errors:**
- `account_required`: The account the category needs is `NONE` (source for an expense, destination for an income, both for a transfer)
- `transfer_same_account`: A transfer has the same source and destination
- `category1_has_details`: The category 1 changes while details exist
- `cancellation_locked`: The transaction is in a cancelled pair and its amount, category 1, account, scheduled flag or date order would change
- `not_found`: No such transaction

### confirm_scheduled_transaction

Turns a scheduled transaction into an actual one.

**Parameters:**
- `transaction_id` (i64): Transaction id

**Returns:** None

**Errors:**
- `account_required`: The account the category needs is `NONE`
- `not_found`: No such scheduled transaction

---

## Detail API

### get_transaction_details

Lists the details with category names, product name and memo.

**Parameters:**
- `transaction_id` (i64): Transaction id

**Returns:** `Vec<TransactionDetailWithInfo>`

### add_transaction_detail

Adds a detail.

**Parameters:**
- `transaction_id` (i64): Transaction id
- `category1_code` (String): Category 1 code. It must match the header
- `category2_code` (`Option<String>`): Category 2 code
- `category3_code` (`Option<String>`): Category 3 code
- `item_name` (String): Item name (required, 200 characters or less)
- `amount` (i64): Amount without tax (0 to 999,999,999)
- `tax_rate` (i32): Tax rate (0-100 %)
- `tax_amount` (i64): Tax amount
- `amount_including_tax` (`Option<i64>`): Amount with tax
- `product_id` (`Option<i64>`): Product id
- `memo` (`Option<String>`): Memo (1000 characters or less)

**Returns:** `i64`: Id of the new detail

**Errors:**
- `validation`: The item name, amount, tax rate, product or category 1 is invalid
- `not_found`: No such transaction

### update_transaction_detail

Changes a detail.

**Parameters:**
- `detail_id` (i64): Detail id
- `category1_code` (String): Category 1 code. It must match the header
- `category2_code` (`Option<String>`): Category 2 code
- `category3_code` (`Option<String>`): Category 3 code
- `item_name` (String): Item name (required, 200 characters or less)
- `amount` (i64): Amount without tax (0 to 999,999,999)
- `tax_rate` (i32): Tax rate (0-100 %)
- `tax_amount` (i64): Tax amount
- `amount_including_tax` (`Option<i64>`): Amount with tax
- `product_id` (`Option<i64>`): Product id
- `memo` (`Option<String>`): Memo (1000 characters or less)

**Returns:** None

**Errors:**
- `validation`: Invalid input
- `not_found`: No such detail

### delete_transaction_detail

Deletes a detail.

**Parameters:**
- `detail_id` (i64): Detail id

**Returns:** None

**Errors:**
- `not_found`: No such detail

---

## Total recalculation API

### compute_recommended_transaction_total

Returns the header total computed from the details. It saves nothing.

**Parameters:**
- `transaction_id` (i64): Transaction id

**Returns:** `Option<i64>`: `null` when there are no details

### update_transaction_header_total

Changes only the total of a header.

**Parameters:**
- `transaction_id` (i64): Transaction id
- `total_amount` (i64): New total (0 to 999,999,999)

**Returns:** None

**Errors:**
- `cancellation_locked`: The transaction is in a cancelled pair
- `not_found`: No such transaction

### recalculate_all_transaction_totals

Recomputes every total of yours from the details. Used by the dashboard.

**Parameters:** None

**Returns:** `RecalculationSummary`

**Behavior:**
- The database file is copied first. Nothing changes when it fails midway.
- When another tax setting explains the current total, the setting is corrected and the total is kept.

### restore_totals_from_backup

Undoes a recalculation.

**Parameters:**
- `backup_path` (String): The `backup_path` returned by `recalculate_all_transaction_totals`

**Returns:** `RestoreSummary`

**Behavior:**
- Only the totals and tax settings changed by the recalculation are restored. Headers edited since then are left alone.

---

## Data structures

### TransactionHeader

```rust
pub struct TransactionHeader {
    pub transaction_id: i64,
    pub user_id: i64,
    pub shop_id: Option<i64>,
    pub transaction_date: String,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub memo_id: Option<i64>,
    pub is_disabled: i64,
    pub is_scheduled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### TransactionHeaderWithInfo

```rust
pub struct TransactionHeaderWithInfo {
    pub transaction_id: i64,
    pub user_id: i64,
    pub shop_id: Option<i64>,
    pub shop_name: Option<String>,
    pub transaction_date: String,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub from_account_name: Option<String>,
    pub to_account_name: Option<String>,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub memo_id: Option<i64>,
    pub memo_text: Option<String>,
    pub is_disabled: i64,
    pub is_scheduled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
    pub cancel_role: Option<String>,
    pub cancel_partner_date: Option<String>,
}
```

### TransactionDetailWithInfo

```rust
pub struct TransactionDetailWithInfo {
    pub detail_id: i64,
    pub transaction_id: i64,
    pub user_id: i64,
    pub category1_code: String,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
    pub category1_name: Option<String>,
    pub category2_name: Option<String>,
    pub category3_name: Option<String>,
    pub item_name: String,
    pub amount: i64,
    pub tax_amount: i64,
    pub tax_rate: i32,
    pub amount_including_tax: Option<i64>,
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
    pub manufacturer_name: Option<String>,
    pub memo_id: Option<i64>,
    pub memo_text: Option<String>,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### Transaction

```rust
pub struct Transaction {
    pub transaction_id: i64,
    pub user_id: i64,
    pub transaction_date: String,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub memo_id: Option<i64>,
    pub is_scheduled: i64,
    pub category1_name: Option<String>,
    pub from_account_name: Option<String>,
    pub to_account_name: Option<String>,
    pub memo_text: Option<String>,
    pub cancel_role: Option<String>,
    pub first_item_name: Option<String>,
    pub detail_count: i64,
}
```

### TransactionListResponse

```rust
pub struct TransactionListResponse {
    pub transactions: Vec<Transaction>,
    pub total_count: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}
```

### RecalculationSummary

```rust
pub struct RecalculationSummary {
    pub total_headers: i64,
    pub settings_corrected: i64,
    pub total_overwritten: i64,
    pub skipped: i64,
    pub backup_path: String,
    pub changes: Vec<RecalculationChangeEntry>,
}
```

### RecalculationChangeEntry

```rust
pub struct RecalculationChangeEntry {
    pub transaction_date: String,
    pub detail_amounts: Vec<i64>,
    pub total_amount_before: i64,
    pub total_amount_after: i64,
    pub tax_rounding_type_before: i64,
    pub tax_rounding_type_after: i64,
    pub tax_included_type_before: i64,
    pub tax_included_type_after: i64,
    pub change_type: String,
}
```

### RestoreSummary

```rust
pub struct RestoreSummary {
    pub restored: i64,
}
```

---

## Implementation files

- `src/commands/transaction.rs`
- `src/commands/transaction_detail.rs`
- `src/services/transaction.rs`
- `src/types/transaction.rs`
