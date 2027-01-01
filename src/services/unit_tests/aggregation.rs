use super::*;
use super::request::{validate_month, validate_year};
use super::sql::build_join_clauses;

// Small helper: extract the string-form of the first bind, since
// most filter tests only need to confirm what got bound.
fn first_str_bind(binds: &[BindValue]) -> &str {
    match binds.first() {
        Some(BindValue::Str(s)) => s.as_str(),
        other => panic!("expected first bind to be Str, got {:?}", other),
    }
}

fn first_i64_bind(binds: &[BindValue]) -> i64 {
    match binds.first() {
        Some(BindValue::I64(v)) => *v,
        other => panic!("expected first bind to be I64, got {:?}", other),
    }
}

#[test]
fn test_date_filter_from() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = DateFilter::From(date);
    let (sql, binds) = filter.to_sql_parts();
    assert!(sql.contains(">= ?"));
    assert!(!sql.contains("2025-01-01"), "date must not appear inline: {}", sql);
    assert_eq!(first_str_bind(&binds), "2025-01-01");
}

#[test]
fn test_date_filter_between() {
    let from = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let to = NaiveDate::from_ymd_opt(2025, 12, 31).unwrap();
    let filter = DateFilter::Between(from, to);
    let (sql, binds) = filter.to_sql_parts();
    assert!(sql.contains("BETWEEN ? AND ?"));
    assert_eq!(binds.len(), 2);
    assert_eq!(first_str_bind(&binds), "2025-01-01");
    assert!(
        matches!(&binds[1], BindValue::Str(s) if s == "2025-12-31"),
        "second bind must be end date: {:?}",
        binds[1]
    );
}

#[test]
fn test_amount_filter_greater_than() {
    let filter = AmountFilter::GreaterThan(1000);
    let (sql, binds) = filter.to_sql_parts();
    assert!(sql.contains(">= ?"));
    assert!(!sql.contains("1000"), "amount must not appear inline: {}", sql);
    assert_eq!(first_i64_bind(&binds), 1000);
}

#[test]
fn test_amount_filter_none() {
    let filter = AmountFilter::None;
    let (sql, binds) = filter.to_sql_parts();
    assert!(sql.is_empty());
    assert!(binds.is_empty());
    assert!(!filter.has_condition());
}

#[test]
fn test_category_filter_category1() {
    let filter = CategoryFilter::Category1("EXPENSE".to_string());
    let (sql, binds) = filter.to_sql_parts();
    assert!(sql.contains("CATEGORY1_CODE = ?"));
    assert!(!sql.contains("EXPENSE"), "category code must not appear inline: {}", sql);
    assert_eq!(first_str_bind(&binds), "EXPENSE");
}

#[test]
fn test_category_filter_binds_value_not_inline() {
    // Regression pin for PR5 (Fable-5 #25): the previous
    // `escape_sql_literal` helper doubled single quotes inline. Now the
    // value is bound, so a canonical injection attempt round-trips as a
    // literal string in the bind vec — the SQL still contains a plain
    // `?` placeholder.
    let filter = CategoryFilter::Category1("X' OR 1=1--".to_string());
    let (sql, binds) = filter.to_sql_parts();
    assert_eq!(sql, "th.CATEGORY1_CODE = ?");
    assert_eq!(first_str_bind(&binds), "X' OR 1=1--");
}

#[test]
fn test_join_clauses_bind_lang_not_inline() {
    // Regression pin for PR5 (Fable-5 #25): `lang` is now bound rather
    // than inlined via `escape_sql_literal`. A canonical injection
    // attempt survives as the bound value; the SQL just has `?`.
    let (sql, binds) = build_join_clauses(&GroupBy::Category1, 1, "ja' OR '1'='1");
    assert!(sql.contains("c1i.LANG_CODE = ?"), "lang must be a placeholder: {}", sql);
    assert_eq!(first_str_bind(&binds), "ja' OR '1'='1");
}

#[test]
fn test_category_filter_category3() {
    let filter = CategoryFilter::Category3(
        "EXPENSE".to_string(),
        "FOOD".to_string(),
        "GROCERY".to_string(),
    );
    let (sql, binds) = filter.to_sql_parts();
    assert!(sql.contains("CATEGORY1_CODE = ?"));
    assert!(sql.contains("CATEGORY2_CODE = ?"));
    assert!(sql.contains("CATEGORY3_CODE = ?"));
    assert_eq!(binds.len(), 3);
    assert!(matches!(&binds[0], BindValue::Str(s) if s == "EXPENSE"));
    assert!(matches!(&binds[1], BindValue::Str(s) if s == "FOOD"));
    assert!(matches!(&binds[2], BindValue::Str(s) if s == "GROCERY"));
}

#[test]
fn test_group_by_category1() {
    let group = GroupBy::Category1;
    let select = group.to_select_clause();
    let group_by = group.to_group_by_clause();
    assert!(select.contains("group_key"));
    assert!(select.contains("group_name"));
    assert!(group_by.contains("CATEGORY1_CODE"));
}

#[test]
fn test_aggregation_filter_builder() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date))
        .with_amount(AmountFilter::GreaterThan(1000))
        .with_category(CategoryFilter::Category1("EXPENSE".to_string()))
        .with_shop(5);

    assert!(filter.amount.is_some());
    assert!(filter.category.is_some());
    assert_eq!(filter.shop_id, Some(5));
}

#[test]
fn test_aggregation_request_builder() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Category1)
        .with_sort(OrderField::Amount, SortOrder::Desc)
        .with_limit(10);

    assert_eq!(request.user_id, 1);
    assert_eq!(request.limit, Some(10));
}

#[test]
fn test_build_where_clause() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date))
        .with_amount(AmountFilter::GreaterThan(1000));

    let (where_clause, binds) = build_where_clause(1, &filter);
    // Every value is now bound; SQL is placeholders only.
    assert!(where_clause.contains("th.USER_ID = ?"));
    assert!(where_clause.contains("DATE(th.TRANSACTION_DATE) >= ?"));
    assert!(where_clause.contains("th.TOTAL_AMOUNT >= ?"));
    assert!(!where_clause.contains("2025-01-01"), "date must not appear inline: {}", where_clause);
    assert!(!where_clause.contains("1000"), "amount must not appear inline: {}", where_clause);
    assert!(!where_clause.contains(" 1 ") && !where_clause.contains("USER_ID = 1"),
            "user_id must not appear inline: {}", where_clause);

    // Bind order: user_id → date → amount (scheduled + TRANSFER
    // exclusion are constant SQL fragments with no binds).
    assert_eq!(binds.len(), 3);
    assert!(matches!(binds[0], BindValue::I64(1)));
    assert!(matches!(&binds[1], BindValue::Str(s) if s == "2025-01-01"));
    assert!(matches!(binds[2], BindValue::I64(1000)));
}

