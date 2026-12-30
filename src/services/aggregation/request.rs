use super::*;

impl std::error::Error for AggregationError {}



/// Validate year value
pub(super) fn validate_year(year: i32) -> Result<(), AggregationError> {
    if year < MIN_YEAR || year > MAX_YEAR {
        return Err(AggregationError::InvalidYear(year));
    }
    Ok(())
}

/// Validate start day (1-31)
pub(super) fn validate_start_day(day: u32) -> Result<(), AggregationError> {
    if !(1..=31).contains(&day) {
        return Err(AggregationError::InvalidStartDay(day));
    }
    Ok(())
}

/// Validate start month (1-12)
pub(super) fn validate_start_month(month: u32) -> Result<(), AggregationError> {
    if !(1..=12).contains(&month) {
        return Err(AggregationError::InvalidStartMonth(month));
    }
    Ok(())
}

/// Validate month value
pub(super) fn validate_month(month: u32) -> Result<(), AggregationError> {
    if month < 1 || month > 12 {
        return Err(AggregationError::InvalidMonth(month));
    }
    Ok(())
}

/// Monthly aggregation request builder
///
/// Creates an aggregation request for a specific month with:
/// - Date validation (year/month validity, not future)
/// - Default sort by amount descending
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
///
/// # Example
/// ```ignore
/// use chrono::NaiveDate;
/// let request = monthly_aggregation(1, 2025, 11, GroupBy::Category1)?;
/// let sql = build_query(&request, "ja");
/// ```
pub fn monthly_aggregation(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    validate_year(year)?;
    validate_month(month)?;
    validate_start_day(start_day)?;

    let (start_date, end_date) =
        monthly_period_bounds(year, month, start_day).ok_or(AggregationError::InvalidYear(year))?;

    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Daily aggregation request builder
///
/// Creates an aggregation request for a specific day.
///
/// # Arguments
/// * `user_id` - User ID
/// * `date` - Target date
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
pub fn daily_aggregation(
    user_id: i64,
    date: NaiveDate,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    // Create filter for exact date
    let filter = AggregationFilter::new(DateFilter::Exact(date));
    
    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);
    
    Ok(request)
}

/// Period aggregation request builder
///
/// Creates an aggregation request for a custom date range.
/// Most flexible aggregation option - user specifies exact start and end dates.
///
/// # Arguments
/// * `user_id` - User ID
/// * `start_date` - Period start date (inclusive)
/// * `end_date` - Period end date (inclusive)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
///
/// # Example
/// ```ignore
/// use chrono::NaiveDate;
/// // Get aggregation for Oct 1 - Nov 20, 2025
/// let start = NaiveDate::from_ymd_opt(2025, 10, 1).unwrap();
/// let end = NaiveDate::from_ymd_opt(2025, 11, 20).unwrap();
/// let request = period_aggregation(1, start, end, GroupBy::Category1)?;
/// ```
pub fn period_aggregation(
    user_id: i64,
    start_date: NaiveDate,
    end_date: NaiveDate,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    // Validate date range
    if start_date > end_date {
        return Err(AggregationError::InvalidDateRange { 
            start: start_date, 
            end: end_date 
        });
    }

    // Create filter with date range
    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Weekly aggregation request builder
///
/// Creates an aggregation request for a specific week.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year
/// * `week` - Week number (1-53)
/// * `week_start` - Week start day (Sunday or Monday)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
pub fn weekly_aggregation(
    user_id: i64,
    year: i32,
    week: u32,
    week_start: WeekStart,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    validate_year(year)?;
    
    if week < 1 || week > 53 {
        return Err(AggregationError::InvalidMonth(week)); // Reuse error type
    }
    
    // Calculate week range
    let (start_date, end_date) = calculate_week_range(year, week, week_start)?;
    
    // Create filter for week range
    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Calculate the start and end date for a given week.
///
/// Week numbers follow ISO 8601, like the frontend's `getWeekNumber`
/// (aggregation-common.js): week 1 is the Monday-start week containing
/// January 4th, so it may begin in the previous December, and a year has 52
/// or 53 weeks. With `WeekStart::Sunday` the same-numbered week starts one
/// day earlier (the Sunday before the ISO Monday). The old computation
/// started week 1 at the first Monday / Sunday on or after January 1st,
/// which left the first days of the year in no week at all and disagreed
/// with the frontend's numbering (latent-audit L11). A week number the year
/// does not have (e.g. 53 in a 52-week year) is rejected.
pub(super) fn calculate_week_range(
    year: i32,
    week: u32,
    week_start: WeekStart,
) -> Result<(NaiveDate, NaiveDate), AggregationError> {
    let iso_monday = NaiveDate::from_isoywd_opt(year, week, chrono::Weekday::Mon)
        .ok_or(AggregationError::InvalidMonth(week))?; // Reuse error type, as the 1..=53 check does

    let start_date = match week_start {
        WeekStart::Monday => iso_monday,
        WeekStart::Sunday => iso_monday
            .pred_opt()
            .ok_or(AggregationError::InvalidYear(year))?,
    };
    let end_date = start_date
        .checked_add_days(chrono::Days::new(6))
        .ok_or(AggregationError::InvalidYear(year))?;

    Ok((start_date, end_date))
}

/// Weekly aggregation by reference date
///
/// Creates an aggregation request for the week containing the reference date.
/// This is more user-friendly than week numbers.
///
/// # Arguments
/// * `user_id` - User ID
/// * `reference_date` - Any date within the target week
/// * `week_start` - Week start day (Sunday or Monday)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
///
/// # Example
/// ```ignore
/// use chrono::NaiveDate;
/// // Get aggregation for the week containing 2025-11-20, starting on Monday
/// let date = NaiveDate::from_ymd_opt(2025, 11, 20).unwrap();
/// let request = weekly_aggregation_by_date(1, date, WeekStart::Monday, GroupBy::Category1)?;
/// // This will aggregate Mon 2025-11-18 ~ Sun 2025-11-24
/// ```
pub fn weekly_aggregation_by_date(
    user_id: i64,
    reference_date: NaiveDate,
    week_start: WeekStart,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    use chrono::Weekday;
    
    // Calculate the start of the week containing reference_date
    let target_weekday = match week_start {
        WeekStart::Sunday => Weekday::Sun,
        WeekStart::Monday => Weekday::Mon,
    };
    
    let current_weekday = reference_date.weekday();
    let days_from_start = (7 + current_weekday.num_days_from_monday() as i32
        - target_weekday.num_days_from_monday() as i32) % 7;
    
    // checked_* (not `-` / `+`, which panic past chrono's date range): a
    // direct invoke can send a signed year such as "+262142-12-31"
    // (scan2-A5), as calculate_week_range already guards.
    let invalid_year = || AggregationError::InvalidYear(reference_date.year());
    let start_date = reference_date
        .checked_sub_days(chrono::Days::new(days_from_start as u64))
        .ok_or_else(invalid_year)?;
    let end_date = start_date
        .checked_add_days(chrono::Days::new(6))
        .ok_or_else(invalid_year)?;
    
    // Create filter for week range
    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));
    
    // Create request with default sort (amount descending)
    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);
    
    Ok(request)
}

