use super::*;
use super::columns::{iso_to_weekday, weekday_to_iso};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn no_holidays() -> HashSet<NaiveDate> {
    HashSet::new()
}

fn spec_daily(interval: u32, anchor: NaiveDate) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Daily { interval, anchor },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_monthly_dom(interval: u32, day: u32) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Monthly {
            interval,
            day_rule: MonthlyDayRule::DayOfMonth { day },
        },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_weekly(interval: u32, weekday: Weekday) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Weekly { interval, weekday },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_monthly_eom(interval: u32) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Monthly {
            interval,
            day_rule: MonthlyDayRule::EndOfMonth,
        },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_monthly_nth(interval: u32, week: u32, weekday: Weekday) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Monthly {
            interval,
            day_rule: MonthlyDayRule::NthWeekday { week, weekday },
        },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_monthly_dom_or_end(interval: u32, day: u32) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Monthly {
            interval,
            day_rule: MonthlyDayRule::DayOfMonthOrEnd { day },
        },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_yearly_dom(interval: u32, month: u32, day: u32) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Yearly {
            interval,
            month,
            day_rule: MonthlyDayRule::DayOfMonth { day },
        },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_yearly_dom_or_end(interval: u32, month: u32, day: u32) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Yearly {
            interval,
            month,
            day_rule: MonthlyDayRule::DayOfMonthOrEnd { day },
        },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_yearly_eom(interval: u32, month: u32) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Yearly {
            interval,
            month,
            day_rule: MonthlyDayRule::EndOfMonth,
        },
        holiday_shift: HolidayShift::None,
    }
}

fn spec_yearly_nth(interval: u32, month: u32, week: u32, weekday: Weekday) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Yearly {
            interval,
            month,
            day_rule: MonthlyDayRule::NthWeekday { week, weekday },
        },
        holiday_shift: HolidayShift::None,
    }
}

/// ❶ n 日毎（最も単純）。anchor=start、両端含む。
#[test]
fn case1_daily_every_7_days_inclusive() {
    let result = generate_dates(
        &spec_daily(7, d(2026, 1, 1)),
        d(2026, 1, 1),
        d(2026, 1, 22),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 1), d(2026, 1, 8), d(2026, 1, 15), d(2026, 1, 22)]
    );
}

/// ❶' anchor が start より前にある場合、start 以降のみ採用。
#[test]
fn case1b_daily_anchor_before_start() {
    // anchor=1/1 で 7 日刻み、ただし期間は 1/15 から
    let result = generate_dates(
        &spec_daily(7, d(2026, 1, 1)),
        d(2026, 1, 15),
        d(2026, 1, 30),
        &no_holidays(),
    );
    assert_eq!(result, vec![d(2026, 1, 15), d(2026, 1, 22), d(2026, 1, 29)]);
}

/// ❷ n 月毎・同日（毎月 25 日）。
#[test]
fn case2_monthly_same_day_25th() {
    let result = generate_dates(
        &spec_monthly_dom(1, 25),
        d(2026, 1, 1),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 25), d(2026, 2, 25), d(2026, 3, 25), d(2026, 4, 25)]
    );
}

/// ❸ start 日が指定日より後 → 同月をスキップ。
#[test]
fn case3_monthly_start_after_target_day() {
    let result = generate_dates(
        &spec_monthly_dom(1, 25),
        d(2026, 1, 26),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 2, 25), d(2026, 3, 25), d(2026, 4, 25)]
    );
}

/// ❹ 隔月（interval=2）は start を含む月から起算（案α）。
#[test]
fn case4_bimonthly_starts_from_start_month() {
    let result = generate_dates(
        &spec_monthly_dom(2, 25),
        d(2026, 1, 1),
        d(2026, 6, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 25), d(2026, 3, 25), d(2026, 5, 25)]
    );
}

/// ❺ DAY_OF_MONTH=31 は存在しない月をスキップ（案A）。
#[test]
fn case5_day_31_skips_short_months() {
    let result = generate_dates(
        &spec_monthly_dom(1, 31),
        d(2026, 1, 1),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(result, vec![d(2026, 1, 31), d(2026, 3, 31)]);
}

/// W❶ 毎週月曜（start=木曜 → 最初の月曜は 1/5）。
#[test]
fn case_w1_weekly_monday_from_thursday() {
    let result = generate_dates(
        &spec_weekly(1, Weekday::Mon),
        d(2026, 1, 1),
        d(2026, 1, 31),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 5), d(2026, 1, 12), d(2026, 1, 19), d(2026, 1, 26)]
    );
}