#[test]
fn test_build_query() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Category1)
        .with_limit(10);

    let (sql, binds) = build_query(&request, "ja");
    assert!(sql.contains("SELECT"));
    assert!(sql.contains("FROM TRANSACTIONS_HEADER"));
    assert!(sql.contains("GROUP BY"));
    assert!(sql.contains("ORDER BY"));
    assert!(sql.contains("LIMIT ?"), "LIMIT must now be a placeholder: {}", sql);
    assert!(!sql.contains("LIMIT 10"), "limit must not appear inline: {}", sql);
    // Category1 join emits one lang bind, then user_id + date, then limit.
    assert!(binds.len() >= 4, "expected at least 4 binds, got {:?}", binds);
    assert!(matches!(binds.last(), Some(BindValue::I64(10))));
}

// =========================================================================
// SQL shape tests for build_query dispatcher (per GroupBy)
//
// These tests guard the structural pieces of the generated SQL that
// matter for correctness. They are *not* exhaustive — full behaviour is
// covered by the integration tests in Step 5 — but they fail fast when a
// refactor accidentally drops the subquery wrapping, the per-tax-rate
// GROUP BY, or the rounding switch.
// =========================================================================

#[test]
fn test_build_query_category1_uses_header_shape() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Category1);

    let (sql, _binds) = build_query(&request, "ja");

    // Header-level: no subquery wrapping, no rounding switch, no detail join.
    assert!(
        !sql.contains("CASE agg.rounding_type"),
        "Category1 must not use the detail rounding switch: {}",
        sql
    );
    assert!(
        !sql.contains("JOIN TRANSACTIONS_DETAIL"),
        "Category1 must not join TRANSACTIONS_DETAIL: {}",
        sql
    );
    assert!(
        sql.contains("SUM(") && sql.contains("th.TOTAL_AMOUNT"),
        "Category1 should still aggregate th.TOTAL_AMOUNT directly: {}",
        sql
    );
    assert!(
        sql.contains("GROUP BY th.CATEGORY1_CODE"),
        "Category1 must group on th.CATEGORY1_CODE: {}",
        sql
    );
}

#[test]
fn test_build_query_category2_uses_subquery_shape() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Category2);

    let (sql, _binds) = build_query(&request, "ja");

    // Outer layer
    assert!(
        sql.contains("SUM(sub.signed_amount)"),
        "outer SUM must read from sub.signed_amount: {}",
        sql
    );
    assert!(
        sql.contains("COUNT(DISTINCT sub.transaction_id)"),
        "count must be COUNT(DISTINCT transaction_id), not row count: {}",
        sql
    );
    assert!(
        sql.contains("GROUP BY sub.group_key, sub.group_name"),
        "outer GROUP BY must be (group_key, group_name): {}",
        sql
    );

    // Middle layer (rounding switch on transaction's TAX_ROUNDING_TYPE)
    assert!(
        sql.contains("CASE agg.rounding_type"),
        "middle layer must switch on rounding_type: {}",
        sql
    );

    // Inner layer
    assert!(
        sql.contains("td.CATEGORY1_CODE || '/' || COALESCE(td.CATEGORY2_CODE, '')"),
        "Category2 group key expression missing: {}",
        sql
    );
    assert!(
        sql.contains("LEFT JOIN TRANSACTIONS_DETAIL td"),
        "inner FROM must LEFT JOIN TRANSACTIONS_DETAIL (detail-less headers count, latent-audit M10): {}",
        sql
    );
    assert!(
        sql.contains("AMOUNT_INCLUDING_TAX"),
        "inner classification must inspect AMOUNT_INCLUDING_TAX: {}",
        sql
    );
    assert!(
        sql.contains("td.TAX_RATE")
            && sql.contains("th.TAX_ROUNDING_TYPE")
            && sql.contains("th.TRANSACTION_ID"),
        "inner GROUP BY must include transaction / tax_rate / rounding_type: {}",
        sql
    );
}

#[test]
fn test_build_query_category3_extends_group_key() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Category3);

    let (sql, _binds) = build_query(&request, "ja");

    assert!(
        sql.contains(
            "td.CATEGORY1_CODE || '/' || COALESCE(td.CATEGORY2_CODE, '') \
             || '/' || COALESCE(td.CATEGORY3_CODE, '')"
        ),
        "Category3 group key must walk down to CATEGORY3_CODE: {}",
        sql
    );
    assert!(
        sql.contains("LEFT JOIN CATEGORY3 c3"),
        "Category3 must join CATEGORY3: {}",
        sql
    );
    // Same subquery contract as Category2.
    assert!(sql.contains("SUM(sub.signed_amount)"));
    assert!(sql.contains("COUNT(DISTINCT sub.transaction_id)"));
}

#[test]
fn test_build_query_product_uses_product_id_grouping() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Product);

    let (sql, _binds) = build_query(&request, "ja");

    assert!(
        sql.contains("CAST(COALESCE(td.PRODUCT_ID, 0) AS TEXT)"),
        "Product group key must be derived from td.PRODUCT_ID: {}",
        sql
    );
    assert!(
        sql.contains("LEFT JOIN PRODUCTS p"),
        "Product must join PRODUCTS: {}",
        sql
    );
    // Same subquery contract.
    assert!(sql.contains("SUM(sub.signed_amount)"));
    assert!(sql.contains("COUNT(DISTINCT sub.transaction_id)"));
}

// Fable-5 review #22 — pins the "no hardcoded 指定なし in the
// group_name fallback" contract across Shop / Product / Account
// aggregation. Each groupings previously inlined `'指定なし'` as
// the COALESCE fallback, which surfaced Japanese on English UIs;
// the fix returns an empty string sentinel and the frontend
// (`aggregation-common.js::renderResults`) swaps that for
// `i18n.t('common.unspecified')`. If any of these tests fail,
// a regression has re-introduced the hardcoded Japanese literal
// and the aggregation banner will leak locale again.

#[test]
fn test_build_query_shop_uses_empty_string_fallback_no_hardcoded_ja() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Shop);

    let (sql, _binds) = build_query(&request, "ja");

    assert!(
        !sql.contains("'指定なし'"),
        "Shop grouping must not hardcode Japanese '指定なし' — swap is now a frontend concern: {}",
        sql
    );
    assert!(
        sql.contains("COALESCE(s.SHOP_NAME, '')"),
        "Shop grouping must return the empty-string sentinel for the NULL-shop case: {}",
        sql
    );
}

#[test]
fn test_build_query_product_uses_empty_string_fallback_no_hardcoded_ja() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Product);

    let (sql, _binds) = build_query(&request, "ja");

    assert!(
        !sql.contains("'指定なし'"),
        "Product grouping must not hardcode Japanese '指定なし': {}",
        sql
    );
    assert!(
        sql.contains("COALESCE(p.PRODUCT_NAME, '')"),
        "Product grouping must return the empty-string sentinel for the NULL-product case: {}",
        sql
    );
}

