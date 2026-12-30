//! Enums and data structs of `services/holiday.rs`.

/// 休日シフトの方向。
/// - DB 上は INTEGER (0/1/2) として `RECURRING_RULES.HOLIDAY_SHIFT_TYPE` /
///   `USERS.MONTH_PERIOD_HOLIDAY_SHIFT` に格納される。
/// - 変換は呼び出し側で行い、本モジュールは enum を直接受け取る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HolidayShift {
    /// 0: カレンダー通り（シフトなし）
    None,
    /// 1: 土日祝なら直前の平日（給料日想定）
    Prev,
    /// 2: 土日祝なら直後の平日（引落想定）
    Next,
}
