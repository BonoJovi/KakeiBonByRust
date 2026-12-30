//! 繰り返し予定入出金（v2.1.0）の周期計算と DB アクセス。
//! 周期計算は純粋関数として切り出し、DB / Tauri コマンド層から独立してテスト可能にしている。

use chrono::{Datelike, Days, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::collections::HashSet;

use crate::api_error::ApiError;
use crate::services::holiday::{is_non_business_day, shift_for_holidays, HolidayShift};
use crate::services::period::end_of_month;
use crate::{sql_queries, consts, validation};

const ENTITY_LABEL: &str = "Recurring rule";

/// 周期と起点を一体で表現する。`unit` と「いつ発生するか」のアンカー情報を
/// バリアントごとに固定することで、不正な組み合わせ（例: Day なのに DayOfMonth が
/// 指定される）を型レベルで排除する。
///
/// DDL 対応:
/// - Daily   → PERIOD_UNIT='DAY',   PERIOD_INTERVAL, ANCHOR_DATE
/// - Weekly  → PERIOD_UNIT='WEEK',  PERIOD_INTERVAL, DAY_OF_WEEK
/// - Monthly → PERIOD_UNIT='MONTH', PERIOD_INTERVAL, day_rule（複数カラム）
/// - Yearly  → PERIOD_UNIT='YEAR',  PERIOD_INTERVAL, MONTH_OF_YEAR, day_rule
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cycle {
    Daily {
        interval: u32,
        anchor: NaiveDate,
    },
    Weekly {
        interval: u32,
        weekday: Weekday,
    },
    Monthly {
        interval: u32,
        day_rule: MonthlyDayRule,
    },
    Yearly {
        interval: u32,
        /// MONTH_OF_YEAR: 1..=12
        month: u32,
        day_rule: MonthlyDayRule,
    },
}

/// 月内のどの日に発生するかの規則。Monthly / Yearly で共有。
///
/// DDL 対応（v2.1.0 で要再設計、Task #6 参照）:
/// - DayOfMonth      → 指定日固定、無い月はスキップ
/// - DayOfMonthOrEnd → 指定日希望、無い月は月末で代用（クレカ 29 日引落など）
/// - EndOfMonth      → 常に月末
/// - NthWeekday      → 第N週の指定曜日（KakeiBon の差別化要因）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonthlyDayRule {
    DayOfMonth { day: u32 },
    DayOfMonthOrEnd { day: u32 },
    EndOfMonth,
    /// 第N週の指定曜日。week=5 は最終週として扱う。
    NthWeekday { week: u32, weekday: Weekday },
}

/// 周期仕様。DB row や HEADER テンプレ部分は含めず、本モジュールは「いつ発生するか」
/// の計算だけに責任を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CyclicSpec {
    pub cycle: Cycle,
    pub holiday_shift: HolidayShift,
}

/// 周期仕様と期間（START_DATE, END_DATE; 両端含む）から発生日を列挙する。
/// 起点（anchor / day_rule）は cycle 側に閉じ込め、`start..=end` は期間フィルタ専用。
/// 祝日は呼び出し側が用意し、純粋関数として保つ。
///
/// holiday_shift が None 以外の場合、生成された日付に休日シフトを適用する。
/// 暦日かシフト後の日付のどちらかが start..=end に入れば採用する。シフト先が
/// 範囲外（例：1/1 → 12/31）になっても採用する（カレンダー上の挙動を尊重）。
/// 逆に暦日が範囲のすぐ外でシフト後が範囲内（例：開始日 10/26(月) に対する
/// 10/25(日) の翌営業日シフト）も採用する。以前は暦日だけで範囲を判定して
/// いたため、この発生日が黙って落ちていた (latent-scan2 R1)。そのため候補は
/// 範囲の前後 [`SHIFT_WINDOW_DAYS`] 日まで広げて作る。
/// シフト後にソートのみ行い、重複は除去しない（同日に複数発生は意味のある
/// 情報として保持）。
pub fn generate_dates(
    spec: &CyclicSpec,
    start: NaiveDate,
    end: NaiveDate,
    holidays: &HashSet<NaiveDate>,
) -> Vec<NaiveDate> {
    generate_dates_inner(spec, start, end, holidays).0
}

/// [`generate_dates`], refused when a holiday shift moves some date further
/// than [`SHIFT_WINDOW_DAYS`]: candidates are generated only that far
/// outside the period and holidays are loaded only that far, so a longer
/// run of non-business days could silently drop or misplace an occurrence
/// (CodeRabbit on #171). Returns the first such calendar date as the error.
pub fn generate_dates_within_shift_window(
    spec: &CyclicSpec,
    start: NaiveDate,
    end: NaiveDate,
    holidays: &HashSet<NaiveDate>,
) -> Result<Vec<NaiveDate>, NaiveDate> {
    match generate_dates_inner(spec, start, end, holidays) {
        (_, Some(too_far)) => Err(too_far),
        (dates, None) => Ok(dates),
    }
}

