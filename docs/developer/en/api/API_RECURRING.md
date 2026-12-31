# Recurring Rule API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the recurring rule screen (recurring-rule.html). Saving one rule creates every scheduled transaction in its period.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## Recurring rule API

### create_recurring_rule

Saves a rule and creates every occurrence in its period.

**Parameters:**
- `request` (SaveRecurringRuleRequest): `SaveRecurringRuleRequest`. Its fields stay in snake_case

**Returns:** `CreateRecurringRuleResult`

**Behavior:**
- The total is computed from the detail.
- The rule and its occurrences are saved in one transaction.

**Errors:**
- `account_required`: The account the category needs is `NONE` (source for an expense, destination for an income, both for a transfer)
- `transfer_same_account`: A transfer has the same source and destination
- `recurring_period_out_of_range`: The period is outside `get_recurring_period_limits`
- `recurring_holiday_shift_too_long`: The holiday shift would move an occurrence by more than 14 days
- `validation`: Any other invalid input

### get_recurring_period_limits

Returns the range of dates a rule may cover.

**Parameters:** None

**Returns:** `Value`: Object with `first` and `last` (`YYYY-MM-DD`)

**Behavior:**
- It is limited to the years that have holiday data.

### list_recurring_rules

Lists the rules with the number of transactions each one still owns.

**Parameters:** None

**Returns:** `Vec<RecurringRuleSummary>`

### delete_recurring_rule

Deletes a rule.

**Parameters:**
- `rule_id` (i64): Rule id
- `cascade` (bool): `true` also deletes its transactions that are still scheduled. `false` keeps them

**Returns:** None

**Behavior:**
- Transactions already confirmed are kept in both cases.

**Errors:**
- `not_found`: No such rule

---

## Defining the cycle

`period_interval` is the interval (1-999). For example, `MONTH` with 2 means every two months.

| `period_unit` | Required fields |
|---------------|-----------------|
| `DAY` | `anchor_date` (the first day). No holiday shift |
| `WEEK` | `day_of_week` (1=Monday to 7=Sunday) |
| `MONTH` | `month_day_rule_type` |
| `YEAR` | `month_of_year` (1-12) and `month_day_rule_type` |

| `month_day_rule_type` | Day of the occurrence |
|-----------------------|-----------------------|
| `DAY` | `day_of_month`. Months without that day are skipped |
| `DAY_OR_END` | `day_of_month`, or the last day in months without it |
| `END` | Last day of the month |
| `NTH_WEEKDAY` | The `day_of_week` of week `week_of_month`. 5 means the last one |

`holiday_shift_type` says what happens on a weekend or holiday (0=keep, 1=previous business day, 2=next business day).

---

## Data structures

### SaveRecurringRuleRequest

```rust
pub struct SaveRecurringRuleRequest {
    pub rule_name: Option<String>,
    pub period_unit: String,
    pub period_interval: u32,
    pub anchor_date: Option<String>,
    pub day_of_week: Option<u32>,
    pub month_day_rule_type: Option<String>,
    pub day_of_month: Option<u32>,
    pub week_of_month: Option<u32>,
    pub month_of_year: Option<u32>,
    pub holiday_shift_type: i32,
    pub start_date: String,
    pub end_date: String,
    pub shop_id: Option<i64>,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub header_memo: Option<String>,
    pub detail: SaveRecurringRuleDetailRequest,
}
```

### SaveRecurringRuleDetailRequest

```rust
pub struct SaveRecurringRuleDetailRequest {
    pub category1_code: String,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
    pub item_name: String,
    pub amount: i64,
    pub tax_amount: i64,
    pub tax_rate: i32,
    pub amount_including_tax: Option<i64>,
    pub product_id: Option<i64>,
    pub detail_memo: Option<String>,
}
```

### CreateRecurringRuleResult

```rust
pub struct CreateRecurringRuleResult {
    pub rule_id: i64,
    pub generated_count: usize,
    pub first_transaction_id: Option<i64>,
}
```

### RecurringRuleSummary

```rust
pub struct RecurringRuleSummary {
    pub rule_id: i64,
    pub rule_name: Option<String>,
    pub period_unit: String,
    pub period_interval: i64,
    pub start_date: String,
    pub end_date: String,
    pub total_amount: i64,
    pub holiday_shift_type: i32,
    pub occurrence_count: i64,
}
```

---

## Implementation files

- `src/commands/recurring.rs`
- `src/services/recurring.rs`
- `src/services/holiday.rs`
- `src/types/recurring.rs`
