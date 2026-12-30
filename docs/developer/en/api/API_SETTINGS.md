# Settings API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands for the language and font size menus and for the aggregation period settings. There is no dedicated settings screen.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## Language API

### set_language

Saves the display language.

**Parameters:**
- `language` (String): `ja` / `日本語` / `Japanese`, or `en` / `English`

**Returns:** `String`: Confirmation message in the new language

**Errors:**
- Any other value fails with `"Invalid language"`

### get_language

Returns the display language.

**Parameters:** None

**Returns:** `String`: `ja` or `en`. `ja` when not set

---

## Font size API

### set_font_size

Saves the font size.

**Parameters:**
- `font_size` (String): `small`, `medium`, `large`, or a percentage from 50 to 200 as a string

**Returns:** `String`: Confirmation message

### get_font_size

Returns the font size.

**Parameters:** None

**Returns:** `String`: `medium` when not set

---

## User settings API

### get_user_settings

Returns the language and the font size together.

**Parameters:** None

**Returns:** `Value`: Object with `language` and `font_size`

### update_user_settings

Saves the language and the font size together.

**Parameters:**
- `settings` (Value): Object with `language`, `font_size`, or both. The values are strings

**Returns:** None

**Behavior:**
- Nothing is saved when any value is invalid or any key is unknown.

---

## Aggregation period API

### get_user_period_settings

Returns the start days of the monthly and yearly aggregation.

**Parameters:** None

**Returns:** `Value`: Object with `month_period_start_day`, `year_period_start_month`, `year_period_start_day` and `month_period_holiday_shift`

### update_user_period_settings

Saves the start days. The setting belongs to each user.

**Parameters:**
- `month_period_start_day` (i64): Start day of the month (1-31)
- `year_period_start_month` (i64): Start month of the year (1-12)
- `year_period_start_day` (i64): Start day of the year (1-31)
- `month_period_holiday_shift` (i64): When the monthly start day is a weekend or holiday: 0=keep, 1=previous business day, 2=next business day

**Returns:** None

### get_monthly_period_bounds

Returns the period of a month after applying the start day and the holiday shift.

**Parameters:**
- `year` (i32): Year
- `month` (u32): Month (1-12)

**Returns:** `Value`: Object with `start` and `end` (`YYYY-MM-DD`)

---

## Where settings are stored

| Setting | Location |
|---------|----------|
| Language, font size | `~/.kakeibon/KakeiBon.json` (under `USERPROFILE` when `HOME` is not set). Shared by every user of the app on this computer |
| Aggregation start days | `USERS` table in the database, per user |

When the settings file is damaged, the app keeps a copy as `KakeiBon.json.corrupt` and starts with the defaults.

---

## Implementation files

- `src/commands/period.rs`
- `src/commands/settings.rs`
- `src/settings.rs`
- `src/services/period.rs`
- `src/services/holiday.rs`