/// W❷ 隔週月曜（interval=2、start=木曜 → 最初の月曜は 1/5）。
#[test]
fn case_w2_biweekly_monday_from_thursday() {
    let result = generate_dates(
        &spec_weekly(2, Weekday::Mon),
        d(2026, 1, 1),
        d(2026, 2, 28),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 5), d(2026, 1, 19), d(2026, 2, 2), d(2026, 2, 16)]
    );
}

/// W❸ start が指定曜日と一致（start 自身を anchor 採用）。
#[test]
fn case_w3_weekly_thursday_from_thursday() {
    let result = generate_dates(
        &spec_weekly(1, Weekday::Thu),
        d(2026, 1, 1),
        d(2026, 1, 22),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 1), d(2026, 1, 8), d(2026, 1, 15), d(2026, 1, 22)]
    );
}

/// W❹ 隔週で start が指定曜日と一致。
#[test]
fn case_w4_biweekly_thursday_from_thursday() {
    let result = generate_dates(
        &spec_weekly(2, Weekday::Thu),
        d(2026, 1, 1),
        d(2026, 2, 28),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![
            d(2026, 1, 1),
            d(2026, 1, 15),
            d(2026, 1, 29),
            d(2026, 2, 12),
            d(2026, 2, 26)
        ]
    );
}

/// EOM❶ 毎月末。
#[test]
fn case_eom1_monthly_end_of_month() {
    let result = generate_dates(
        &spec_monthly_eom(1),
        d(2026, 1, 1),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 31), d(2026, 2, 28), d(2026, 3, 31), d(2026, 4, 30)]
    );
}

/// EOM❷ 隔月末。
#[test]
fn case_eom2_bimonthly_end_of_month() {
    let result = generate_dates(
        &spec_monthly_eom(2),
        d(2026, 1, 1),
        d(2026, 6, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 31), d(2026, 3, 31), d(2026, 5, 31)]
    );
}

/// EOM❸ うるう年 2 月（2024 年）。
#[test]
fn case_eom3_leap_year_february() {
    let result = generate_dates(
        &spec_monthly_eom(1),
        d(2024, 2, 1),
        d(2024, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2024, 2, 29), d(2024, 3, 31), d(2024, 4, 30)]
    );
}

/// EOM❹ start が直前の月末より後（その月をスキップせず、月末は含まれる）。
#[test]
fn case_eom4_start_after_previous_month_end() {
    let result = generate_dates(
        &spec_monthly_eom(1),
        d(2026, 3, 1),
        d(2026, 5, 31),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 3, 31), d(2026, 4, 30), d(2026, 5, 31)]
    );
}

/// NW❶ 第4木曜日（4 回月と 5 回月が混在）。
#[test]
fn case_nw1_4th_thursday_mixed_4_and_5_occurrences() {
    let result = generate_dates(
        &spec_monthly_nth(1, 4, Weekday::Thu),
        d(2026, 1, 1),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 22), d(2026, 2, 26), d(2026, 3, 26), d(2026, 4, 23)]
    );
}

/// NW❷ week=5 は最終出現で代用（5 回月はそのまま、4 回月は 4 回目）。
#[test]
fn case_nw2_5th_week_falls_back_to_last() {
    let result = generate_dates(
        &spec_monthly_nth(1, 5, Weekday::Thu),
        d(2026, 1, 1),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 29), d(2026, 2, 26), d(2026, 3, 26), d(2026, 4, 30)]
    );
}

/// NW❸ 第1日曜（月初が日曜の月を含む）。
#[test]
fn case_nw3_1st_sunday_including_first_of_month() {
    let result = generate_dates(
        &spec_monthly_nth(1, 1, Weekday::Sun),
        d(2026, 1, 1),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 4), d(2026, 2, 1), d(2026, 3, 1), d(2026, 4, 5)]
    );
}

/// NW❹ 隔月の第2金曜。
#[test]
fn case_nw4_bimonthly_2nd_friday() {
    let result = generate_dates(
        &spec_monthly_nth(2, 2, Weekday::Fri),
        d(2026, 1, 1),
        d(2026, 6, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 9), d(2026, 3, 13), d(2026, 5, 8)]
    );
}

