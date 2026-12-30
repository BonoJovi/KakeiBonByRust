//! Enums and data structs of `services/recurring.rs`.

use serde::{Deserialize, Serialize};
use chrono::{NaiveDate, Weekday};
use crate::types::holiday::HolidayShift;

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