fn generate_dates_inner(
    spec: &CyclicSpec,
    start: NaiveDate,
    end: NaiveDate,
    holidays: &HashSet<NaiveDate>,
) -> (Vec<NaiveDate>, Option<NaiveDate>) {
    if start > end {
        return (Vec::new(), None);
    }

    let shifting = !matches!(spec.holiday_shift, HolidayShift::None);
    let (lo, hi) = if shifting {
        let pad = Days::new(SHIFT_WINDOW_DAYS);
        (
            start.checked_sub_days(pad).unwrap_or(start),
            end.checked_add_days(pad).unwrap_or(end),
        )
    } else {
        (start, end)
    };

    let base = match &spec.cycle {
        Cycle::Daily { interval, anchor } => {
            debug_assert!(*interval >= 1, "interval must be >= 1");
            generate_daily(*interval, *anchor, lo, hi)
        }
        Cycle::Monthly { interval, day_rule } => {
            debug_assert!(*interval >= 1, "interval must be >= 1");
            generate_monthly(*interval, day_rule, start, lo, hi)
        }
        Cycle::Weekly { interval, weekday } => {
            debug_assert!(*interval >= 1, "interval must be >= 1");
            generate_weekly(*interval, *weekday, start, lo, hi)
        }
        Cycle::Yearly { interval, month, day_rule } => {
            debug_assert!(*interval >= 1, "interval must be >= 1");
            debug_assert!(*month >= 1 && *month <= 12, "month must be 1..=12");
            generate_yearly(*interval, *month, day_rule, start, lo, hi)
        }
    };

    if !shifting {
        return (base, None);
    }
    let in_period = |d: NaiveDate| d >= start && d <= end;
    // A run of non-business days covering the whole window on the side the
    // shift comes from means a candidate beyond the window could shift into
    // the period unseen; report the window edge.
    let all_off = |from: Option<NaiveDate>, to: Option<NaiveDate>| match (from, to) {
        (Some(from), Some(to)) if from <= to => from
            .iter_days()
            .take_while(|x| *x <= to)
            .all(|x| is_non_business_day(x, holidays)),
        _ => false,
    };
    let mut too_far = match spec.holiday_shift {
        HolidayShift::Prev if all_off(end.succ_opt(), Some(hi)) => Some(hi),
        HolidayShift::Next if all_off(Some(lo), start.pred_opt()) => Some(lo),
        _ => None,
    };
    let mut shifted: Vec<NaiveDate> = base
        .into_iter()
        .filter_map(|d| {
            let s = shift_for_holidays(d, spec.holiday_shift, holidays);
            if (s - d).num_days().unsigned_abs() > SHIFT_WINDOW_DAYS && too_far.is_none() {
                too_far = Some(d);
            }
            (in_period(d) || in_period(s)).then_some(s)
        })
        .collect();
    shifted.sort();
    (shifted, too_far)
}

/// How far outside the rule's period a calendar date is still generated so
/// that a holiday shift can bring it inside (latent-scan2 R1). Matches the
/// ±14-day window `holiday::fetch_holidays` loads.
const SHIFT_WINDOW_DAYS: u64 = 14;

fn generate_daily(
    interval: u32,
    anchor: NaiveDate,
    start: NaiveDate,
    end: NaiveDate,
) -> Vec<NaiveDate> {
    // `start..=end` here is the generation window (the period, widened when a
    // holiday shift applies); the series is phased by `anchor`.
    let step = Days::new(interval as u64);
    let mut out = Vec::new();
    let mut d = anchor;

    // anchor < start なら start まで早送り
    while d < start {
        match d.checked_add_days(step) {
            Some(next) => d = next,
            None => return out,
        }
    }
    while d <= end {
        out.push(d);
        match d.checked_add_days(step) {
            Some(next) => d = next,
            None => break,
        }
    }
    out
}

/// start 以降の最初の指定曜日を返す（start 当日が一致すれば start 自身）。
/// Weekly の anchor を導出する純粋関数。
fn derive_weekly_anchor(start: NaiveDate, weekday: Weekday) -> NaiveDate {
    let start_w = start.weekday().num_days_from_monday();
    let target_w = weekday.num_days_from_monday();
    let diff = (target_w + 7 - start_w) % 7;
    start + Days::new(diff as u64)
}

/// The series is phased by the first `weekday` on or after `start` (the
/// period start); `lo..=hi` is the generation window, which may reach a
/// little before `start` when a holiday shift applies (latent-scan2 R1).
fn generate_weekly(
    interval: u32,
    weekday: Weekday,
    start: NaiveDate,
    lo: NaiveDate,
    hi: NaiveDate,
) -> Vec<NaiveDate> {
    let anchor = derive_weekly_anchor(start, weekday);
    let step = Days::new(interval as u64 * 7);
    let mut out = Vec::new();
    let mut d = anchor;
    while let Some(prev) = d.checked_sub_days(step) {
        if prev < lo {
            break;
        }
        d = prev;
    }
    while d <= hi {
        out.push(d);
        match d.checked_add_days(step) {
            Some(next) => d = next,
            None => break,
        }
    }
    out
}

/// 指定した年月の第N週の指定曜日を返す。week=5 は「最終出現の指定曜日」として
/// 扱う（4 回しかない月は 4 回目で代用）。指定曜日がその月に N 回未満（かつ week<5）
/// の場合は None。
fn nth_weekday_of_month(
    year: i32,
    month: u32,
    week: u32,
    weekday: Weekday,
) -> Option<NaiveDate> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let first_w = first.weekday().num_days_from_monday() as i32;
    let target_w = weekday.num_days_from_monday() as i32;
    let diff = ((target_w - first_w) + 7) % 7;
    let mut d = first.checked_add_days(Days::new(diff as u64))?;

    let mut candidates: Vec<NaiveDate> = Vec::with_capacity(5);
    while d.month() == month {
        candidates.push(d);
        match d.checked_add_days(Days::new(7)) {
            Some(next) => d = next,
            None => break,
        }
    }

    if week == 5 {
        candidates.last().copied()
    } else {
        candidates.get(week.saturating_sub(1) as usize).copied()
    }
}

/// The series is phased by the month of `start` (the period start); `lo..=hi`
/// is the generation window. When a holiday shift widens the window the walk
/// starts one interval earlier, so a date in the previous cycle that shifts
/// into the period (e.g. a Saturday month end moved to the 1st) is generated
/// too (latent-scan2 R1).
fn generate_monthly(
    interval: u32,
    rule: &MonthlyDayRule,
    start: NaiveDate,
    lo: NaiveDate,
    hi: NaiveDate,
) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    let mut year = start.year();
    let mut month = start.month();
    if lo < start {
        let m_zero = month as i32 - 1 - interval as i32;
        let (prev_year, prev_month) = (year + m_zero.div_euclid(12), (m_zero.rem_euclid(12) + 1) as u32);
        // Only step back when that month is representable; otherwise the
        // loop below would stop before reaching the period (CodeRabbit).
        if NaiveDate::from_ymd_opt(prev_year, prev_month, 1).is_some() {
            (year, month) = (prev_year, prev_month);
        }
    }
    let (start, end) = (lo, hi);

    loop {
        let candidate = match *rule {
            MonthlyDayRule::DayOfMonth { day } => NaiveDate::from_ymd_opt(year, month, day),
            MonthlyDayRule::DayOfMonthOrEnd { day } => crate::services::period::resolve_day_or_end(year, month, day),
            MonthlyDayRule::EndOfMonth => end_of_month(year, month),
            MonthlyDayRule::NthWeekday { week, weekday } => {
                nth_weekday_of_month(year, month, week, weekday)
            }
        };
        if let Some(d) = candidate {
            if d > end {
                break;
            }
            if d >= start {
                out.push(d);
            }
        }
        // 候補日が無い月（DayOfMonth=31 の 2 月など）は黙ってスキップ。
        // 「その月の 1 日が end を超えていれば break」で無限ループを防ぐ。
        // 1 日すら作れない（chrono の表現範囲外）なら、それ以降の月も end
        // 以前にはなり得ないので終了する。以前はここを素通りし、範囲外の年で
        // 無限ループになり得た (CodeRabbit on #153)。
        match NaiveDate::from_ymd_opt(year, month, 1) {
            Some(first) if first > end => break,
            Some(_) => {}
            None => break,
        }
        // interval ヶ月進める。month は 1..=12、m_zero は 0 起点で計算してから戻す。
        let m_zero = month as i32 - 1 + interval as i32;
        year += m_zero / 12;
        month = (m_zero % 12 + 1) as u32;
    }
    out
}