/// case5b: DayOfMonthOrEnd=31 は短い月で月末代用される（case5 のスキップ版と対）。
#[test]
fn case5b_dom31_or_end_clamps_to_eom() {
    let result = generate_dates(
        &spec_monthly_dom_or_end(1, 31),
        d(2026, 1, 1),
        d(2026, 4, 30),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 1, 31), d(2026, 2, 28), d(2026, 3, 31), d(2026, 4, 30)]
    );
}

/// Y❶ 毎年 5/10（DayOfMonth）。
#[test]
fn case_y1_yearly_may_10th() {
    let result = generate_dates(
        &spec_yearly_dom(1, 5, 10),
        d(2026, 1, 1),
        d(2028, 12, 31),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 5, 10), d(2027, 5, 10), d(2028, 5, 10)]
    );
}

/// Y❷ 隔年 12月末（EndOfMonth）。
#[test]
fn case_y2_biyearly_december_end() {
    let result = generate_dates(
        &spec_yearly_eom(2, 12),
        d(2026, 1, 1),
        d(2030, 12, 31),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 12, 31), d(2028, 12, 31), d(2030, 12, 31)]
    );
}

/// Y❸ 毎年 11月第4木曜（NthWeekday、米国 Thanksgiving パターン）。
#[test]
fn case_y3_yearly_4th_thursday_of_november() {
    let result = generate_dates(
        &spec_yearly_nth(1, 11, 4, Weekday::Thu),
        d(2026, 1, 1),
        d(2028, 12, 31),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![d(2026, 11, 26), d(2027, 11, 25), d(2028, 11, 23)]
    );
}

/// Y❹ 毎年 2/29（DayOfMonth）→ うるう年以外はスキップ。
#[test]
fn case_y4_yearly_feb_29_skips_non_leap() {
    let result = generate_dates(
        &spec_yearly_dom(1, 2, 29),
        d(2024, 1, 1),
        d(2028, 12, 31),
        &no_holidays(),
    );
    assert_eq!(result, vec![d(2024, 2, 29), d(2028, 2, 29)]);
}

/// Y❹b 毎年 2/29（DayOfMonthOrEnd）→ 平年は 2/28 で代用。
#[test]
fn case_y4b_yearly_feb_29_or_end_clamps_in_non_leap() {
    let result = generate_dates(
        &spec_yearly_dom_or_end(1, 2, 29),
        d(2024, 1, 1),
        d(2028, 12, 31),
        &no_holidays(),
    );
    assert_eq!(
        result,
        vec![
            d(2024, 2, 29),
            d(2025, 2, 28),
            d(2026, 2, 28),
            d(2027, 2, 28),
            d(2028, 2, 29),
        ]
    );
}

fn spec_monthly_dom_with_shift(interval: u32, day: u32, shift: HolidayShift) -> CyclicSpec {
    CyclicSpec {
        cycle: Cycle::Monthly {
            interval,
            day_rule: MonthlyDayRule::DayOfMonth { day },
        },
        holiday_shift: shift,
    }
}

/// S❶ HolidayShift::None なら祝日が指定されていても無視（既存挙動の保証）。
#[test]
fn case_s1_shift_none_ignores_holidays() {
    let mut holidays = HashSet::new();
    holidays.insert(d(2026, 1, 15));
    let result = generate_dates(
        &spec_monthly_dom_with_shift(1, 15, HolidayShift::None),
        d(2026, 1, 1),
        d(2026, 1, 31),
        &holidays,
    );
    assert_eq!(result, vec![d(2026, 1, 15)]);
}

/// S❷ Prev：土曜の指定日 → 直前の金曜にシフト。
#[test]
fn case_s2_prev_saturday_to_friday() {
    // 2026-01-10 は土曜（2026-01-01 が木曜）
    let result = generate_dates(
        &spec_monthly_dom_with_shift(1, 10, HolidayShift::Prev),
        d(2026, 1, 1),
        d(2026, 1, 31),
        &no_holidays(),
    );
    assert_eq!(result, vec![d(2026, 1, 9)]);
}