#[test]
fn test_build_query_account_uses_empty_string_for_none_no_hardcoded_ja() {
    let date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date));
    let request = AggregationRequest::new(1, filter, GroupBy::Account);

    let (sql, _binds) = build_query(&request, "ja");

    assert!(
        !sql.contains("'指定なし'"),
        "Account grouping must not hardcode Japanese '指定なし' — the NONE account's persisted \
         `template_name_ja` name is intercepted at build time: {}",
        sql
    );
    // Both branches of the CASE (NONE → '' and every-other-account →
    // COALESCE-empty) must be present.
    assert!(
        sql.contains("account_data.account_code = 'NONE' THEN ''"),
        "Account grouping must map the NONE account_code to empty string: {}",
        sql
    );
    assert!(
        sql.contains("COALESCE(a.ACCOUNT_NAME, '')"),
        "Account grouping must return the empty-string sentinel for a missing account row: {}",
        sql
    );
}

// =========================================================================
// Wrapper Function Tests
// =========================================================================

#[test]
fn test_validate_year_valid() {
    assert!(validate_year(2025).is_ok());
    assert!(validate_year(1900).is_ok());
    assert!(validate_year(2100).is_ok());
}

#[test]
fn test_validate_year_invalid() {
    assert_eq!(validate_year(1899), Err(AggregationError::InvalidYear(1899)));
    assert_eq!(validate_year(2101), Err(AggregationError::InvalidYear(2101)));
}

#[test]
fn test_validate_month_valid() {
    assert!(validate_month(1).is_ok());
    assert!(validate_month(6).is_ok());
    assert!(validate_month(12).is_ok());
}

#[test]
fn test_validate_month_invalid() {
    assert_eq!(validate_month(0), Err(AggregationError::InvalidMonth(0)));
    assert_eq!(validate_month(13), Err(AggregationError::InvalidMonth(13)));
}

#[test]
fn test_monthly_aggregation_success() {
    let result = monthly_aggregation(1, 2024, 6, 1, GroupBy::Category1);
    assert!(result.is_ok());

    let request = result.unwrap();
    assert_eq!(request.user_id, 1);

    if let DateFilter::Between(start, end) = &request.filter.date {
        assert_eq!(start.year(), 2024);
        assert_eq!(start.month(), 6);
        assert_eq!(start.day(), 1);
        assert_eq!(end.year(), 2024);
        assert_eq!(end.month(), 6);
        assert_eq!(end.day(), 30);
    } else {
        panic!("Expected DateFilter::Between");
    }
}

#[test]
fn test_monthly_aggregation_custom_start_day() {
    let result = monthly_aggregation(1, 2026, 5, 13, GroupBy::Category1);
    assert!(result.is_ok());

    if let DateFilter::Between(start, end) = &result.unwrap().filter.date {
        assert_eq!(*start, NaiveDate::from_ymd_opt(2026, 5, 13).unwrap());
        assert_eq!(*end, NaiveDate::from_ymd_opt(2026, 6, 12).unwrap());
    } else {
        panic!("Expected DateFilter::Between");
    }
}

#[test]
fn test_monthly_aggregation_invalid_year() {
    let result = monthly_aggregation(1, 1800, 6, 1, GroupBy::Category1);
    assert!(matches!(result, Err(AggregationError::InvalidYear(1800))));
}

#[test]
fn test_monthly_aggregation_invalid_month() {
    let result = monthly_aggregation(1, 2024, 13, 1, GroupBy::Category1);
    assert!(matches!(result, Err(AggregationError::InvalidMonth(13))));
}

#[test]
fn test_monthly_aggregation_invalid_start_day() {
    let result = monthly_aggregation(1, 2024, 6, 32, GroupBy::Category1);
    assert!(matches!(result, Err(AggregationError::InvalidStartDay(32))));
    let result_zero = monthly_aggregation(1, 2024, 6, 0, GroupBy::Category1);
    assert!(matches!(result_zero, Err(AggregationError::InvalidStartDay(0))));
}

#[test]
fn test_monthly_aggregation_future_date_allowed() {
    let result = monthly_aggregation(1, 2099, 1, 1, GroupBy::Category1);
    assert!(result.is_ok());
}

#[test]
fn test_monthly_aggregation_by_category() {
    let result = monthly_aggregation_by_category(
        1,
        2024,
        6,
        1,
        GroupBy::Category2,
        CategoryFilter::Category1("EXPENSE".to_string()),
    );
    assert!(result.is_ok());

    let request = result.unwrap();
    assert!(request.filter.category.is_some());
}

#[test]
fn test_monthly_aggregation_by_amount() {
    let result = monthly_aggregation_by_amount(
        1,
        2024,
        6,
        1,
        GroupBy::Category1,
        AmountFilter::GreaterThan(10000),
    );
    assert!(result.is_ok());

    let request = result.unwrap();
    assert!(request.filter.amount.is_some());
}

#[test]
fn test_monthly_aggregation_sorted() {
    let result = monthly_aggregation_sorted(
        1,
        2024,
        6,
        1,
        GroupBy::Date,
        OrderField::TransactionDate,
        SortOrder::Asc,
    );
    assert!(result.is_ok());

    let request = result.unwrap();
    assert!(matches!(request.order_by, OrderField::TransactionDate));
    assert!(matches!(request.sort_order, SortOrder::Asc));
}

#[test]
fn test_monthly_aggregation_full() {
    let result = monthly_aggregation_full(
        1,
        2024,
        6,
        1,
        GroupBy::Category1,
        Some(CategoryFilter::Category1("EXPENSE".to_string())),
        Some(AmountFilter::GreaterThan(1000)),
        Some(5),
        OrderField::Count,
        SortOrder::Desc,
        Some(20),
    );
    assert!(result.is_ok());

    let request = result.unwrap();
    assert!(request.filter.category.is_some());
    assert!(request.filter.amount.is_some());
    assert_eq!(request.filter.shop_id, Some(5));
    assert_eq!(request.limit, Some(20));
}

#[test]
fn test_monthly_aggregation_generates_correct_sql() {
    let request = monthly_aggregation(1, 2024, 11, 1, GroupBy::Category1).unwrap();
    let (sql, binds) = build_query(&request, "ja");

    // Post-PR5 (Fable-5 #25) the date bounds are bound, not inlined —
    // assert the SQL uses `BETWEEN ? AND ?` and the two boundary
    // values reach the bind vec.
    assert!(sql.contains("BETWEEN ? AND ?"), "expected parameterized BETWEEN: {}", sql);
    assert!(binds.iter().any(|b| matches!(b, BindValue::Str(s) if s == "2024-11-01")),
            "start-of-month must appear as a bind: {:?}", binds);
    assert!(binds.iter().any(|b| matches!(b, BindValue::Str(s) if s == "2024-11-30")),
            "end-of-month must appear as a bind: {:?}", binds);
}