/// Phased by the year of `start` (the period start); `lo..=hi` is the
/// generation window, walked from one interval earlier when a holiday shift
/// widens it (latent-scan2 R1, see `generate_monthly`).
fn generate_yearly(
    interval: u32,
    month: u32,
    rule: &MonthlyDayRule,
    start: NaiveDate,
    lo: NaiveDate,
    hi: NaiveDate,
) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    let mut year = start.year();
    if lo < start && NaiveDate::from_ymd_opt(year - interval as i32, month, 1).is_some() {
        year -= interval as i32;
    }
    let (start, end) = (lo, hi);

    loop {
        let candidate = match *rule {
            MonthlyDayRule::DayOfMonth { day } => NaiveDate::from_ymd_opt(year, month, day),
            MonthlyDayRule::DayOfMonthOrEnd { day } => crate::services::period::resolve_day_or_end(year, month, day),
            MonthlyDayRule::EndOfMonth => end_of_month(year, month),
            MonthlyDayRule::NthWeekday { week, weekday } => {
                nth_weekday_of_month(year, month, week, weekday)
            }
        };
        if let Some(d) = candidate {
            if d > end {
                break;
            }
            if d >= start {
                out.push(d);
            }
        }
        // 候補が無い年（うるう年以外の 2/29 など）は年だけ進める。
        // 「指定月の 1 日が end を超えていれば break」で無限ループを防ぐ。
        // 1 日すら作れない（chrono の表現範囲外）なら終了する
        // (CodeRabbit on #153)。
        match NaiveDate::from_ymd_opt(year, month, 1) {
            Some(first) if first > end => break,
            Some(_) => {}
            None => break,
        }
        year += interval as i32;
    }
    out
}

// ============================================================================
// DB row ↔ CyclicSpec 変換層
// ============================================================================

/// RECURRING_RULES の周期関連カラムと HOLIDAY_SHIFT_TYPE をまとめた中間表現。
/// SQLx のクエリ層と純粋関数 (CyclicSpec) を繋ぐ橋渡し。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CycleColumns {
    pub period_unit: String,
    pub period_interval: u32,
    pub anchor_date: Option<NaiveDate>,
    /// ISO 8601 番号: 1=Mon, 2=Tue, ..., 7=Sun。
    /// UI 層で WEEK_START_DAY を考慮した表示順に並べ替える前提（DB は曜日そのもの）。
    pub day_of_week: Option<u32>,
    pub month_day_rule_type: Option<String>,
    pub day_of_month: Option<u32>,
    pub week_of_month: Option<u32>,
    pub month_of_year: Option<u32>,
    pub holiday_shift_type: i32,
}

fn weekday_to_iso(w: Weekday) -> u32 {
    w.number_from_monday()
}

fn iso_to_weekday(n: u32) -> Option<Weekday> {
    match n {
        1 => Some(Weekday::Mon),
        2 => Some(Weekday::Tue),
        3 => Some(Weekday::Wed),
        4 => Some(Weekday::Thu),
        5 => Some(Weekday::Fri),
        6 => Some(Weekday::Sat),
        7 => Some(Weekday::Sun),
        _ => None,
    }
}

/// CyclicSpec を DB 行用カラムに変換する純粋関数。
pub fn cyclic_spec_to_columns(spec: &CyclicSpec) -> CycleColumns {
    use crate::consts::{
        HOLIDAY_SHIFT_NEXT, HOLIDAY_SHIFT_NONE, HOLIDAY_SHIFT_PREV, PERIOD_UNIT_DAY,
        PERIOD_UNIT_MONTH, PERIOD_UNIT_WEEK, PERIOD_UNIT_YEAR,
    };

    let holiday_shift_type = match spec.holiday_shift {
        HolidayShift::None => HOLIDAY_SHIFT_NONE,
        HolidayShift::Prev => HOLIDAY_SHIFT_PREV,
        HolidayShift::Next => HOLIDAY_SHIFT_NEXT,
    };

    match &spec.cycle {
        Cycle::Daily { interval, anchor } => CycleColumns {
            period_unit: PERIOD_UNIT_DAY.to_string(),
            period_interval: *interval,
            anchor_date: Some(*anchor),
            day_of_week: None,
            month_day_rule_type: None,
            day_of_month: None,
            week_of_month: None,
            month_of_year: None,
            holiday_shift_type,
        },
        Cycle::Weekly { interval, weekday } => CycleColumns {
            period_unit: PERIOD_UNIT_WEEK.to_string(),
            period_interval: *interval,
            anchor_date: None,
            day_of_week: Some(weekday_to_iso(*weekday)),
            month_day_rule_type: None,
            day_of_month: None,
            week_of_month: None,
            month_of_year: None,
            holiday_shift_type,
        },
        Cycle::Monthly { interval, day_rule } => {
            let (rule_type, day, week, dow) = monthly_rule_to_columns(day_rule);
            CycleColumns {
                period_unit: PERIOD_UNIT_MONTH.to_string(),
                period_interval: *interval,
                anchor_date: None,
                day_of_week: dow,
                month_day_rule_type: Some(rule_type.to_string()),
                day_of_month: day,
                week_of_month: week,
                month_of_year: None,
                holiday_shift_type,
            }
        }
        Cycle::Yearly { interval, month, day_rule } => {
            let (rule_type, day, week, dow) = monthly_rule_to_columns(day_rule);
            CycleColumns {
                period_unit: PERIOD_UNIT_YEAR.to_string(),
                period_interval: *interval,
                anchor_date: None,
                day_of_week: dow,
                month_day_rule_type: Some(rule_type.to_string()),
                day_of_month: day,
                week_of_month: week,
                month_of_year: Some(*month),
                holiday_shift_type,
            }
        }
    }
}

