# Aggregation API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the aggregation screens (aggregation*.html) and the dashboard (dashboard.html). Each one returns an array of `AggregationResult`, largest amount first.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## Aggregation commands

### get_monthly_aggregation

Aggregates one month.

**Parameters:**
- `year` (i32): Year
- `month` (u32): Month (1-12)
- `group_by` (String): Grouping axis ([table below](#grouping-axes))
- `include_scheduled` (`Option<bool>`): `true` also counts scheduled ones. Defaults to `false`

**Returns:** `Vec<AggregationResult>`

**Behavior:**
- The period follows the user's start day and holiday shift, as in `get_monthly_period_bounds`.

### get_monthly_aggregation_by_category

Aggregates one month within a category. No screen uses it today.

**Parameters:**
- `year` (i32): Year
- `month` (u32): Month (1-12)
- `group_by` (String): Grouping axis ([table below](#grouping-axes))
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (`Option<String>`): Category 2 code
- `category3_code` (`Option<String>`): Category 3 code. Used only together with category 2
- `include_scheduled` (`Option<bool>`): `true` also counts scheduled ones. Defaults to `false`

**Returns:** `Vec<AggregationResult>`

### get_daily_aggregation

Aggregates one day.

**Parameters:**
- `date` (String): Date (`YYYY-MM-DD`)
- `group_by` (String): Grouping axis ([table below](#grouping-axes))
- `include_scheduled` (`Option<bool>`): `true` also counts scheduled ones. Defaults to `false`

**Returns:** `Vec<AggregationResult>`

### get_weekly_aggregation

Aggregates one week by year and week number. No screen uses it today.

**Parameters:**
- `year` (i32): Year
- `week` (u32): ISO 8601 week number (1-53)
- `week_start` (String): First day of the week (`sunday` / `monday`)
- `group_by` (String): Grouping axis ([table below](#grouping-axes))
- `include_scheduled` (`Option<bool>`): `true` also counts scheduled ones. Defaults to `false`

**Returns:** `Vec<AggregationResult>`

**Behavior:**
- With `sunday`, the week of the same number starts one day earlier. A week number the year does not have is an error.

### get_weekly_aggregation_by_date

Aggregates the week that contains a date.

**Parameters:**
- `reference_date` (String): Any date in the week (`YYYY-MM-DD`)
- `week_start` (String): First day of the week (`sunday` / `monday`)
- `group_by` (String): Grouping axis ([table below](#grouping-axes))
- `include_scheduled` (`Option<bool>`): `true` also counts scheduled ones. Defaults to `false`

**Returns:** `Vec<AggregationResult>`

### get_period_aggregation

Aggregates any period.

**Parameters:**
- `start_date` (String): First date (`YYYY-MM-DD`), inclusive
- `end_date` (String): Last date (`YYYY-MM-DD`), inclusive
- `group_by` (String): Grouping axis ([table below](#grouping-axes))
- `include_scheduled` (`Option<bool>`): `true` also counts scheduled ones. Defaults to `false`

**Returns:** `Vec<AggregationResult>`

**Behavior:**
- It fails when the first date is after the last one.

### get_yearly_aggregation

Aggregates one year.

**Parameters:**
- `year` (i32): Year (1900-2100)
- `group_by` (String): Grouping axis ([table below](#grouping-axes))
- `include_scheduled` (`Option<bool>`): `true` also counts scheduled ones. Defaults to `false`

**Returns:** `Vec<AggregationResult>`

**Behavior:**
- The period follows the user's start month and day of the year.

---

## Grouping axes

Values accepted by `group_by`.

| Value | Groups by |
|-------|-----------|
| `category1` | Category 1 |
| `category2` | Category 2 |
| `category3` | Category 3 |
| `account` | Account |
| `shop` | Shop |
| `product` | Product |
| `date` | Date |

## Aggregation rules

- Expenses count as negative and incomes as positive. Transfers count as 0, except by account, where the source is negative and the destination positive.
- A cancelled expense and its refund are left out of every aggregation.
- Category 2, category 3 and product are computed from the details. A transaction without details counts with its header total in a "no details" group.
- Names are in the current display language. The unspecified account, shop and product have an empty `group_name`, which the screen shows as "Unspecified".

## Errors

These commands fail with a string, not an `ApiError` (e.g. `"Invalid group_by value: ..."`). `aggregation-common.js` replaces it with a message in the display language.

---

## Data structures

### AggregationResult

```rust
pub struct AggregationResult {
    pub group_key: String,
    pub group_name: String,
    pub total_amount: i64,
    pub count: i64,
    pub avg_amount: i64,
}
```

---

## Implementation files

- `src/commands/aggregation.rs`
- `src/services/aggregation.rs`
- `src/services/period.rs`
- `src/types/aggregation.rs`