#[test]
fn test_yearly_aggregation_calendar_year() {
    let result = yearly_aggregation(1, 2026, 1, 1, GroupBy::Category1);
    assert!(result.is_ok());

    if let DateFilter::Between(start, end) = &result.unwrap().filter.date {
        assert_eq!(*start, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
        assert_eq!(*end, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
    } else {
        panic!("Expected DateFilter::Between");
    }
}

#[test]
fn test_yearly_aggregation_fiscal_year() {
    let result = yearly_aggregation(1, 2026, 4, 1, GroupBy::Category1);
    assert!(result.is_ok());

    if let DateFilter::Between(start, end) = &result.unwrap().filter.date {
        assert_eq!(*start, NaiveDate::from_ymd_opt(2026, 4, 1).unwrap());
        assert_eq!(*end, NaiveDate::from_ymd_opt(2027, 3, 31).unwrap());
    } else {
        panic!("Expected DateFilter::Between");
    }
}

#[test]
fn test_yearly_aggregation_invalid_start_month() {
    let result = yearly_aggregation(1, 2026, 13, 1, GroupBy::Category1);
    assert!(matches!(result, Err(AggregationError::InvalidStartMonth(13))));
}

#[test]
fn test_weekly_by_date_monday_start_range() {
    // Post-PR5 (Fable-5 #25): the date boundaries land in the bind
    // vec, not inline; SQL only has `BETWEEN ? AND ?`. Check both.
    let has_str_bind = |binds: &[BindValue], s: &str| {
        binds.iter().any(|b| matches!(b, BindValue::Str(v) if v == s))
    };

    // 2026-04-19 is Sunday, Monday-start week = 2026-04-13(Mon) ~ 2026-04-19(Sun)
    let date = NaiveDate::from_ymd_opt(2026, 4, 19).unwrap();
    let request = weekly_aggregation_by_date(1, date, WeekStart::Monday, GroupBy::Category1).unwrap();
    let (sql, binds) = build_query(&request, "ja");

    assert!(sql.contains("BETWEEN ? AND ?"), "expected parameterized BETWEEN: {}", sql);
    assert!(has_str_bind(&binds, "2026-04-13"), "start bind missing: {:?}", binds);
    assert!(has_str_bind(&binds, "2026-04-19"), "end bind missing: {:?}", binds);

    // 2026-04-20 is Monday, so it starts a new week: 2026-04-20(Mon) ~ 2026-04-26(Sun)
    let date2 = NaiveDate::from_ymd_opt(2026, 4, 20).unwrap();
    let request2 = weekly_aggregation_by_date(1, date2, WeekStart::Monday, GroupBy::Category1).unwrap();
    let (sql2, binds2) = build_query(&request2, "ja");

    assert!(sql2.contains("BETWEEN ? AND ?"), "expected parameterized BETWEEN: {}", sql2);
    assert!(has_str_bind(&binds2, "2026-04-20"), "start bind missing: {:?}", binds2);
    assert!(has_str_bind(&binds2, "2026-04-26"), "end bind missing: {:?}", binds2);
}

#[test]
fn test_weekly_by_date_include_scheduled_sql() {
    let date = NaiveDate::from_ymd_opt(2026, 4, 19).unwrap();
    let mut request = weekly_aggregation_by_date(1, date, WeekStart::Monday, GroupBy::Category1).unwrap();

    // Default: exclude scheduled
    let (sql_default, _) = build_query(&request, "ja");
    assert!(sql_default.contains("IS_SCHEDULED = 0"), "Default should exclude scheduled: {}", sql_default);

    // Include scheduled
    request.filter.include_scheduled = true;
    let (sql_include, _) = build_query(&request, "ja");
    assert!(!sql_include.contains("IS_SCHEDULED"), "Include scheduled should not filter: {}", sql_include);
}

#[test]
fn test_weekly_by_date_account_include_scheduled_sql() {
    let date = NaiveDate::from_ymd_opt(2026, 4, 19).unwrap();
    let mut request = weekly_aggregation_by_date(1, date, WeekStart::Monday, GroupBy::Account).unwrap();

    // Default: exclude scheduled
    let (sql_default, _) = build_query(&request, "ja");
    assert!(sql_default.contains("IS_SCHEDULED = 0"), "Account default should exclude scheduled: {}", sql_default);

    // Include scheduled
    request.filter.include_scheduled = true;
    let (sql_include, _) = build_query(&request, "ja");
    assert!(!sql_include.contains("IS_SCHEDULED"), "Account include scheduled should not filter: {}", sql_include);
}

// =========================================================================
// Integration tests for build_detail_query
//
// These run the SQL produced by build_query against an in-memory SQLite
// database with hand-crafted detail data, and assert that the aggregated
// amounts match what the new "sum-then-tax-then-round" rule prescribes.
// The old per-detail-rounding shape and the row-multiplication bug both
// produce different values, so each test pins down a specific failure
// mode that v1.x had.
// =========================================================================

/// Set up a minimal in-memory SQLite with just the tables the aggregation
/// query needs, plus a single user and a couple of CATEGORY2 rows. Each
/// integration test inserts the transactions and details it actually
/// cares about on top of this baseline.
async fn setup_aggregation_test_db() -> sqlx::SqlitePool {
    let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();

    let create_statements = [
        "CREATE TABLE USERS (
            USER_ID INTEGER PRIMARY KEY AUTOINCREMENT,
            NAME TEXT NOT NULL UNIQUE,
            PAW TEXT NOT NULL,
            ROLE INTEGER NOT NULL,
            ENTRY_DT TEXT NOT NULL
        )",
        "CREATE TABLE CATEGORY1 (
            USER_ID INTEGER NOT NULL,
            CATEGORY1_CODE TEXT NOT NULL,
            CATEGORY1_NAME TEXT,
            DISPLAY_ORDER INTEGER,
            PRIMARY KEY (USER_ID, CATEGORY1_CODE)
        )",
        "CREATE TABLE CATEGORY2 (
            USER_ID INTEGER NOT NULL,
            CATEGORY1_CODE TEXT NOT NULL,
            CATEGORY2_CODE TEXT NOT NULL,
            DISPLAY_ORDER INTEGER,
            CATEGORY2_NAME TEXT,
            PRIMARY KEY (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE)
        )",
        "CREATE TABLE CATEGORY2_I18N (
            USER_ID INTEGER NOT NULL,
            CATEGORY1_CODE TEXT NOT NULL,
            CATEGORY2_CODE TEXT NOT NULL,
            LANG_CODE TEXT NOT NULL,
            CATEGORY2_NAME_I18N TEXT,
            PRIMARY KEY (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, LANG_CODE)
        )",
        "CREATE TABLE I18N_RESOURCES (
            RESOURCE_ID INTEGER PRIMARY KEY,
            RESOURCE_KEY TEXT NOT NULL,
            LANG_CODE TEXT NOT NULL,
            RESOURCE_VALUE TEXT NOT NULL
        )",
        "CREATE TABLE TRANSACTIONS_HEADER (
            USER_ID INTEGER NOT NULL,
            TRANSACTION_ID INTEGER PRIMARY KEY AUTOINCREMENT,
            SHOP_ID INTEGER,
            CATEGORY1_CODE TEXT NOT NULL,
            FROM_ACCOUNT_CODE TEXT,
            TO_ACCOUNT_CODE TEXT,
            TRANSACTION_DATE TEXT NOT NULL,
            TOTAL_AMOUNT INTEGER NOT NULL,
            TAX_ROUNDING_TYPE INTEGER,
            TAX_INCLUDED_TYPE INTEGER NOT NULL DEFAULT 1,
            IS_SCHEDULED INTEGER NOT NULL DEFAULT 0
        )",
        crate::sql_queries::TEST_TRANSACTION_CREATE_CANCELLATIONS_TABLE,
        "CREATE TABLE TRANSACTIONS_DETAIL (
            USER_ID INTEGER NOT NULL,
            TRANSACTION_ID INTEGER NOT NULL,
            DETAIL_ID INTEGER NOT NULL,
            CATEGORY1_CODE TEXT NOT NULL,
            CATEGORY2_CODE TEXT,
            CATEGORY3_CODE TEXT,
            PRODUCT_ID INTEGER,
            ITEM_NAME TEXT,
            AMOUNT INTEGER NOT NULL,
            TAX_RATE INTEGER DEFAULT 8,
            TAX_AMOUNT INTEGER DEFAULT 0,
            AMOUNT_INCLUDING_TAX INTEGER,
            MEMO TEXT,
            PRIMARY KEY (USER_ID, TRANSACTION_ID, DETAIL_ID)
        )",
    ];

    for statement in create_statements {
        sqlx::query(statement).execute(&pool).await.unwrap();
    }

    sqlx::query(
        "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT) \
         VALUES (1, 'tester', 'x', 1, '2024-01-01')",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO CATEGORY1 (USER_ID, CATEGORY1_CODE, CATEGORY1_NAME, DISPLAY_ORDER) \
         VALUES (1, 'EXPENSE', '支出', 1)",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER, CATEGORY2_NAME) \
         VALUES (1, 'EXPENSE', 'FOOD', 1, '食費')",
    )
    .execute(&pool)
    .await
    .unwrap();

    pool
}