/// Yearly aggregation request builder
///
/// Creates an aggregation request for a specific year.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year
/// * `year_start` - Year start month (January or April)
/// * `group_by` - Aggregation axis
///
/// # Returns
/// * `Ok(AggregationRequest)` - Valid request
/// * `Err(AggregationError)` - Validation error
pub fn yearly_aggregation(
    user_id: i64,
    year: i32,
    start_month: u32,
    start_day: u32,
    group_by: GroupBy,
) -> Result<AggregationRequest, AggregationError> {
    validate_year(year)?;
    validate_start_month(start_month)?;
    validate_start_day(start_day)?;

    let (start_date, end_date) = yearly_period_bounds(year, start_month, start_day)
        .ok_or(AggregationError::InvalidYear(year))?;

    let filter = AggregationFilter::new(DateFilter::Between(start_date, end_date));

    let request = AggregationRequest::new(user_id, filter, group_by)
        .with_sort(OrderField::Amount, SortOrder::Desc);

    Ok(request)
}

/// Monthly aggregation with category filter
///
/// Creates an aggregation request for a specific month filtered by category.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `category_filter` - Category filter
#[allow(dead_code)]
pub fn monthly_aggregation_by_category(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    category_filter: CategoryFilter,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.filter.category = Some(category_filter);
    Ok(request)
}

/// Monthly aggregation with amount filter
///
/// Creates an aggregation request for a specific month filtered by amount range.
/// Useful for finding high-expense items or small purchases.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `amount_filter` - Amount filter
#[allow(dead_code)]
pub fn monthly_aggregation_by_amount(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    amount_filter: AmountFilter,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.filter.amount = Some(amount_filter);
    Ok(request)
}

/// Monthly aggregation with custom sort
///
/// Creates an aggregation request for a specific month with custom sort order.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `order_by` - Sort field
/// * `sort_order` - Sort direction
#[allow(dead_code)]
pub fn monthly_aggregation_sorted(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    order_by: OrderField,
    sort_order: SortOrder,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.order_by = order_by;
    request.sort_order = sort_order;
    Ok(request)
}

/// Monthly aggregation with all options
///
/// Creates a fully customized aggregation request for a specific month.
///
/// # Arguments
/// * `user_id` - User ID
/// * `year` - Target year (1900-2100)
/// * `month` - Target month (1-12)
/// * `group_by` - Aggregation axis
/// * `category_filter` - Optional category filter
/// * `amount_filter` - Optional amount filter
/// * `shop_id` - Optional shop ID filter
/// * `order_by` - Sort field
/// * `sort_order` - Sort direction
/// * `limit` - Optional result limit
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub fn monthly_aggregation_full(
    user_id: i64,
    year: i32,
    month: u32,
    start_day: u32,
    group_by: GroupBy,
    category_filter: Option<CategoryFilter>,
    amount_filter: Option<AmountFilter>,
    shop_id: Option<i64>,
    order_by: OrderField,
    sort_order: SortOrder,
    limit: Option<usize>,
) -> Result<AggregationRequest, AggregationError> {
    let mut request = monthly_aggregation(user_id, year, month, start_day, group_by)?;
    request.filter.category = category_filter;
    request.filter.amount = amount_filter;
    request.filter.shop_id = shop_id;
    request.order_by = order_by;
    request.sort_order = sort_order;
    request.limit = limit;
    Ok(request)
}