/// S❸ Next：土曜の指定日 → 日曜をスキップして月曜へ（再帰ループ確認）。
#[test]
fn case_s3_next_saturday_to_monday_skips_sunday() {
    let result = generate_dates(
        &spec_monthly_dom_with_shift(1, 10, HolidayShift::Next),
        d(2026, 1, 1),
        d(2026, 1, 31),
        &no_holidays(),
    );
    assert_eq!(result, vec![d(2026, 1, 12)]);
}

/// S❹ Prev：祝日 + 土日の連続休日を超えて遡る（案A 確認）。
#[test]
fn case_s4_prev_chained_holidays() {
    // 2026-01-15(Thu) と 2026-01-14(Wed) を祝日にして、Prev で 1/13(Tue) まで遡らせる
    let mut holidays = HashSet::new();
    holidays.insert(d(2026, 1, 14));
    holidays.insert(d(2026, 1, 15));
    let result = generate_dates(
        &spec_monthly_dom_with_shift(1, 15, HolidayShift::Prev),
        d(2026, 1, 1),
        d(2026, 1, 31),
        &holidays,
    );
    assert_eq!(result, vec![d(2026, 1, 13)]);
}

/// S❺ Prev：1/1 が祝日 → 前年末にシフト（案I：範囲外でも採用）。
#[test]
fn case_s5_prev_falls_outside_range() {
    // 2026-01-01(Thu) を祝日として、Prev で 2025-12-31(Wed) にシフト
    let mut holidays = HashSet::new();
    holidays.insert(d(2026, 1, 1));
    let result = generate_dates(
        &spec_monthly_dom_with_shift(1, 1, HolidayShift::Prev),
        d(2026, 1, 1),
        d(2026, 1, 31),
        &holidays,
    );
    // 1/1 → 12/31（範囲外でも採用）。2/1(日) は暦日では範囲外だが、Prev で
    // 1/30(金) と範囲内に入るので採用する (latent-scan2 R1)。
    assert_eq!(result, vec![d(2025, 12, 31), d(2026, 1, 30)]);
}

/// More than 14 consecutive non-business days: day 1 / Prev with
/// 2026-01-17..=02-01 all holidays shifts Feb 1 back to Jan 16, beyond
/// the generation window, so creation is refused instead of silently
/// dropping it (CodeRabbit on #171). Exactly 14 days is still fine.
#[test]
fn shift_beyond_window_is_refused() {
    let spec = spec_monthly_dom_with_shift(1, 1, HolidayShift::Prev);
    let run = |from: NaiveDate, to: NaiveDate| -> HashSet<NaiveDate> {
        from.iter_days().take_while(|x| *x <= to).collect()
    };

    let long = run(d(2026, 1, 17), d(2026, 2, 1));
    assert!(
        generate_dates_within_shift_window(&spec, d(2026, 1, 16), d(2026, 1, 16), &long)
            .is_err()
    );

    // With Jan 20..=Feb 1 as holidays, Feb 1 shifts back 13 days to
    // Mon Jan 19: within the window, so it is generated.
    let short = run(d(2026, 1, 20), d(2026, 2, 1));
    assert_eq!(
        generate_dates_within_shift_window(&spec, d(2026, 1, 1), d(2026, 1, 31), &short),
        Ok(vec![d(2026, 1, 1), d(2026, 1, 19)])
    );
}

/// 入力境界：start > end は空。
#[test]
fn case_empty_when_start_after_end() {
    let result = generate_dates(
        &spec_daily(1, d(2026, 5, 10)),
        d(2026, 5, 10),
        d(2026, 5, 1),
        &no_holidays(),
    );
    assert!(result.is_empty());
}

// ========================================================================
// CyclicSpec ↔ CycleColumns ラウンドトリップ
// ========================================================================

fn roundtrip(spec: CyclicSpec) {
    let cols = cyclic_spec_to_columns(&spec);
    let back = columns_to_cyclic_spec(&cols).expect("roundtrip should succeed");
    assert_eq!(back, spec, "roundtrip mismatch via columns: {:?}", cols);
}

#[test]
fn roundtrip_daily() {
    roundtrip(CyclicSpec {
        cycle: Cycle::Daily { interval: 7, anchor: d(2026, 5, 1) },
        holiday_shift: HolidayShift::None,
    });
}