/// Insert one EXPENSE header that matches the test date range.
async fn insert_test_header(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    rounding_type: i64,
    tax_included_type: i64,
    total_amount: i64,
) -> i64 {
    let row = sqlx::query(
        "INSERT INTO TRANSACTIONS_HEADER \
         (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, \
          TOTAL_AMOUNT, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, IS_SCHEDULED) \
         VALUES (?, 'EXPENSE', 'CASH', 'BANK', '2024-06-15', ?, ?, ?, 0) \
         RETURNING TRANSACTION_ID",
    )
    .bind(user_id)
    .bind(total_amount)
    .bind(rounding_type)
    .bind(tax_included_type)
    .fetch_one(pool)
    .await
    .unwrap();
    use sqlx::Row;
    row.get::<i64, _>("TRANSACTION_ID")
}

async fn insert_detail(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    transaction_id: i64,
    detail_id: i64,
    category2: &str,
    amount: i64,
    tax_rate: i64,
    amount_including_tax: Option<i64>,
) {
    sqlx::query(
        "INSERT INTO TRANSACTIONS_DETAIL \
         (USER_ID, TRANSACTION_ID, DETAIL_ID, CATEGORY1_CODE, CATEGORY2_CODE, \
          ITEM_NAME, AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX) \
         VALUES (?, ?, ?, 'EXPENSE', ?, 'item', ?, ?, ?)",
    )
    .bind(user_id)
    .bind(transaction_id)
    .bind(detail_id)
    .bind(category2)
    .bind(amount)
    .bind(tax_rate)
    .bind(amount_including_tax)
    .execute(pool)
    .await
    .unwrap();
}

fn june_2024_request(group_by: GroupBy) -> AggregationRequest {
    let from = NaiveDate::from_ymd_opt(2024, 6, 1).unwrap();
    let to = NaiveDate::from_ymd_opt(2024, 6, 30).unwrap();
    AggregationRequest::new(1, AggregationFilter::new(DateFilter::Between(from, to)), group_by)
}

/// Pre-condition for the row-multiplication regression: a single
/// transaction with N details on the same Category2 must collapse to one
/// aggregated row whose amount is computed once. The previous shape would
/// produce `th.TOTAL_AMOUNT * N` because the INNER JOIN on
/// TRANSACTIONS_DETAIL multiplied the header rows.
#[tokio::test]
async fn test_detail_query_no_row_multiplication() {
    let pool = setup_aggregation_test_db().await;

    // One EXPENSE header (TOTAL_AMOUNT is irrelevant to the new shape but
    // we set it to a misleading value to make sure we are NOT reading it).
    let transaction = insert_test_header(&pool, 1, /*round_down*/ 0, /*tax_excluded*/ 1, 9999).await;
    // Two details on FOOD: 500 + 300 (pre-tax), 8%, tax-excluded input.
    insert_detail(&pool, 1, transaction, 1, "FOOD", 500, 8, Some(540)).await;
    insert_detail(&pool, 1, transaction, 2, "FOOD", 300, 8, Some(324)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");

    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1, "expected one FOOD row, got {:?}", results);
    let row = &results[0];
    assert_eq!(row.group_key, "EXPENSE/FOOD");
    // (500 + 300) × 1.08 = 864 → EXPENSE so signed = -864.
    assert_eq!(
        row.total_amount, -864,
        "unexpected total_amount; row-multiplication regression?"
    );
    // count is COUNT(DISTINCT transaction_id), so 1 transaction → 1.
    assert_eq!(row.count, 1, "count must be transaction count, not detail rows");
}