fn monthly_rule_to_columns(
    rule: &MonthlyDayRule,
) -> (&'static str, Option<u32>, Option<u32>, Option<u32>) {
    use crate::consts::{
        MONTH_DAY_RULE_TYPE_DAY, MONTH_DAY_RULE_TYPE_DAY_OR_END, MONTH_DAY_RULE_TYPE_END,
        MONTH_DAY_RULE_TYPE_NTH_WEEKDAY,
    };
    match *rule {
        MonthlyDayRule::DayOfMonth { day } => {
            (MONTH_DAY_RULE_TYPE_DAY, Some(day), None, None)
        }
        MonthlyDayRule::DayOfMonthOrEnd { day } => {
            (MONTH_DAY_RULE_TYPE_DAY_OR_END, Some(day), None, None)
        }
        MonthlyDayRule::EndOfMonth => (MONTH_DAY_RULE_TYPE_END, None, None, None),
        MonthlyDayRule::NthWeekday { week, weekday } => (
            MONTH_DAY_RULE_TYPE_NTH_WEEKDAY,
            None,
            Some(week),
            Some(weekday_to_iso(weekday)),
        ),
    }
}

/// CycleColumns から CyclicSpec を構築する純粋関数。値域・必須項目を検証する。
pub fn columns_to_cyclic_spec(cols: &CycleColumns) -> Result<CyclicSpec, String> {
    use crate::consts::{
        HOLIDAY_SHIFT_NEXT, HOLIDAY_SHIFT_NONE, HOLIDAY_SHIFT_PREV, PERIOD_UNIT_DAY,
        PERIOD_UNIT_MONTH, PERIOD_UNIT_WEEK, PERIOD_UNIT_YEAR,
    };

    let holiday_shift = match cols.holiday_shift_type {
        HOLIDAY_SHIFT_NONE => HolidayShift::None,
        HOLIDAY_SHIFT_PREV => HolidayShift::Prev,
        HOLIDAY_SHIFT_NEXT => HolidayShift::Next,
        v => return Err(format!("invalid HOLIDAY_SHIFT_TYPE: {}", v)),
    };

    if cols.period_interval < 1 {
        return Err(format!(
            "PERIOD_INTERVAL must be >= 1, got {}",
            cols.period_interval
        ));
    }
    if cols.period_interval > crate::consts::MAX_PERIOD_INTERVAL {
        return Err(format!(
            "PERIOD_INTERVAL must be <= {}, got {}",
            crate::consts::MAX_PERIOD_INTERVAL,
            cols.period_interval
        ));
    }

    let cycle = match cols.period_unit.as_str() {
        PERIOD_UNIT_DAY => {
            let anchor = cols
                .anchor_date
                .ok_or_else(|| "PERIOD_UNIT='DAY' requires ANCHOR_DATE".to_string())?;
            Cycle::Daily {
                interval: cols.period_interval,
                anchor,
            }
        }
        PERIOD_UNIT_WEEK => {
            let dow = cols
                .day_of_week
                .ok_or_else(|| "PERIOD_UNIT='WEEK' requires DAY_OF_WEEK".to_string())?;
            let weekday = iso_to_weekday(dow)
                .ok_or_else(|| format!("invalid DAY_OF_WEEK (must be 1..=7, got {})", dow))?;
            Cycle::Weekly {
                interval: cols.period_interval,
                weekday,
            }
        }
        PERIOD_UNIT_MONTH => {
            let day_rule = columns_to_monthly_rule(cols)?;
            Cycle::Monthly {
                interval: cols.period_interval,
                day_rule,
            }
        }
        PERIOD_UNIT_YEAR => {
            let month = cols
                .month_of_year
                .ok_or_else(|| "PERIOD_UNIT='YEAR' requires MONTH_OF_YEAR".to_string())?;
            if !(1..=12).contains(&month) {
                return Err(format!("MONTH_OF_YEAR must be 1..=12, got {}", month));
            }
            let day_rule = columns_to_monthly_rule(cols)?;
            Cycle::Yearly {
                interval: cols.period_interval,
                month,
                day_rule,
            }
        }
        other => return Err(format!("invalid PERIOD_UNIT: {}", other)),
    };

    Ok(CyclicSpec {
        cycle,
        holiday_shift,
    })
}