#[test]
fn roundtrip_weekly_each_weekday() {
    for &wd in &[
        Weekday::Mon, Weekday::Tue, Weekday::Wed, Weekday::Thu,
        Weekday::Fri, Weekday::Sat, Weekday::Sun,
    ] {
        roundtrip(CyclicSpec {
            cycle: Cycle::Weekly { interval: 2, weekday: wd },
            holiday_shift: HolidayShift::Prev,
        });
    }
}

#[test]
fn roundtrip_monthly_day_of_month() {
    roundtrip(CyclicSpec {
        cycle: Cycle::Monthly {
            interval: 1,
            day_rule: MonthlyDayRule::DayOfMonth { day: 25 },
        },
        holiday_shift: HolidayShift::Next,
    });
}

#[test]
fn roundtrip_monthly_day_or_end() {
    roundtrip(CyclicSpec {
        cycle: Cycle::Monthly {
            interval: 1,
            day_rule: MonthlyDayRule::DayOfMonthOrEnd { day: 31 },
        },
        holiday_shift: HolidayShift::None,
    });
}

#[test]
fn roundtrip_monthly_end_of_month() {
    roundtrip(CyclicSpec {
        cycle: Cycle::Monthly {
            interval: 2,
            day_rule: MonthlyDayRule::EndOfMonth,
        },
        holiday_shift: HolidayShift::None,
    });
}

#[test]
fn roundtrip_monthly_nth_weekday() {
    roundtrip(CyclicSpec {
        cycle: Cycle::Monthly {
            interval: 1,
            day_rule: MonthlyDayRule::NthWeekday { week: 4, weekday: Weekday::Thu },
        },
        holiday_shift: HolidayShift::None,
    });
}

#[test]
fn roundtrip_yearly_day_of_month() {
    roundtrip(CyclicSpec {
        cycle: Cycle::Yearly {
            interval: 1,
            month: 4,
            day_rule: MonthlyDayRule::DayOfMonth { day: 1 },
        },
        holiday_shift: HolidayShift::Next,
    });
}

#[test]
fn roundtrip_yearly_nth_weekday() {
    roundtrip(CyclicSpec {
        cycle: Cycle::Yearly {
            interval: 1,
            month: 11,
            day_rule: MonthlyDayRule::NthWeekday { week: 5, weekday: Weekday::Fri },
        },
        holiday_shift: HolidayShift::Prev,
    });
}

// ========================================================================
// 失敗ケース（不正な DB row → CyclicSpec の検証）
// ========================================================================

fn cols_minimal_daily() -> CycleColumns {
    cyclic_spec_to_columns(&CyclicSpec {
        cycle: Cycle::Daily { interval: 1, anchor: d(2026, 1, 1) },
        holiday_shift: HolidayShift::None,
    })
}

#[test]
fn err_invalid_holiday_shift_type() {
    let mut cols = cols_minimal_daily();
    cols.holiday_shift_type = 99;
    assert!(columns_to_cyclic_spec(&cols).is_err());
}

#[test]
fn err_daily_without_anchor() {
    let mut cols = cols_minimal_daily();
    cols.anchor_date = None;
    assert!(columns_to_cyclic_spec(&cols).is_err());
}

#[test]
fn err_weekly_invalid_dow() {
    let mut cols = cyclic_spec_to_columns(&CyclicSpec {
        cycle: Cycle::Weekly { interval: 1, weekday: Weekday::Mon },
        holiday_shift: HolidayShift::None,
    });
    cols.day_of_week = Some(0);
    assert!(columns_to_cyclic_spec(&cols).is_err());
    cols.day_of_week = Some(8);
    assert!(columns_to_cyclic_spec(&cols).is_err());
}

/// An interval above MAX_PERIOD_INTERVAL is rejected: the generators step
/// months / years with signed arithmetic, so a huge value turned into a
/// negative step (CodeRabbit on #171). The limit itself is accepted.
#[test]
fn err_interval_above_max() {
    let mut cols = cyclic_spec_to_columns(&CyclicSpec {
        cycle: Cycle::Monthly { interval: 1, day_rule: MonthlyDayRule::DayOfMonth { day: 15 } },
        holiday_shift: HolidayShift::Prev,
    });
    cols.period_interval = crate::consts::MAX_PERIOD_INTERVAL;
    assert!(columns_to_cyclic_spec(&cols).is_ok());
    cols.period_interval = crate::consts::MAX_PERIOD_INTERVAL + 1;
    assert!(columns_to_cyclic_spec(&cols).is_err());
    cols.period_interval = u32::MAX;
    assert!(columns_to_cyclic_spec(&cols).is_err());
}