/// Same Category2, two details, same tax rate: `floor((999+999) × 1.08) =
/// 2157`. Per-detail rounding would give `floor(999 × 1.08) × 2 = 2156`.
/// The 1-yen difference is the accumulated rounding error that prompted
/// this whole refactor.
#[tokio::test]
async fn test_detail_query_no_per_detail_rounding_accumulation() {
    let pool = setup_aggregation_test_db().await;

    let transaction = insert_test_header(&pool, 1, 0, 1, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 999, 8, Some(1078)).await;
    insert_detail(&pool, 1, transaction, 2, "FOOD", 999, 8, Some(1078)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    // Per-detail rounding (the v1.x behaviour) would give -2156.
    // The new shape rounds once over the per-rate sum, giving -2157.
    assert_eq!(
        results[0].total_amount, -2157,
        "rounding must happen on the per-(transaction,group,rate) sum, not per detail"
    );
}

/// Regression test for the ceil rounding bug: a 16,654-yen pre-tax row
/// at 10% with TAX_ROUND_UP must round up to 18,320, not 18,319.
///
/// The original `-CAST(-n / 100 AS INTEGER)` SQL idiom looked like ceil
/// but actually equalled floor on positive integers, because SQLite's
/// integer division truncates towards zero. The 1-yen difference
/// surfaced in real data when reconciling the 教養 (entertainment)
/// category total: dashboard returned 44,150 instead of the correct
/// 44,151 because exactly one of its five transactions used ceil
/// rounding and got short-changed by 1 yen.
#[tokio::test]
async fn test_detail_query_ceil_rounds_up_correctly() {
    let pool = setup_aggregation_test_db().await;

    // Single header, ceil rounding, one detail at 16,654 / 10%.
    // 16,654 × 1.10 = 18,319.4 → ceil → 18,320.
    let transaction = insert_test_header(&pool, 1, /*ceil*/ 2, /*tax_excluded*/ 1, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 16654, 10, Some(18320)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    // EXPENSE → signed = -18,320. The pre-fix shape produced -18,319.
    assert_eq!(
        results[0].total_amount, -18320,
        "ceil mode must round up; got {} (the v1.x integer-divide-then-negate idiom \
         returned 18319 here, one yen short)",
        results[0].total_amount
    );
}

/// Under a tax-included header each row contributes its stored
/// tax-included price (`AMOUNT_INCLUDING_TAX`) untouched, instead of
/// grossing up anything a second time with `× (100 + tax_rate) / 100`.
#[tokio::test]
async fn test_detail_query_passes_tax_included_input_through() {
    let pool = setup_aggregation_test_db().await;

    let transaction = insert_test_header(&pool, 1, 0, /*tax_included*/ 0, 0).await;
    // AMOUNT 200 (tax-excluded), tax-included price 216.
    insert_detail(&pool, 1, transaction, 1, "FOOD", 200, 8, Some(216)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    // Grossing up the stored price again would give -233 (= -floor(216 × 1.08)).
    assert_eq!(
        results[0].total_amount, -216,
        "tax-included input must not be grossed up a second time"
    );
}

/// Fable-5 review #3 — before the fix, an `AMOUNT_INCLUDING_TAX = NULL`
/// row at TAX_RATE > 0 satisfied neither CASE branch (both compared with
/// NULL and evaluated to NULL, i.e. not true), so its amount silently
/// dropped out of both `already_included_sum` and `pretax_sum`. Detail
/// aggregations returned 0 for a category that clearly had spend, while
/// the header total (via `calculate_recommended_total`, which treats
/// `amount_including_tax = None` as pre-tax) reported the correct value —
/// so the two disagreed and the money appeared to vanish.
///
/// The corrected classifier grosses this row up exactly like the Rust
/// side does: 1000 × 1.08 = 1080, EXPENSE → signed = -1080.
#[tokio::test]
async fn test_detail_query_grosses_up_null_tax_included_row() {
    let pool = setup_aggregation_test_db().await;

    let transaction = insert_test_header(&pool, 1, /*floor*/ 0, /*tax_excluded*/ 1, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 1000, 8, /*NULL*/ None).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1, "row must not be dropped: got {:?}", results);
    assert_eq!(
        results[0].total_amount, -1080,
        "NULL AMOUNT_INCLUDING_TAX at TAX_RATE > 0 must be treated as pre-tax \
         and grossed up (matches calculate_recommended_total)"
    );
}

/// Same regression, `AMOUNT_INCLUDING_TAX = 0` variant. The frontend
/// sends 0 for empty input (transaction-detail-management.js), so this
/// happens for every detail row saved without a tax-included receipt.
/// Before the fix the row dropped out; after the fix it's grossed up.
#[tokio::test]
async fn test_detail_query_grosses_up_zero_tax_included_row() {
    let pool = setup_aggregation_test_db().await;

    let transaction = insert_test_header(&pool, 1, 0, 1, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 1000, 10, Some(0)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    // 1000 × 1.10 = 1100, EXPENSE → -1100.
    assert_eq!(
        results[0].total_amount, -1100,
        "AMOUNT_INCLUDING_TAX = 0 (frontend's empty-input sentinel) must be \
         treated as pre-tax"
    );
}

/// Tax-included header whose detail row predates `AMOUNT_INCLUDING_TAX`
/// (NULL). `AMOUNT` has always been tax-excluded (owner decision
/// 2026-09-26, superseding the Fable-5 #3 reading that such AMOUNTs were
/// tax-included), so the row's tax-included price is derived from
/// `AMOUNT` + `TAX_RATE` under the header rounding: 100 × 1.10 = 110.
/// The startup migration backfills these rows; this pins the fallback.
#[tokio::test]
async fn test_detail_query_included_header_derives_null_tax_included_row() {
    let pool = setup_aggregation_test_db().await;

    // TAX_INCLUDED_TYPE = 0 (INCLUDED) header. TOTAL_AMOUNT is 0 so the
    // detail-side computation has to stand on its own.
    let transaction = insert_test_header(&pool, 1, /*floor*/ 0, /*tax_included*/ 0, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 100, 10, /*NULL*/ None).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].total_amount, -110,
        "missing AMOUNT_INCLUDING_TAX must be derived from the tax-excluded AMOUNT"
    );
}

/// Same fallback for the `AMOUNT_INCLUDING_TAX = 0` empty-input
/// sentinel on a non-zero row under a tax-included header:
/// 100 × 1.08 = 108.
#[tokio::test]
async fn test_detail_query_included_header_derives_zero_tax_included_row() {
    let pool = setup_aggregation_test_db().await;

    let transaction = insert_test_header(&pool, 1, 0, /*tax_included*/ 0, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 100, 8, Some(0)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(
        results[0].total_amount, -108,
        "the 0 sentinel must be derived from the tax-excluded AMOUNT"
    );
}

/// Fable-5 review #4 — under a tax-included header, the header-dim
/// aggregation (`SUM(th.TOTAL_AMOUNT)`) and the detail-dim
/// aggregation (reconstruct from details) must agree on the same
/// transaction, otherwise switching the group_by axis appears to
/// change the money. The detail carries the tax-excluded AMOUNT (100)
/// and its tax-included price (110); the detail side must sum the
/// latter, matching the stored TOTAL_AMOUNT. Uses `GroupBy::Date` for the
/// header side to avoid the CATEGORY1_I18N join (this test's fixture
/// DB doesn't seed the i18n tables); Date shares `build_header_query`
/// with Category1 / Shop, so the invariant is proved for the whole
/// header code path.
#[tokio::test]
async fn test_detail_query_matches_header_query_for_included_ledger() {
    let pool = setup_aggregation_test_db().await;

    // TOTAL_AMOUNT = 110 = SUM(AMOUNT_INCLUDING_TAX) under a
    // tax-included header; AMOUNT is the tax-excluded 100.
    let transaction = insert_test_header(&pool, 1, 0, /*tax_included*/ 0, 110).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 100, 10, Some(110)).await;

    let header_request = june_2024_request(GroupBy::Date);
    let (header_sql, header_binds) = build_query(&header_request, "ja");
    let header_results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&header_sql),
        header_binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let detail_request = june_2024_request(GroupBy::Category2);
    let (detail_sql, detail_binds) = build_query(&detail_request, "ja");
    let detail_results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&detail_sql),
        detail_binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(header_results.len(), 1);
    assert_eq!(detail_results.len(), 1);
    assert_eq!(
        header_results[0].total_amount, detail_results[0].total_amount,
        "header dim and detail dim must agree on the same transaction (Fable-5 #4)"
    );
    assert_eq!(header_results[0].total_amount, -110);
}

