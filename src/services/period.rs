use chrono::{Days, Months, NaiveDate};
use std::collections::HashSet;

use crate::services::holiday::{shift_for_holidays, HolidayShift};

// Every helper returns `None` for a date chrono cannot represent (a year
// outside its range, or December of the last representable year rolling
// over). They used to `.expect()` there and panic the backend on a direct
// invoke with such a year (latent-audit L10); callers now turn `None` into
// their own "invalid year" error.

pub fn end_of_month(year: i32, month: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, 1)
        .and_then(|d| d.checked_add_months(Months::new(1)))
        .and_then(|d| d.checked_sub_days(Days::new(1)))
}

pub fn resolve_day_or_end(year: i32, month: u32, day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(year, month, day).or_else(|| end_of_month(year, month))
}

/// The month after `(year, month)`, or `None` when the year would overflow.
fn next_month(year: i32, month: u32) -> Option<(i32, u32)> {
    if month == 12 {
        Some((year.checked_add(1)?, 1))
    } else {
        Some((year, month + 1))
    }
}

pub fn monthly_period_bounds(
    year: i32,
    month: u32,
    start_day: u32,
) -> Option<(NaiveDate, NaiveDate)> {
    let start = resolve_day_or_end(year, month, start_day)?;
    let (next_year, next_month) = next_month(year, month)?;
    let next_period_start = resolve_day_or_end(next_year, next_month, start_day)?;
    let end = next_period_start.pred_opt()?;
    Some((start, end))
}

/// v2.4.0: 月次起算日に休日シフトを適用したサイクル境界を返す。
/// 各月の境界候補日を独立に shift するため、前期終了日 = 次期開始日 - 1 で
/// 自動導出され、サイクル間で重複・欠落が構造的に発生しない（仕様案 D）。
/// `shift` が `HolidayShift::None` のときは `monthly_period_bounds` と同じ結果を返す。
pub fn monthly_period_bounds_with_shift(
    year: i32,
    month: u32,
    start_day: u32,
    shift: HolidayShift,
    holidays: &HashSet<NaiveDate>,
) -> Option<(NaiveDate, NaiveDate)> {
    let start_candidate = resolve_day_or_end(year, month, start_day)?;
    let start = shift_for_holidays(start_candidate, shift, holidays);

    let (next_year, next_month) = next_month(year, month)?;
    let next_start_candidate = resolve_day_or_end(next_year, next_month, start_day)?;
    let next_start = shift_for_holidays(next_start_candidate, shift, holidays);

    let end = next_start.pred_opt()?;
    Some((start, end))
}

pub fn yearly_period_bounds(
    year: i32,
    start_month: u32,
    start_day: u32,
) -> Option<(NaiveDate, NaiveDate)> {
    let start = resolve_day_or_end(year, start_month, start_day)?;
    let next_period_start = resolve_day_or_end(year.checked_add(1)?, start_month, start_day)?;
    let end = next_period_start.pred_opt()?;
    Some((start, end))
}

#[cfg(test)]
#[path = "unit_tests/period.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/period.rs"]
mod latent_audit;