#[test]
fn err_monthly_missing_rule_type() {
    let mut cols = cyclic_spec_to_columns(&CyclicSpec {
        cycle: Cycle::Monthly { interval: 1, day_rule: MonthlyDayRule::DayOfMonth { day: 10 } },
        holiday_shift: HolidayShift::None,
    });
    cols.month_day_rule_type = None;
    assert!(columns_to_cyclic_spec(&cols).is_err());
}

#[test]
fn err_yearly_invalid_month() {
    let mut cols = cyclic_spec_to_columns(&CyclicSpec {
        cycle: Cycle::Yearly {
            interval: 1, month: 6,
            day_rule: MonthlyDayRule::DayOfMonth { day: 1 },
        },
        holiday_shift: HolidayShift::None,
    });
    cols.month_of_year = Some(13);
    assert!(columns_to_cyclic_spec(&cols).is_err());
}

#[test]
fn err_invalid_period_unit() {
    let mut cols = cols_minimal_daily();
    cols.period_unit = "WEIRD".to_string();
    assert!(columns_to_cyclic_spec(&cols).is_err());
}

#[test]
fn iso_weekday_mapping() {
    // ISO 8601: Mon=1, Tue=2, ..., Sun=7
    assert_eq!(weekday_to_iso(Weekday::Mon), 1);
    assert_eq!(weekday_to_iso(Weekday::Sun), 7);
    assert_eq!(iso_to_weekday(1), Some(Weekday::Mon));
    assert_eq!(iso_to_weekday(7), Some(Weekday::Sun));
    assert_eq!(iso_to_weekday(0), None);
    assert_eq!(iso_to_weekday(8), None);
}

// Issue #37 Phase 2-3 — bounded-field length checks must count
// characters (not bytes). The validation runs before any DB I/O, so
// we exercise it against an empty in-memory pool.

fn minimal_request() -> SaveRecurringRuleRequest {
    SaveRecurringRuleRequest {
        rule_name: None,
        period_unit: "DAY".to_string(),
        period_interval: 1,
        anchor_date: Some("2026-01-01".to_string()),
        day_of_week: None,
        month_day_rule_type: None,
        day_of_month: None,
        week_of_month: None,
        month_of_year: None,
        holiday_shift_type: 0,
        start_date: "2026-01-01".to_string(),
        end_date: "2026-01-01".to_string(),
        shop_id: None,
        category1_code: "EXPENSE".to_string(),
        from_account_code: "BANK".to_string(),
        to_account_code: "OUT".to_string(),
        tax_rounding_type: 0,
        tax_included_type: 1,
        header_memo: None,
        detail: SaveRecurringRuleDetailRequest {
            category1_code: "EXPENSE".to_string(),
            category2_code: None,
            category3_code: None,
            item_name: "test".to_string(),
            amount: 100,
            tax_amount: 0,
            tax_rate: 0,
            amount_including_tax: Some(100),
            product_id: None,
            detail_memo: None,
        },
    }
}

async fn empty_pool() -> SqlitePool {
    SqlitePool::connect(":memory:").await.unwrap()
}

#[tokio::test]
async fn test_create_rule_rejects_over_max_chars_of_multibyte_rule_name() {
    let service = RecurringService::new(empty_pool().await);

    let mut request = minimal_request();
    request.rule_name = Some("あ".repeat(consts::MAX_RULE_NAME_LEN + 1));

    let err = service.create_rule_with_instances(2, request).await.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_RULE_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

#[tokio::test]
async fn test_create_rule_rejects_over_max_chars_of_multibyte_item_name() {
    let service = RecurringService::new(empty_pool().await);

    let mut request = minimal_request();
    request.detail.item_name = "あ".repeat(consts::MAX_ITEM_NAME_LEN + 1);

    let err = service.create_rule_with_instances(2, request).await.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_ITEM_NAME_LEN.to_string()),
        "error should reference the limit: {}", message);
}