/// Fable-5 review #4 — `avg_amount` used to come from
/// `AVG(sub.signed_amount)`, where `sub` had one row per
/// (transaction × group × tax_rate × rounding_type) slice. A transaction with
/// details at both 8 % and 10 % produced two `sub` rows but only one
/// distinct `transaction_id`, so the average was computed over 2 slices while
/// `count` remained 1 — giving `avg × count ≠ total` and roughly halving
/// the displayed average.
///
/// After the fix, `avg_amount = total_amount / transaction_count` by construction,
/// so the equality always holds.
#[tokio::test]
async fn test_detail_query_avg_matches_total_over_count_with_mixed_rates() {
    let pool = setup_aggregation_test_db().await;

    // One transaction, two details on FOOD at different tax rates.
    // Pre-fix would put them in two `sub` rows → AVG halved.
    let transaction = insert_test_header(&pool, 1, 0, 1, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 1000, 8, Some(1080)).await;
    insert_detail(&pool, 1, transaction, 2, "FOOD", 500, 10, Some(550)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    let row = &results[0];
    // 1000×1.08 + 500×1.10 = 1080 + 550 = 1630, EXPENSE → -1630.
    assert_eq!(row.total_amount, -1630);
    assert_eq!(row.count, 1, "one transaction");
    // The invariant that failed pre-fix: avg × count must equal total.
    assert_eq!(
        row.avg_amount * row.count,
        row.total_amount,
        "avg × count must equal total; got avg={}, count={}, total={}",
        row.avg_amount, row.count, row.total_amount,
    );
}

/// Two-transaction avg sanity check: total = -1080 + -550 = -1630 over
/// 2 transactions → avg = -815. Guards against the numerator/denominator
/// pair drifting apart in future refactors.
#[tokio::test]
async fn test_detail_query_avg_multi_transaction_arithmetic() {
    let pool = setup_aggregation_test_db().await;

    let reduced_rate_transaction_id = insert_test_header(&pool, 1, 0, 1, 0).await;
    insert_detail(&pool, 1, reduced_rate_transaction_id, 1, "FOOD", 1000, 8, Some(1080)).await;
    let standard_rate_transaction_id = insert_test_header(&pool, 1, 0, 1, 0).await;
    insert_detail(&pool, 1, standard_rate_transaction_id, 1, "FOOD", 500, 10, Some(550)).await;

    let request = june_2024_request(GroupBy::Category2);
    let (sql, binds) = build_query(&request, "ja");
    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(results.len(), 1);
    let row = &results[0];
    assert_eq!(row.total_amount, -1630);
    assert_eq!(row.count, 2);
    // -1630 / 2 = -815 (integer division truncates towards zero).
    assert_eq!(row.avg_amount, -815);
}

/// End-to-end injection-safety pin for PR5 (Fable-5 #25). A category
/// filter whose value is a canonical SQLite injection payload
/// (`FOOD' OR '1'='1`) must be treated as an opaque string literal
/// after the `format!()` → `.bind()` migration — the aggregator
/// returns zero rows because no CATEGORY2_CODE actually equals that
/// literal. If the value were ever re-inlined into the SQL, the
/// `OR '1'='1` would degenerate the filter to always-true and we
/// would see the FOOD row (`total_amount == -108`) come back.
#[tokio::test]
async fn test_detail_query_binds_category_filter_no_injection() {
    let pool = setup_aggregation_test_db().await;

    let transaction = insert_test_header(&pool, 1, 0, 1, 0).await;
    insert_detail(&pool, 1, transaction, 1, "FOOD", 100, 8, Some(108)).await;

    let from = NaiveDate::from_ymd_opt(2024, 6, 1).unwrap();
    let to = NaiveDate::from_ymd_opt(2024, 6, 30).unwrap();
    // Use Category1 (a column that does live on TRANSACTIONS_HEADER)
    // so the WHERE clause hits a real column; a malicious literal
    // in Category2/3 would exercise the same bind path but would
    // require a fatter test schema for the inner subquery to
    // resolve the column reference.
    let malicious = "EXPENSE' OR '1'='1";
    let filter = AggregationFilter::new(DateFilter::Between(from, to)).with_category(
        CategoryFilter::Category1(malicious.to_string()),
    );
    let request = AggregationRequest::new(1, filter, GroupBy::Category2);

    let (sql, binds) = build_query(&request, "ja");

    // The payload must NOT appear inline in the SQL; it must be in
    // the bind vec instead.
    assert!(
        !sql.contains(malicious),
        "injection payload leaked into SQL text: {}",
        sql
    );
    assert!(
        binds.iter().any(|b| matches!(b, BindValue::Str(s) if s == malicious)),
        "injection payload must be bound as a literal: {:?}",
        binds
    );

    let results: Vec<AggregationResult> = bind_all(
        sqlx::query_as::<_, AggregationResult>(&sql),
        binds,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert!(
        results.is_empty(),
        "malicious payload must match zero rows (would have been -108 if inlined): {:?}",
        results
    );
}

// Regression pin for PR6 / Fable-5 #17. Category2 and Category3
// filters used to reference `th.CATEGORY2_CODE` / `th.CATEGORY3_CODE`
// — columns that never existed on TRANSACTIONS_HEADER. The corrected
// shape targets `td.CATEGORY2_CODE` / `td.CATEGORY3_CODE`, which
// resolve against the detail-level JOIN that build_detail_query
// already sets up.
#[test]
fn test_category_filter_category2_targets_detail_column() {
    let filter = CategoryFilter::Category2("EXPENSE".to_string(), "FOOD".to_string());
    let (sql, _binds) = filter.to_sql_parts();
    assert!(
        sql.contains("td.CATEGORY1_CODE = ?") && sql.contains("td.CATEGORY2_CODE = ?"),
        "Category2 must target detail-scope columns: {}",
        sql
    );
    assert!(
        !sql.contains("th.CATEGORY2_CODE"),
        "Category2 must not reference the non-existent th.CATEGORY2_CODE: {}",
        sql
    );
}

#[test]
fn test_category_filter_category3_targets_detail_column() {
    let filter = CategoryFilter::Category3(
        "EXPENSE".to_string(),
        "FOOD".to_string(),
        "GROCERY".to_string(),
    );
    let (sql, _binds) = filter.to_sql_parts();
    assert!(
        sql.contains("td.CATEGORY2_CODE = ?") && sql.contains("td.CATEGORY3_CODE = ?"),
        "Category3 must target detail-scope columns: {}",
        sql
    );
    assert!(
        !sql.contains("th.CATEGORY2_CODE") && !sql.contains("th.CATEGORY3_CODE"),
        "Category3 must not reference non-existent th.CATEGORY*_CODE: {}",
        sql
    );
}

// Regression pin for PR6 / Fable-5 #18. The account UNION ALL
// query used to build its WHERE clause from scratch and drop
// request.filter.category on the floor — a Category1 filter would
// silently expand into every account's total. Confirm the filter
// now reaches all four branches and that its binds show up 4x.
#[test]
fn test_account_query_applies_category_filter_to_all_union_branches() {
    let date = NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
    let filter = AggregationFilter::new(DateFilter::From(date))
        .with_category(CategoryFilter::Category1("EXPENSE".to_string()));
    let request = AggregationRequest::new(1, filter, GroupBy::Account);

    let (sql, binds) = build_query(&request, "ja");

    // Category1 predicate is present in the SQL and binds hold the
    // literal 4 times (one per UNION ALL branch).
    let occurrences = sql.matches("th.CATEGORY1_CODE = ?").count();
    assert_eq!(
        occurrences, 4,
        "expected the Category1 bind placeholder in all four branches: {}",
        sql
    );
    let expense_binds = binds
        .iter()
        .filter(|b| matches!(b, BindValue::Str(s) if s == "EXPENSE"))
        .count();
    assert_eq!(
        expense_binds, 4,
        "the category filter must be bound once per UNION branch: {:?}",
        binds
    );
}

// =============================================================================
// Cancelled pairs (an expense cancelled as a whole + its refund)
//
// Both rows of a pair are left out of every aggregation, row by row in WHERE,
// so a group's count and amounts always drop together and the average stays
// total / count. Account balances keep them (not tested here).
// =============================================================================

async fn insert_cancel_header(
    pool: &sqlx::SqlitePool,
    category1: &str,
    from: &str,
    to: &str,
    date: &str,
    total: i64,
) -> i64 {
    use sqlx::Row;
    sqlx::query(
        "INSERT INTO TRANSACTIONS_HEADER \
         (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, \
          TOTAL_AMOUNT, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, IS_SCHEDULED) \
         VALUES (1, ?, ?, ?, ?, ?, 0, 1, 0) RETURNING TRANSACTION_ID",
    )
    .bind(category1)
    .bind(from)
    .bind(to)
    .bind(date)
    .bind(total)
    .fetch_one(pool)
    .await
    .unwrap()
    .get::<i64, _>("TRANSACTION_ID")
}

async fn pair_as_cancelled(pool: &sqlx::SqlitePool, expense_id: i64, refund_id: i64) {
    sqlx::query(crate::sql_queries::TRANSACTION_CANCELLATION_INSERT)
        .bind(1_i64)
        .bind(expense_id)
        .bind(refund_id)
        .execute(pool)
        .await
        .unwrap();
}

async fn run(pool: &sqlx::SqlitePool, request: &AggregationRequest) -> Vec<AggregationResult> {
    let (sql, binds) = build_query(request, "ja");
    bind_all(sqlx::query_as::<_, AggregationResult>(&sql), binds)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn should_drop_the_cancelled_expense_from_its_category_with_count_and_amount_together_when_a_pair_exists() {
    let pool = setup_aggregation_test_db().await;
    let kept = insert_test_header(&pool, 1, 0, 1, 500).await;
    insert_detail(&pool, 1, kept, 1, "FOOD", 500, 0, Some(500)).await;
    let cancelled = insert_test_header(&pool, 1, 0, 1, 3000).await;
    insert_detail(&pool, 1, cancelled, 1, "FOOD", 3000, 0, Some(3000)).await;
    // Refunded the next month: the June figures must not count the expense.
    let refund = insert_cancel_header(&pool, "INCOME", "NONE", "CASH", "2024-07-05", 3000).await;
    pair_as_cancelled(&pool, cancelled, refund).await;

    let results = run(&pool, &june_2024_request(GroupBy::Category2)).await;

    assert_eq!(results.len(), 1, "{:?}", results);
    let food = &results[0];
    assert_eq!(food.group_key, "EXPENSE/FOOD");
    assert_eq!(food.total_amount, -500);
    assert_eq!(food.count, 1, "the cancelled expense must leave the count too");
    assert_eq!(food.avg_amount, -500, "average = total / count");
}

#[tokio::test]
async fn should_leave_out_both_the_expense_and_its_refund_when_header_groups_are_summed() {
    let pool = setup_aggregation_test_db().await;
    insert_cancel_header(&pool, "EXPENSE", "CASH", "BANK", "2024-06-10", 800).await;
    let cancelled = insert_cancel_header(&pool, "EXPENSE", "CASH", "BANK", "2024-06-10", 3000).await;
    let refund = insert_cancel_header(&pool, "INCOME", "NONE", "CASH", "2024-06-10", 3000).await;
    pair_as_cancelled(&pool, cancelled, refund).await;

    let results = run(&pool, &june_2024_request(GroupBy::Date)).await;

    assert_eq!(results.len(), 1, "{:?}", results);
    assert_eq!(results[0].total_amount, -800, "neither -3000 nor the +3000 refund may be summed");
    assert_eq!(results[0].count, 1);
}

#[tokio::test]
async fn should_keep_the_account_total_and_drop_the_pair_from_the_count_when_grouped_by_account() {
    let pool = setup_aggregation_test_db().await;
    sqlx::query(
        "CREATE TABLE ACCOUNTS (USER_ID INTEGER NOT NULL, ACCOUNT_CODE TEXT NOT NULL, \
         ACCOUNT_NAME TEXT, PRIMARY KEY (USER_ID, ACCOUNT_CODE))",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO ACCOUNTS (USER_ID, ACCOUNT_CODE, ACCOUNT_NAME) VALUES (1, 'CASH', 'Cash')")
        .execute(&pool)
        .await
        .unwrap();
    insert_cancel_header(&pool, "EXPENSE", "CASH", "BANK", "2024-06-10", 500).await;
    let cancelled = insert_cancel_header(&pool, "EXPENSE", "CASH", "BANK", "2024-06-11", 3000).await;
    let refund = insert_cancel_header(&pool, "INCOME", "NONE", "CASH", "2024-06-20", 3000).await;
    pair_as_cancelled(&pool, cancelled, refund).await;

    let results = run(&pool, &june_2024_request(GroupBy::Account)).await;

    let cash = results.iter().find(|r| r.group_key == "CASH").expect("CASH row");
    assert_eq!(cash.total_amount, -500, "the pair nets to 0 on the paying account");
    assert_eq!(cash.count, 1);
    assert_eq!(cash.avg_amount, -500);
}