fn columns_to_monthly_rule(cols: &CycleColumns) -> Result<MonthlyDayRule, String> {
    use crate::consts::{
        MONTH_DAY_RULE_TYPE_DAY, MONTH_DAY_RULE_TYPE_DAY_OR_END, MONTH_DAY_RULE_TYPE_END,
        MONTH_DAY_RULE_TYPE_NTH_WEEKDAY,
    };
    let rule_type = cols
        .month_day_rule_type
        .as_deref()
        .ok_or_else(|| "Monthly/Yearly cycles require MONTH_DAY_RULE_TYPE".to_string())?;
    match rule_type {
        MONTH_DAY_RULE_TYPE_DAY => {
            let day = cols
                .day_of_month
                .ok_or_else(|| "MONTH_DAY_RULE_TYPE='DAY' requires DAY_OF_MONTH".to_string())?;
            if !(1..=31).contains(&day) {
                return Err(format!("DAY_OF_MONTH must be 1..=31, got {}", day));
            }
            Ok(MonthlyDayRule::DayOfMonth { day })
        }
        MONTH_DAY_RULE_TYPE_DAY_OR_END => {
            let day = cols
                .day_of_month
                .ok_or_else(|| "MONTH_DAY_RULE_TYPE='DAY_OR_END' requires DAY_OF_MONTH".to_string())?;
            if !(1..=31).contains(&day) {
                return Err(format!("DAY_OF_MONTH must be 1..=31, got {}", day));
            }
            Ok(MonthlyDayRule::DayOfMonthOrEnd { day })
        }
        MONTH_DAY_RULE_TYPE_END => Ok(MonthlyDayRule::EndOfMonth),
        MONTH_DAY_RULE_TYPE_NTH_WEEKDAY => {
            let week = cols
                .week_of_month
                .ok_or_else(|| "MONTH_DAY_RULE_TYPE='NTH_WEEKDAY' requires WEEK_OF_MONTH".to_string())?;
            if !(1..=5).contains(&week) {
                return Err(format!("WEEK_OF_MONTH must be 1..=5, got {}", week));
            }
            let dow = cols
                .day_of_week
                .ok_or_else(|| "MONTH_DAY_RULE_TYPE='NTH_WEEKDAY' requires DAY_OF_WEEK".to_string())?;
            let weekday = iso_to_weekday(dow)
                .ok_or_else(|| format!("invalid DAY_OF_WEEK (must be 1..=7, got {})", dow))?;
            Ok(MonthlyDayRule::NthWeekday { week, weekday })
        }
        other => Err(format!("invalid MONTH_DAY_RULE_TYPE: {}", other)),
    }
}

// ============================================================================
// RecurringService — DB アクセス層 (v2.1.0)
// ============================================================================

#[derive(Debug)]
pub enum RecurringError {
    Database(sqlx::Error),
    Validation(String),
    NotFound,
    /// TRANSFER template with `from_account_code == to_account_code`
    /// (latent-audit M16). Mapped to the same `transfer_same_account` code
    /// the transaction screen uses, so the UI can show its i18n message.
    TransferSameAccount,
    /// The account the category needs is the NONE account, as
    /// `TransactionService` refuses it. Mapped to `account_required`.
    AccountRequired,
    /// The rule's start / end date is outside the years with seeded holiday
    /// data, `first..=last` (latent-audit M15 / M18).
    PeriodOutOfRange { first: NaiveDate, last: NaiveDate },
    /// A holiday shift would move an occurrence further than the 14 days
    /// the generator and the holiday lookup cover (CodeRabbit on #171).
    HolidayShiftTooLong { date: NaiveDate },
}

/// The first and last date a recurring rule may cover: the years whose
/// holidays are seeded at startup (consts::HOLIDAY_SEED_YEARS_*). Outside
/// them a holiday shift would silently find no holidays (latent-audit M15),
/// and the cap bounds how many occurrences one rule can generate
/// (latent-audit M18).
pub fn recurring_period_limits(today: NaiveDate) -> (NaiveDate, NaiveDate) {
    let first_year = today.year() - consts::HOLIDAY_SEED_YEARS_BACK;
    let last_year = today.year() + consts::HOLIDAY_SEED_YEARS_AHEAD;
    (
        NaiveDate::from_ymd_opt(first_year, 1, 1).unwrap_or(NaiveDate::MIN),
        NaiveDate::from_ymd_opt(last_year, 12, 31).unwrap_or(NaiveDate::MAX),
    )
}

impl std::fmt::Display for RecurringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecurringError::Database(e) => write!(f, "Database error: {}", e),
            RecurringError::Validation(msg) => write!(f, "Validation error: {}", msg),
            RecurringError::NotFound => write!(f, "Recurring rule not found"),
            RecurringError::TransferSameAccount => {
                write!(f, "Transfer source and destination accounts must differ")
            }
            RecurringError::AccountRequired => {
                write!(f, "An account is required for this category")
            }
            RecurringError::PeriodOutOfRange { first, last } => {
                write!(f, "The rule period must be between {} and {}", first, last)
            }
            RecurringError::HolidayShiftTooLong { date } => {
                write!(f, "Non-business days continue for more than 14 days around {}", date)
            }
        }
    }
}

impl std::error::Error for RecurringError {}

impl From<sqlx::Error> for RecurringError {
    fn from(err: sqlx::Error) -> Self {
        RecurringError::Database(err)
    }
}

