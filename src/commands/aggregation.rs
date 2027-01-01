use super::period::{fetch_period_settings, monthly_bounds_with_shift_for};
use crate::AppState;
use crate::services;
use crate::consts::{LANG_DEFAULT};
use super::{get_session_user_id, get_user_database};

// Helper function to parse group_by string
fn parse_group_by(group_by: &str) -> Result<services::aggregation::GroupBy, String> {
    match group_by {
        "category1" => Ok(services::aggregation::GroupBy::Category1),
        "category2" => Ok(services::aggregation::GroupBy::Category2),
        "category3" => Ok(services::aggregation::GroupBy::Category3),
        "account" => Ok(services::aggregation::GroupBy::Account),
        "shop" => Ok(services::aggregation::GroupBy::Shop),
        "product" => Ok(services::aggregation::GroupBy::Product),
        "date" => Ok(services::aggregation::GroupBy::Date),
        _ => Err(format!("Invalid group_by value: {}", group_by)),
    }
}

#[tauri::command]
pub async fn get_monthly_aggregation(
    year: i32,
    month: u32,
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    let (month_start_day, _, _, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;

    let (start, end) =
        monthly_bounds_with_shift_for(db.pool(), user_id, year, month, month_start_day, month_shift)
            .await?;

    services::aggregation::execute_period_aggregation(
        db.pool(),
        user_id,
        start,
        end,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub async fn get_daily_aggregation(
    date: String, // Format: "YYYY-MM-DD"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse date string
    let date = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid date format: {}", e))?;

    services::aggregation::execute_daily_aggregation(
        db.pool(),
        user_id,
        date,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub async fn get_period_aggregation(
    start_date: String, // Format: "YYYY-MM-DD"
    end_date: String, // Format: "YYYY-MM-DD"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse dates
    let start = chrono::NaiveDate::parse_from_str(&start_date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid start date format: {}", e))?;
    let end = chrono::NaiveDate::parse_from_str(&end_date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid end date format: {}", e))?;

    services::aggregation::execute_period_aggregation(
        db.pool(),
        user_id,
        start,
        end,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub async fn get_weekly_aggregation(
    year: i32,
    week: u32,
    week_start: String, // "sunday" or "monday"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse week_start
    let week_start_enum = match week_start.as_str() {
        "sunday" => services::aggregation::WeekStart::Sunday,
        "monday" => services::aggregation::WeekStart::Monday,
        _ => return Err(format!("Invalid week_start value: {}", week_start)),
    };

    services::aggregation::execute_weekly_aggregation(
        db.pool(),
        user_id,
        year,
        week,
        week_start_enum,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub async fn get_weekly_aggregation_by_date(
    reference_date: String, // Format: "YYYY-MM-DD"
    week_start: String, // "sunday" or "monday"
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    // Parse reference date
    let date = chrono::NaiveDate::parse_from_str(&reference_date, "%Y-%m-%d")
        .map_err(|e| format!("Invalid date format: {}", e))?;

    // Parse week_start
    let week_start_enum = match week_start.as_str() {
        "sunday" => services::aggregation::WeekStart::Sunday,
        "monday" => services::aggregation::WeekStart::Monday,
        _ => return Err(format!("Invalid week_start value: {}", week_start)),
    };

    services::aggregation::execute_weekly_aggregation_by_date(
        db.pool(),
        user_id,
        date,
        week_start_enum,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub async fn get_yearly_aggregation(
    year: i32,
    group_by: String,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    let group_by_enum = parse_group_by(&group_by)?;

    let (_, year_start_month, year_start_day, _) =
        fetch_period_settings(db.pool(), user_id).await?;

    services::aggregation::execute_yearly_aggregation(
        db.pool(),
        user_id,
        year,
        year_start_month,
        year_start_day,
        group_by_enum,
        &lang,
        include_scheduled.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub async fn get_monthly_aggregation_by_category(
    year: i32,
    month: u32,
    group_by: String,
    category1_code: String,
    category2_code: Option<String>,
    category3_code: Option<String>,
    include_scheduled: Option<bool>,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::aggregation::AggregationResult>, String> {
    let user_id = get_session_user_id(&state)?;
    let user_database = get_user_database(&state).await?;
    let db = &user_database;
    let settings = state.settings.lock().await;
    let lang = settings.get_string("language")
        .unwrap_or_else(|_| LANG_DEFAULT.to_string());

    // Parse group_by string to GroupBy enum
    let group_by_enum = match group_by.as_str() {
        "category1" => services::aggregation::GroupBy::Category1,
        "category2" => services::aggregation::GroupBy::Category2,
        "category3" => services::aggregation::GroupBy::Category3,
        "account" => services::aggregation::GroupBy::Account,
        "shop" => services::aggregation::GroupBy::Shop,
        "product" => services::aggregation::GroupBy::Product,
        "date" => services::aggregation::GroupBy::Date,
        _ => return Err(format!("Invalid group_by value: {}", group_by)),
    };

    // Build category filter based on provided codes
    let category_filter = match (category2_code, category3_code) {
        (Some(category2), Some(category3)) => {
            services::aggregation::CategoryFilter::Category3(category1_code, category2, category3)
        }
        (Some(category2), None) => {
            services::aggregation::CategoryFilter::Category2(category1_code, category2)
        }
        (None, _) => {
            services::aggregation::CategoryFilter::Category1(category1_code)
        }
    };

    let (month_start_day, _, _, month_shift) =
        fetch_period_settings(db.pool(), user_id).await?;

    let (start, end) =
        monthly_bounds_with_shift_for(db.pool(), user_id, year, month, month_start_day, month_shift)
            .await?;

    let mut request = services::aggregation::period_aggregation(user_id, start, end, group_by_enum)
        .map_err(|e| e.to_string())?;
    request.filter.category = Some(category_filter);
    request.filter.include_scheduled = include_scheduled.unwrap_or(false);

    services::aggregation::execute_aggregation(db.pool(), &request, &lang).await
}
