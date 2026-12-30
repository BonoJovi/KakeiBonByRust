use super::*;

pub(super) fn weekday_to_iso(w: Weekday) -> u32 {
    w.number_from_monday()
}

pub(super) fn iso_to_weekday(n: u32) -> Option<Weekday> {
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
            let (rule_type, day, week, day_of_week) = monthly_rule_to_columns(day_rule);
            CycleColumns {
                period_unit: PERIOD_UNIT_MONTH.to_string(),
                period_interval: *interval,
                anchor_date: None,
                day_of_week: day_of_week,
                month_day_rule_type: Some(rule_type.to_string()),
                day_of_month: day,
                week_of_month: week,
                month_of_year: None,
                holiday_shift_type,
            }
        }
        Cycle::Yearly { interval, month, day_rule } => {
            let (rule_type, day, week, day_of_week) = monthly_rule_to_columns(day_rule);
            CycleColumns {
                period_unit: PERIOD_UNIT_YEAR.to_string(),
                period_interval: *interval,
                anchor_date: None,
                day_of_week: day_of_week,
                month_day_rule_type: Some(rule_type.to_string()),
                day_of_month: day,
                week_of_month: week,
                month_of_year: Some(*month),
                holiday_shift_type,
            }
        }
    }
}

pub(super) fn monthly_rule_to_columns(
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
            let day_of_week = cols
                .day_of_week
                .ok_or_else(|| "PERIOD_UNIT='WEEK' requires DAY_OF_WEEK".to_string())?;
            let weekday = iso_to_weekday(day_of_week)
                .ok_or_else(|| format!("invalid DAY_OF_WEEK (must be 1..=7, got {})", day_of_week))?;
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

pub(super) fn columns_to_monthly_rule(cols: &CycleColumns) -> Result<MonthlyDayRule, String> {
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
            let day_of_week = cols
                .day_of_week
                .ok_or_else(|| "MONTH_DAY_RULE_TYPE='NTH_WEEKDAY' requires DAY_OF_WEEK".to_string())?;
            let weekday = iso_to_weekday(day_of_week)
                .ok_or_else(|| format!("invalid DAY_OF_WEEK (must be 1..=7, got {})", day_of_week))?;
            Ok(MonthlyDayRule::NthWeekday { week, weekday })
        }
        other => Err(format!("invalid MONTH_DAY_RULE_TYPE: {}", other)),
    }
}
