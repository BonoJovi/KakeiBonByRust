use crate::validation;
use crate::AppState;
use crate::services;
use crate::sql_queries;
use super::{get_session_user_id, get_user_database};

/// v2.4.0: 月次サイクル境界を holiday_shift 適用込みで返す。
/// shift が None なら祝日テーブルアクセスを省略する。
///
/// PR6 (Fable-5 #22): every entry point that reaches `services::period`
/// went through here with an unvalidated `month`. On the `HolidayShift::
/// None` fast path the frontend could send `month = 13`, which walked
/// into `resolve_day_or_end(_, 14, _)` → `end_of_month(_, 14)` and
/// panicked on `.expect("end_of_month: year/month must be valid")`.
/// Reject invalid months before either branch runs so no path below can
/// crash the backend thread. Out-of-range years are reported the same way
/// (latent-audit L10).
pub(crate) async fn monthly_bounds_with_shift_for(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    shift: services::holiday::HolidayShift,
) -> Result<(chrono::NaiveDate, chrono::NaiveDate), String> {
    if !(1..=12).contains(&month) {
        return Err(format!("Invalid month: {} (expected 1..=12)", month));
    }

    // The period helpers return None for a year chrono cannot represent
    // (latent-audit L10: they used to panic on `.expect`).
    let invalid_year = || format!("Invalid year: {}", year);

    if matches!(shift, services::holiday::HolidayShift::None) {
        return services::period::monthly_period_bounds(year, month, start_day)
            .ok_or_else(invalid_year);
    }

    let raw_start = chrono::NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| format!("Invalid year/month: {}/{}", year, month))?;
    let (next_year, next_month) = if month == 12 {
        (year.checked_add(1).ok_or_else(invalid_year)?, 1)
    } else {
        (year, month + 1)
    };
    // The holiday window only needs to reach past the period; when the month
    // after next is beyond chrono's range, the last representable date will
    // do (CodeRabbit on #153).
    let raw_end = services::period::end_of_month(next_year, next_month)
        .unwrap_or(chrono::NaiveDate::MAX);

    let holidays = services::holiday::fetch_holidays(pool, user_id, raw_start, raw_end)
        .await
        .map_err(|e| format!("Failed to load holidays: {}", e))?;

    services::period::monthly_period_bounds_with_shift(year, month, start_day, shift, &holidays)
        .ok_or_else(invalid_year)
}

pub(super) async fn fetch_period_settings(
    pool: &sqlx::SqlitePool,
    user_id: i64,
) -> Result<(u32, u32, u32, services::holiday::HolidayShift), String> {
    let row: (i64, i64, i64, i64) = sqlx::query_as(sql_queries::USER_GET_PERIOD_SETTINGS)
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|e| format!("Failed to load period settings: {}", e))?;
    let shift = services::holiday::HolidayShift::from_db_value(row.3 as i32)
        .unwrap_or(services::holiday::HolidayShift::None);
    Ok((row.0 as u32, row.1 as u32, row.2 as u32, shift))
}

#[tauri::command]
pub async fn get_user_period_settings(
    state: tauri::State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let (month_day, year_month, year_day, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;
    Ok(serde_json::json!({
        "month_period_start_day": month_day,
        "year_period_start_month": year_month,
        "year_period_start_day": year_day,
        "month_period_holiday_shift": month_shift.to_db_value(),
    }))
}

/// v2.4.0: 月次サイクル境界（shift 適用済み）を返す。
/// フロントエンド側でラベル文字列を組み立てる際の真実の源泉。
#[tauri::command]
pub async fn get_monthly_period_bounds(
    year: i32,
    month: u32,
    state: tauri::State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let (month_start_day, _, _, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;
    let (start, end) = monthly_bounds_with_shift_for(
        db.pool(),
        user_id,
        year,
        month,
        month_start_day,
        month_shift,
    )
    .await?;
    Ok(serde_json::json!({
        "start": start.format("%Y-%m-%d").to_string(),
        "end": end.format("%Y-%m-%d").to_string(),
    }))
}

#[tauri::command]
pub async fn update_user_period_settings(
    month_period_start_day: i64,
    year_period_start_month: i64,
    year_period_start_day: i64,
    month_period_holiday_shift: i64,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let user_id = get_session_user_id(&state)?;
    let month_day = validation::validate_period_start_day(month_period_start_day)?;
    let year_month = validation::validate_period_start_month(year_period_start_month)?;
    let year_day = validation::validate_period_start_day(year_period_start_day)?;
    let month_shift =
        validation::validate_month_period_holiday_shift(month_period_holiday_shift)?;

    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    sqlx::query(sql_queries::USER_UPDATE_PERIOD_SETTINGS)
        .bind(month_day as i64)
        .bind(year_month as i64)
        .bind(year_day as i64)
        .bind(month_shift as i64)
        .bind(user_id)
        .execute(db.pool())
        .await
        .map_err(|e| format!("Failed to update period settings: {}", e))?;
    Ok(())
}

#[cfg(test)]
#[path = "unit_tests/period.rs"]
mod tests;
