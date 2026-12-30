use super::*;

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
/// 範囲の前後 [`consts::HOLIDAY_SHIFT_WINDOW_DAYS`] 日まで広げて作る。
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
/// than [`consts::HOLIDAY_SHIFT_WINDOW_DAYS`]: candidates are generated only that far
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

pub(super) fn generate_dates_inner(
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
        let pad = Days::new(consts::HOLIDAY_SHIFT_WINDOW_DAYS);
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
            if (s - d).num_days().unsigned_abs() > consts::HOLIDAY_SHIFT_WINDOW_DAYS && too_far.is_none() {
                too_far = Some(d);
            }
            (in_period(d) || in_period(s)).then_some(s)
        })
        .collect();
    shifted.sort();
    (shifted, too_far)
}

pub(super) fn generate_daily(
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
pub(super) fn derive_weekly_anchor(start: NaiveDate, weekday: Weekday) -> NaiveDate {
    let start_w = start.weekday().num_days_from_monday();
    let target_w = weekday.num_days_from_monday();
    let diff = (target_w + 7 - start_w) % 7;
    start + Days::new(diff as u64)
}

/// The series is phased by the first `weekday` on or after `start` (the
/// period start); `lo..=hi` is the generation window, which may reach a
/// little before `start` when a holiday shift applies (latent-scan2 R1).
pub(super) fn generate_weekly(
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
pub(super) fn nth_weekday_of_month(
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
pub(super) fn generate_monthly(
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
pub(super) fn generate_yearly(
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