#[tokio::test]
async fn test_create_rule_rejects_over_max_chars_of_multibyte_header_memo() {
    let service = RecurringService::new(empty_pool().await);

    let mut request = minimal_request();
    request.header_memo = Some("メ".repeat(consts::MAX_MEMO_LEN + 1));

    let err = service.create_rule_with_instances(2, request).await.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_MEMO_LEN.to_string()),
        "error should reference the limit: {}", message);
}

#[tokio::test]
async fn test_create_rule_rejects_over_max_chars_of_multibyte_detail_memo() {
    let service = RecurringService::new(empty_pool().await);

    let mut request = minimal_request();
    request.detail.detail_memo = Some("メ".repeat(consts::MAX_MEMO_LEN + 1));

    let err = service.create_rule_with_instances(2, request).await.unwrap_err();
    let message = err.to_string();
    assert!(message.contains(&consts::MAX_MEMO_LEN.to_string()),
        "error should reference the limit: {}", message);
}

// Fable-5 review #8 — deleting a rule that no longer exists (concurrent
// removal from another window, foreign or stale rule_id) must return
// NotFound so the frontend shows a targeted toast instead of a fake
// "deleted" success. Matches the Shop/Manufacturer/Product master-audit
// contract (PR #75/#76/#77) and the category not_found rollout
// (PR #83).
#[tokio::test]
async fn test_delete_rule_returns_not_found_for_missing() {
    let pool = crate::test_helpers::database::setup_test_db().await;
    let service = RecurringService::new(pool);

    let result = service.delete_rule(2, 99999, false).await;
    assert!(matches!(result.unwrap_err(), RecurringError::NotFound));

    // cascade variant must behave identically — a rule that was never
    // there cannot have any generated occurrences to sweep.
    let result_cascade = service.delete_rule(2, 99999, true).await;
    assert!(matches!(result_cascade.unwrap_err(), RecurringError::NotFound));
}

// ---- From<RecurringError> for ApiError ------------------------------
// These tests pin the wire codes that the frontend classifier
// (`res/js/recurring-rule.js` — `err.code` branching) matches on.
// If a variant is renamed here or in api_error.rs, the JS side stops
// classifying its errors — hence the assertions on the stable
// `ApiError::CODE_*` constants. Mirrors the CategoryError /
// UserManagementError precedent (PR #100/#101).

#[test]
fn transfer_same_account_maps_to_transfer_same_account_code() {
    // Latent-audit M16 — same wire code as the transaction screen, so
    // recurring-rule.js can show `transaction_mgmt.transfer_same_account`.
    let err: ApiError = RecurringError::TransferSameAccount.into();
    assert_eq!(err.code, ApiError::CODE_TRANSFER_SAME_ACCOUNT);
}

#[test]
fn not_found_maps_to_not_found_code_with_recurring_rule_entity() {
    let err: ApiError = RecurringError::NotFound.into();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("recurring rule"));
}

#[test]
fn validation_preserves_message_and_omits_entity() {
    let err: ApiError = RecurringError::Validation(
        "Rule name must be 64 characters or less".to_string(),
    )
    .into();
    assert_eq!(err.code, ApiError::CODE_VALIDATION);
    assert!(err.message.contains("64 characters"));
    assert!(err.entity.is_none());
}

#[test]
fn database_error_maps_to_database_code() {
    let err: ApiError = RecurringError::Database(sqlx::Error::RowNotFound).into();
    assert_eq!(err.code, ApiError::CODE_DATABASE);
    assert!(err.entity.is_none());
}

#[test]
fn field_needle_message_survives_conversion_for_frontend_routing() {
    // The recurring-rule frontend dispatches bounded-field validation
    // errors to the right input by checking `err.message.startsWith(...)`
    // after gating on `err.code === 'validation'`. That contract needs
    // the four leading needles (`"Rule name must be"`, `"Item name must
    // be"`, `"Header memo must be"`, `"Detail memo must be"`) to reach
    // the wire verbatim — this test pins that.
    for needle in [
        "Rule name must be",
        "Item name must be",
        "Header memo must be",
        "Detail memo must be",
    ] {
        let message = format!("{} 64 characters or less", needle);
        let err: ApiError = RecurringError::Validation(message.clone()).into();
        assert_eq!(err.code, ApiError::CODE_VALIDATION);
        assert!(
            err.message.starts_with(needle),
            "wire message `{}` must start with `{}` for frontend field routing",
            err.message,
            needle
        );
    }
}