/// Map the domain-specific `RecurringError` onto the wire-level `ApiError`
/// so the tauri command wrappers can `?`-propagate it into a structured
/// `{ code, message, entity? }` payload for the frontend classifier
/// (`res/js/recurring-rule.js` — direct `err.code` branching, no substring
/// matches). Matches the `From<CategoryError>` / `From<UserManagementError>`
/// shape (PR #100/#101).
///
/// Codes:
///   - `NotFound`        → `not_found` (entity="recurring rule")
///   - `Validation(msg)` → `validation` (message preserved so the recurring
///                         screen can still dispatch bounded-field errors to
///                         the right inline input)
///   - `Database(e)`     → `database`
impl From<RecurringError> for ApiError {
    fn from(err: RecurringError) -> Self {
        match err {
            RecurringError::NotFound => ApiError::not_found(ENTITY_LABEL),
            RecurringError::Validation(msg) => ApiError::validation(msg),
            RecurringError::TransferSameAccount => ApiError::transfer_same_account(),
            RecurringError::AccountRequired => ApiError::account_required(),
            RecurringError::PeriodOutOfRange { first, last } => {
                ApiError::recurring_period_out_of_range(
                    &first.format("%Y-%m-%d").to_string(),
                    &last.format("%Y-%m-%d").to_string(),
                )
            }
            RecurringError::HolidayShiftTooLong { date } => {
                ApiError::recurring_holiday_shift_too_long(&date.format("%Y-%m-%d").to_string())
            }
            RecurringError::Database(e) => ApiError::database(e.to_string()),
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct SaveRecurringRuleRequest {
    pub rule_name: Option<String>,
    // Cycle definition (matches CycleColumns 1:1)
    pub period_unit: String,
    pub period_interval: u32,
    pub anchor_date: Option<String>,
    pub day_of_week: Option<u32>,
    pub month_day_rule_type: Option<String>,
    pub day_of_month: Option<u32>,
    pub week_of_month: Option<u32>,
    pub month_of_year: Option<u32>,
    pub holiday_shift_type: i32,
    // Period (YYYY-MM-DD)
    pub start_date: String,
    pub end_date: String,
    // HEADER template
    pub shop_id: Option<i64>,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    // No total: it is derived from the detail (latent-audit M17).
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub header_memo: Option<String>,
    // DETAIL template (1:1)
    pub detail: SaveRecurringRuleDetailRequest,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SaveRecurringRuleDetailRequest {
    pub category1_code: String,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
    pub item_name: String,
    pub amount: i64,
    pub tax_amount: i64,
    pub tax_rate: i32,
    pub amount_including_tax: Option<i64>,
    #[serde(default)]
    pub product_id: Option<i64>,
    pub detail_memo: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreateRecurringRuleResult {
    pub rule_id: i64,
    pub generated_count: usize,
    pub first_transaction_id: Option<i64>,
}

#[derive(Debug, Serialize)]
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

pub struct RecurringService {
    pool: SqlitePool,
}

impl RecurringService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// The first and last date a recurring rule may cover right now:
    /// `recurring_period_limits` for today, clamped to the years actually
    /// seeded in HOLIDAYS_STANDARD (holidays are seeded at startup, so an app
    /// left running across New Year has one seeded year less ahead). The
    /// last date stops one year before the last seeded year: a "next
    /// business day" shift from Dec 31 walks into January, whose holidays
    /// must be seeded too (scan2-R7; the startup seeding covers one year
    /// more than `recurring_period_limits`, so this costs nothing normally).
    /// The recurring screen asks for these so its date pickers, pre-check and
    /// error message use the same bounds (latent-audit M15 / M18).
    pub async fn period_limits(&self) -> Result<(NaiveDate, NaiveDate), RecurringError> {
        let (mut first, mut last) = recurring_period_limits(chrono::Local::now().date_naive());
        let (seeded_first, seeded_last): (Option<String>, Option<String>) =
            sqlx::query_as(sql_queries::HOLIDAYS_STANDARD_JP_DATE_RANGE)
                .fetch_one(&self.pool)
                .await?;
        let year_of = |d: &str| d.get(..4).and_then(|y| y.parse::<i32>().ok());
        if let Some(y) = seeded_first.as_deref().and_then(year_of) {
            first = first.max(NaiveDate::from_ymd_opt(y, 1, 1).unwrap_or(first));
        }
        if let Some(y) = seeded_last.as_deref().and_then(year_of) {
            last = last.min(NaiveDate::from_ymd_opt(y - 1, 12, 31).unwrap_or(last));
        }
        Ok((first, last))
    }

    /// Save a recurring rule and generate the matching IS_SCHEDULED=1 occurrences
    /// in a single transaction. Each generated TRANSACTIONS_HEADER row carries
    /// the new RULE_ID — that is the only marker tying occurrences back to the
    /// rule, so confirming or deleting individual rows leaves the rest untouched.
    /// Returns the new RULE_ID, the number of occurrences generated, and the
    /// first generated TRANSACTION_ID (if any) for callers that want to surface
    /// it in a result message.
    pub async fn create_rule_with_instances(
        &self,
        user_id: i64,
        request: SaveRecurringRuleRequest,
    ) -> Result<CreateRecurringRuleResult, RecurringError> {
        // ----- Parse + validate inputs -----
        let start = NaiveDate::parse_from_str(&request.start_date, "%Y-%m-%d")
            .map_err(|_| RecurringError::Validation(
                format!("Invalid start_date: {}", request.start_date)
            ))?;
        let end = NaiveDate::parse_from_str(&request.end_date, "%Y-%m-%d")
            .map_err(|_| RecurringError::Validation(
                format!("Invalid end_date: {}", request.end_date)
            ))?;
        if start > end {
            return Err(RecurringError::Validation(
                "start_date must be on or before end_date".to_string(),
            ));
        }
        // Latent-audit L13 — shifting a daily occurrence off a holiday lands
        // it on a day that already has one (or past the end date), so a
        // daily rule has no holiday shift.
        if request.period_unit == consts::PERIOD_UNIT_DAY
            && request.holiday_shift_type != consts::HOLIDAY_SHIFT_NONE
        {
            return Err(RecurringError::Validation(
                "Holiday shift is not available for a daily rule".to_string(),
            ));
        }
        if request.detail.item_name.trim().is_empty() {
            return Err(RecurringError::Validation(
                "DETAIL.item_name must not be empty".to_string(),
            ));
        }

        // Latent-audit M16 — apply the same write validation as a normal
        // transaction (TransactionService::save_transaction_header /
        // add_transaction_detail); without it every generated occurrence
        // could carry a value the regular edit path later rejects.
        if crate::services::transaction::missing_required_account(
            &request.category1_code,
            &request.from_account_code,
            &request.to_account_code,
        ) {
            return Err(RecurringError::AccountRequired);
        }
        if request.category1_code == "TRANSFER"
            && request.from_account_code == request.to_account_code
        {
            return Err(RecurringError::TransferSameAccount);
        }
        // scan2-R6 — the detail carries its header's category1, as
        // TransactionService::ensure_detail_category1_matches requires for a
        // normal transaction (latent-audit M2); a mismatch would put every
        // occurrence in the wrong aggregation group.
        if request.detail.category1_code != request.category1_code {
            return Err(RecurringError::Validation(
                "Detail category must match the transaction's category".to_string(),
            ));
        }
        if ![consts::TAX_ROUND_DOWN, consts::TAX_ROUND_HALF_UP, consts::TAX_ROUND_UP]
            .contains(&request.tax_rounding_type)
        {
            return Err(RecurringError::Validation(
                "Invalid tax rounding type".to_string(),
            ));
        }
        if ![consts::TAX_INCLUDED, consts::TAX_EXCLUDED].contains(&request.tax_included_type) {
            return Err(RecurringError::Validation(
                "Invalid tax included type".to_string(),
            ));
        }
        if request.detail.amount < 0 || request.detail.amount > 999_999_999 {
            return Err(RecurringError::Validation(
                "DETAIL.amount must be between 0 and 999,999,999".to_string(),
            ));
        }
        if request.detail.tax_rate < 0 || request.detail.tax_rate > 100 {
            return Err(RecurringError::Validation(
                "DETAIL.tax_rate must be between 0 and 100".to_string(),
            ));
        }
        if request.detail.tax_amount < 0 {
            return Err(RecurringError::Validation(
                "DETAIL.tax_amount cannot be negative".to_string(),
            ));
        }
        // Latent-audit M17 — the rule has exactly one detail, so its total
        // is derived from it the same way a transaction header's
        // recommended total is; the request's `total_amount` is ignored.
        // A typed total defaulted to 0 and was never checked against the
        // detail, which generated 0-yen occurrences.
        let total_amount = crate::services::transaction::calculate_recommended_total_with_settings(
            &[crate::services::transaction::DetailForRecalc {
                amount: request.detail.amount,
                amount_including_tax: request.detail.amount_including_tax,
                tax_rate: i64::from(request.detail.tax_rate),
            }],
            request.tax_rounding_type,
            request.tax_included_type,
        );
        if !(0..=999_999_999).contains(&total_amount) {
            return Err(RecurringError::Validation(
                "TOTAL_AMOUNT must be between 0 and 999,999,999".to_string(),
            ));
        }
        // The shop / product must belong to this user (latent-audit L2).
        use crate::services::transaction::owned_by_user;
        if !owned_by_user(&self.pool, sql_queries::SHOP_EXISTS_FOR_USER, user_id, request.shop_id).await? {
            return Err(RecurringError::Validation("Shop not found".to_string()));
        }
        if !owned_by_user(
            &self.pool,
            sql_queries::PRODUCT_EXISTS_FOR_USER,
            user_id,
            request.detail.product_id,
        )
        .await?
        {
            return Err(RecurringError::Validation("Product not found".to_string()));
        }

        // Bounded-field length checks (Issue #37 Phase 2-3, character count).
        validation::validate_optional_max_chars(
            "Rule name",
            request.rule_name.as_ref(),
            consts::MAX_RULE_NAME_LEN,
        )
        .map_err(RecurringError::Validation)?;
        validation::validate_max_chars(
            "Item name",
            &request.detail.item_name,
            consts::MAX_ITEM_NAME_LEN,
        )
        .map_err(RecurringError::Validation)?;
        validation::validate_memo("Header memo", request.header_memo.as_ref())
            .map_err(RecurringError::Validation)?;
        validation::validate_memo("Detail memo", request.detail.detail_memo.as_ref())
            .map_err(RecurringError::Validation)?;

        // Latent-audit M15 / M18 — the period must stay within the years with
        // seeded holiday data. Checked after the input-only validation above,
        // since it reads the holiday table.
        let (first, last) = self.period_limits().await?;
        if start < first || end > last {
            return Err(RecurringError::PeriodOutOfRange { first, last });
        }

        // A daily rule's anchor defaults to the start date when blank, and
        // must not lie after the end date: the series only walks forward
        // from the anchor, so a late anchor silently created a rule with
        // missing or zero occurrences (latent-scan2 R2).
        let is_daily = request.period_unit == consts::PERIOD_UNIT_DAY;
        let anchor_date = match request.anchor_date.as_deref().map(str::trim) {
            Some("") | None if is_daily => Some(start),
            Some("") | None => None,
            Some(s) => Some(NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| {
                RecurringError::Validation(format!("Invalid anchor_date: {}", s))
            })?),
        };
        if is_daily && anchor_date.is_some_and(|a| a > end) {
            return Err(RecurringError::Validation(
                "anchor_date must be on or before end_date".to_string(),
            ));
        }
        let columns = CycleColumns {
            period_unit: request.period_unit.clone(),
            period_interval: request.period_interval,
            anchor_date,
            day_of_week: request.day_of_week,
            month_day_rule_type: request.month_day_rule_type.clone(),
            day_of_month: request.day_of_month,
            week_of_month: request.week_of_month,
            month_of_year: request.month_of_year,
            holiday_shift_type: request.holiday_shift_type,
        };
        let spec = columns_to_cyclic_spec(&columns).map_err(RecurringError::Validation)?;

        // ----- Fetch holidays (only when shift may apply) -----
        let holidays = if matches!(spec.holiday_shift, HolidayShift::None) {
            HashSet::new()
        } else {
            self.fetch_holidays_for(user_id, start, end).await?
        };

        let dates = generate_dates_within_shift_window(&spec, start, end, &holidays)
            .map_err(|date| RecurringError::HolidayShiftTooLong { date })?;

        // ----- Persist rule + instances atomically -----
        let mut tx = self.pool.begin().await?;

        let header_memo_id = match &request.header_memo {
            Some(text) if !text.trim().is_empty() => {
                let r = sqlx::query(sql_queries::MEMO_INSERT)
                    .bind(user_id)
                    .bind(text)
                    .execute(&mut *tx)
                    .await?;
                Some(r.last_insert_rowid())
            }
            _ => None,
        };

        let detail_memo_id = match &request.detail.detail_memo {
            Some(text) if !text.trim().is_empty() => {
                let r = sqlx::query(sql_queries::MEMO_INSERT)
                    .bind(user_id)
                    .bind(text)
                    .execute(&mut *tx)
                    .await?;
                Some(r.last_insert_rowid())
            }
            _ => None,
        };

        let rule_result = sqlx::query(sql_queries::RECURRING_RULES_INSERT)
            .bind(user_id)
            .bind(&request.rule_name)
            .bind(&columns.period_unit)
            .bind(columns.period_interval as i64)
            .bind(columns.anchor_date.map(|d| d.format("%Y-%m-%d").to_string()))
            .bind(columns.day_of_week.map(|v| v as i64))
            .bind(&columns.month_day_rule_type)
            .bind(columns.day_of_month.map(|v| v as i64))
            .bind(columns.week_of_month.map(|v| v as i64))
            .bind(columns.month_of_year.map(|v| v as i64))
            .bind(columns.holiday_shift_type)
            .bind(start.format("%Y-%m-%d").to_string())
            .bind(end.format("%Y-%m-%d").to_string())
            .bind(request.shop_id)
            .bind(&request.category1_code)
            .bind(&request.from_account_code)
            .bind(&request.to_account_code)
            .bind(total_amount)
            .bind(request.tax_rounding_type)
            .bind(request.tax_included_type)
            .bind(header_memo_id)
            .execute(&mut *tx)
            .await?;
        let rule_id = rule_result.last_insert_rowid();

        sqlx::query(sql_queries::RECURRING_RULE_DETAILS_INSERT)
            .bind(rule_id)
            .bind(user_id)
            .bind(&request.detail.category1_code)
            .bind(&request.detail.category2_code)
            .bind(&request.detail.category3_code)
            .bind(&request.detail.item_name)
            .bind(request.detail.amount)
            .bind(request.detail.tax_amount)
            .bind(request.detail.tax_rate)
            .bind(request.detail.amount_including_tax)
            .bind(detail_memo_id)
            .execute(&mut *tx)
            .await?;

        let mut first_id: Option<i64> = None;

        for date in &dates {
            let datetime_str = format!("{} 00:00:00", date.format("%Y-%m-%d"));
            let header_result =
                sqlx::query(sql_queries::TRANSACTIONS_HEADER_INSERT_FOR_RECURRING)
                    .bind(user_id)
                    .bind(request.shop_id)
                    .bind(&datetime_str)
                    .bind(&request.category1_code)
                    .bind(&request.from_account_code)
                    .bind(&request.to_account_code)
                    .bind(total_amount)
                    .bind(request.tax_rounding_type)
                    .bind(request.tax_included_type)
                    .bind(header_memo_id)
                    .bind(rule_id)
                    .execute(&mut *tx)
                    .await?;
            let header_id = header_result.last_insert_rowid();
            if first_id.is_none() {
                first_id = Some(header_id);
            }

            sqlx::query(sql_queries::TRANSACTION_DETAIL_INSERT_FULL)
                .bind(header_id)
                .bind(user_id)
                .bind(&request.detail.category1_code)
                .bind(&request.detail.category2_code)
                .bind(&request.detail.category3_code)
                .bind(&request.detail.item_name)
                .bind(request.detail.amount)
                .bind(request.detail.tax_amount)
                .bind(request.detail.tax_rate)
                .bind(request.detail.amount_including_tax)
                .bind(request.detail.product_id)
                .bind(detail_memo_id)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;

        Ok(CreateRecurringRuleResult {
            rule_id,
            generated_count: dates.len(),
            first_transaction_id: first_id,
        })
    }

    /// List all active recurring rules for a user, with each rule's currently
    /// materialized occurrence count. Used by the rule list UI to show what
    /// the user has registered and how many TRANSACTIONS_HEADER rows each
    /// rule currently owns.
    pub async fn list_rules(
        &self,
        user_id: i64,
    ) -> Result<Vec<RecurringRuleSummary>, RecurringError> {
        use sqlx::Row;

        let rows = sqlx::query(sql_queries::RECURRING_RULES_LIST_BY_USER)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let summaries = rows
            .into_iter()
            .map(|row| RecurringRuleSummary {
                rule_id: row.get::<i64, _>("RULE_ID"),
                rule_name: row.get::<Option<String>, _>("RULE_NAME"),
                period_unit: row.get::<String, _>("PERIOD_UNIT"),
                period_interval: row.get::<i64, _>("PERIOD_INTERVAL"),
                start_date: row.get::<String, _>("START_DATE"),
                end_date: row.get::<String, _>("END_DATE"),
                total_amount: row.get::<i64, _>("TOTAL_AMOUNT"),
                holiday_shift_type: row.get::<i32, _>("HOLIDAY_SHIFT_TYPE"),
                occurrence_count: row.get::<i64, _>("OCCURRENCE_COUNT"),
            })
            .collect();

        Ok(summaries)
    }

    /// Delete a recurring rule. The user picks one of two semantics in the UI:
    ///
    /// - `cascade = true`  → also drop the rule's still-scheduled
    ///   TRANSACTIONS_HEADERs (and their DETAILs via the existing FK).
    ///   Occurrences already confirmed (`IS_SCHEDULED = 0`) are real
    ///   transactions: they are kept and detached, never deleted
    ///   (latent-audit H2).
    /// - `cascade = false` → keep the generated occurrences as standalone
    ///   scheduled transactions; only their `RULE_ID` is cleared so they no
    ///   longer reference the now-deleted rule.
    ///
    /// Either way the rule itself and its `RECURRING_RULE_DETAILS` row go away
    /// (the latter via `ON DELETE CASCADE`). All steps run inside one
    /// transaction so a partial failure leaves nothing dangling.
    pub async fn delete_rule(
        &self,
        user_id: i64,
        rule_id: i64,
        cascade: bool,
    ) -> Result<(), RecurringError> {
        let mut tx = self.pool.begin().await?;

        if cascade {
            sqlx::query(sql_queries::TRANSACTIONS_HEADER_DELETE_BY_RULE)
                .bind(rule_id)
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
        }
        // Detach whatever is left: every occurrence in detach mode, and the
        // confirmed ones the cascade path deliberately kept.
        sqlx::query(sql_queries::TRANSACTIONS_HEADER_DETACH_FROM_RULE)
            .bind(rule_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

        // The rule delete itself must hit exactly one row. Zero means the
        // rule was already removed (concurrent op from another window, or
        // a stale/foreign rule_id) — return NotFound instead of committing
        // an empty transaction and showing a fake success toast. The prior
        // cascade/detach step tolerates zero rows because a fresh rule can
        // legitimately have no materialized occurrences.
        let result = sqlx::query(sql_queries::RECURRING_RULES_DELETE)
            .bind(rule_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(RecurringError::NotFound);
        }

        tx.commit().await?;
        Ok(())
    }

    /// Fetch holidays applicable to this user within a window slightly wider than
    /// [start, end] — HolidayShift::Prev/Next can land outside the rule's period
    /// (e.g. Jan 1 holiday shifted back to Dec 31 of the previous year), so we
    /// pad ±14 days to cover any plausible chain of consecutive non-business days.
    async fn fetch_holidays_for(
        &self,
        user_id: i64,
        start: NaiveDate,
        end: NaiveDate,
    ) -> Result<HashSet<NaiveDate>, RecurringError> {
        Ok(crate::services::holiday::fetch_holidays(&self.pool, user_id, start, end).await?)
    }
}

#[cfg(test)]
#[path = "unit_tests/recurring.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/recurring.rs"]
mod latent_audit;
