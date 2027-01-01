//! Latent-audit (2026-09) regression tests for `services::aggregation`.
//!
//! Each test pins a bug found in the 2026-09 latent-bug audit. The bugs are
//! fixed, and the tests run in the normal `cargo test` suite.

use super::*;
use super::request::calculate_week_range;
use chrono::Datelike;

// -----------------------------------------------------------------------------
// Fixtures (copied / extended from `super::tests`)
// -----------------------------------------------------------------------------

async fn setup_db() -> sqlx::SqlitePool {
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
        "CREATE TABLE CATEGORY1_I18N (
            USER_ID INTEGER NOT NULL,
            CATEGORY1_CODE TEXT NOT NULL,
            LANG_CODE TEXT NOT NULL,
            CATEGORY1_NAME_I18N TEXT,
            PRIMARY KEY (USER_ID, CATEGORY1_CODE, LANG_CODE)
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
        "CREATE TABLE CATEGORY3 (
            USER_ID INTEGER NOT NULL,
            CATEGORY1_CODE TEXT NOT NULL,
            CATEGORY2_CODE TEXT NOT NULL,
            CATEGORY3_CODE TEXT NOT NULL,
            DISPLAY_ORDER INTEGER,
            CATEGORY3_NAME TEXT,
            PRIMARY KEY (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE)
        )",
        "CREATE TABLE CATEGORY3_I18N (
            USER_ID INTEGER NOT NULL,
            CATEGORY1_CODE TEXT NOT NULL,
            CATEGORY2_CODE TEXT NOT NULL,
            CATEGORY3_CODE TEXT NOT NULL,
            LANG_CODE TEXT NOT NULL,
            CATEGORY3_NAME_I18N TEXT,
            PRIMARY KEY (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, LANG_CODE)
        )",
        "CREATE TABLE I18N_RESOURCES (
            RESOURCE_ID INTEGER PRIMARY KEY,
            RESOURCE_KEY TEXT NOT NULL,
            LANG_CODE TEXT NOT NULL,
            RESOURCE_VALUE TEXT NOT NULL
        )",
        "CREATE TABLE PRODUCTS (
            USER_ID INTEGER NOT NULL,
            PRODUCT_ID INTEGER NOT NULL,
            PRODUCT_NAME TEXT,
            PRIMARY KEY (USER_ID, PRODUCT_ID)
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
        "INSERT INTO USERS (USER_ID, NAME, PAW, ROLE, ENTRY_DT) \
         VALUES (1, 'tester', 'x', 1, '2024-01-01')",
        "INSERT INTO CATEGORY1 (USER_ID, CATEGORY1_CODE, CATEGORY1_NAME, DISPLAY_ORDER) \
         VALUES (1, 'EXPENSE', '支出', 1)",
        "INSERT INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER, CATEGORY2_NAME) \
         VALUES (1, 'EXPENSE', 'FOOD', 1, '食費')",
        "INSERT INTO CATEGORY2 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER, CATEGORY2_NAME) \
         VALUES (1, 'EXPENSE', 'DAILY', 2, '日用品')",
        "INSERT INTO CATEGORY3 (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, DISPLAY_ORDER, CATEGORY3_NAME) \
         VALUES (1, 'EXPENSE', 'FOOD', 'RICE', 1, '米')",
        "INSERT INTO PRODUCTS (USER_ID, PRODUCT_ID, PRODUCT_NAME) VALUES (1, 1, '米5kg')",
    ];
    for statement in create_statements {
        sqlx::query(statement).execute(&pool).await.unwrap();
    }
    pool
}

/// One EXPENSE header on 2024-06-15.
async fn insert_header(
    pool: &sqlx::SqlitePool,
    rounding_type: i64,
    tax_included_type: i64,
    total_amount: i64,
) -> i64 {
    use sqlx::Row;
    let row = sqlx::query(
        "INSERT INTO TRANSACTIONS_HEADER \
         (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, \
          TOTAL_AMOUNT, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, IS_SCHEDULED) \
         VALUES (1, 'EXPENSE', 'CASH', NULL, '2024-06-15', ?, ?, ?, 0) \
         RETURNING TRANSACTION_ID",
    )
    .bind(total_amount)
    .bind(rounding_type)
    .bind(tax_included_type)
    .fetch_one(pool)
    .await
    .unwrap();
    row.get::<i64, _>("TRANSACTION_ID")
}

#[allow(clippy::too_many_arguments)]
async fn insert_detail_full(
    pool: &sqlx::SqlitePool,
    transaction_id: i64,
    detail_id: i64,
    category2: Option<&str>,
    category3: Option<&str>,
    product_id: Option<i64>,
    amount: i64,
    tax_rate: i64,
    amount_including_tax: Option<i64>,
) {
    sqlx::query(
        "INSERT INTO TRANSACTIONS_DETAIL \
         (USER_ID, TRANSACTION_ID, DETAIL_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, \
          PRODUCT_ID, ITEM_NAME, AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX) \
         VALUES (1, ?, ?, 'EXPENSE', ?, ?, ?, 'item', ?, ?, ?)",
    )
    .bind(transaction_id)
    .bind(detail_id)
    .bind(category2)
    .bind(category3)
    .bind(product_id)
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

async fn run(
    pool: &sqlx::SqlitePool,
    group_by: GroupBy,
) -> Result<Vec<AggregationResult>, String> {
    execute_aggregation(pool, &june_2024_request(group_by), "ja").await
}

fn sum_total(rows: &[AggregationResult]) -> i64 {
    rows.iter().map(|r| r.total_amount).sum()
}

/// Seed: one fully-categorised transaction (FOOD/RICE, 1000 @10% → 1100) and one
/// transaction whose single detail has NULL CATEGORY2/3 (500 @10% → 550).
async fn seed_h1(pool: &sqlx::SqlitePool) {
    let t1 = insert_header(pool, 0, 1, 1100).await;
    insert_detail_full(pool, t1, 1, Some("FOOD"), Some("RICE"), Some(1), 1000, 10, Some(1100)).await;
    let t2 = insert_header(pool, 0, 1, 550).await;
    insert_detail_full(pool, t2, 1, None, None, None, 500, 10, Some(550)).await;
}

fn assert_unspecified_group(rows: &[AggregationResult], known_key: &str, expected: i64) {
    let known: Vec<_> = rows.iter().filter(|r| r.group_key == known_key).collect();
    assert_eq!(known.len(), 1, "expected one {} row: {:?}", known_key, rows);
    assert_eq!(known[0].total_amount, -1100, "categorised row total: {:?}", rows);
    let unspecified: Vec<_> = rows.iter().filter(|r| r.group_key != known_key).collect();
    assert_eq!(unspecified.len(), 1, "expected exactly one unspecified group: {:?}", rows);
    assert_eq!(
        unspecified[0].group_name, "",
        "unspecified group name must use the '' sentinel (frontend swaps in common.unspecified): {:?}",
        rows
    );
    assert_eq!(unspecified[0].total_amount, expected, "unspecified total: {:?}", rows);
    assert_eq!(sum_total(rows), -1100 + expected);
}

// -----------------------------------------------------------------------------
// H1
// -----------------------------------------------------------------------------
//
// NOTE (audit 2026-09-26): with sqlx 0.8.6 a NULL TEXT column decodes into
// `String` as "" (no decode error), so these H1 tests currently PASS — the
// crash reported from a raw sqlite reproduction does not surface through
// `execute_aggregation`. They are kept as regression guards pinning the
// unspecified-group behaviour ('' sentinel, totals preserved).

/// H1 — A detail with NULL CATEGORY2_CODE makes `group_key` (and
/// `group_name`) NULL, so `String` decoding fails and the whole Category2
/// aggregation errors out (dashboard charts included).
///
/// Expected: aggregation succeeds; the NULL-category rows land in a single
/// "unspecified" group whose `group_name` is `''` (same sentinel convention
/// as Shop / Product), and totals stay correct.
#[tokio::test]
async fn latent_h1_category2_null_code_goes_to_unspecified_group() {
    let pool = setup_db().await;
    seed_h1(&pool).await;

    let rows = run(&pool, GroupBy::Category2)
        .await
        .expect("Category2 aggregation must not fail when a detail has NULL CATEGORY2_CODE");
    assert_unspecified_group(&rows, "EXPENSE/FOOD", -550);
}

/// H1 — Same as above for Category3: NULL CATEGORY3_CODE (and/or NULL
/// CATEGORY2_CODE) breaks the whole Category3 aggregation.
///
/// Expected: aggregation succeeds with an unspecified group (`group_name ''`)
/// carrying the uncategorised amount; totals stay correct.
#[tokio::test]
async fn latent_h1_category3_null_code_goes_to_unspecified_group() {
    let pool = setup_db().await;
    seed_h1(&pool).await;

    let rows = run(&pool, GroupBy::Category3)
        .await
        .expect("Category3 aggregation must not fail when a detail has NULL CATEGORY3_CODE");
    assert_unspecified_group(&rows, "EXPENSE/FOOD/RICE", -550);
}

/// H1 — Partial case: CATEGORY2 set but CATEGORY3 NULL must not break
/// Category3 aggregation either.
///
/// Expected: Ok, and the grand total equals the categorised amounts.
#[tokio::test]
async fn latent_h1_category3_only_code3_null_does_not_fail() {
    let pool = setup_db().await;
    let t1 = insert_header(&pool, 0, 1, 1100).await;
    insert_detail_full(&pool, t1, 1, Some("FOOD"), None, None, 1000, 10, Some(1100)).await;

    let rows = run(&pool, GroupBy::Category3)
        .await
        .expect("Category3 aggregation must not fail when only CATEGORY3_CODE is NULL");
    assert_eq!(sum_total(&rows), -1100, "{:?}", rows);
}

// -----------------------------------------------------------------------------
// M10
// -----------------------------------------------------------------------------

/// M10 — A header with no details disappears from Category2/Category3/Product
/// aggregation because of the INNER JOIN on TRANSACTIONS_DETAIL, so the
/// trend chart (Category1) and pie chart (Category2) totals disagree.
///
/// Expected: for the same period, the sum over groups for Category2,
/// Category3 and Product each equals the Category1 aggregation total
/// (the detail-less header is counted somewhere, e.g. an unspecified group).
#[tokio::test]
async fn latent_m10_detailless_header_counted_in_detail_groupings() {
    let pool = setup_db().await;
    // Fully categorised transaction: 1000 @10% → 1100.
    let t1 = insert_header(&pool, 0, 1, 1100).await;
    insert_detail_full(&pool, t1, 1, Some("FOOD"), Some("RICE"), Some(1), 1000, 10, Some(1100)).await;
    // Header-only transaction (no details): 500.
    let _t2 = insert_header(&pool, 0, 1, 500).await;

    let category1 = run(&pool, GroupBy::Category1).await.expect("Category1");
    let category1_total = sum_total(&category1);
    assert_eq!(category1_total, -1600, "sanity: Category1 sees both headers: {:?}", category1);

    for gb in [GroupBy::Category2, GroupBy::Category3, GroupBy::Product] {
        let label = format!("{:?}", gb);
        let rows = run(&pool, gb).await.unwrap_or_else(|e| panic!("{}: {}", label, e));
        assert_eq!(
            sum_total(&rows),
            category1_total,
            "{} total must equal Category1 total (detail-less header dropped?): {:?}",
            label,
            rows
        );
    }
}

/// M10 (spec 2026-09-28): the detail-less header forms its own group, keyed
/// `<category1>/__NO_DETAILS__` for Category2 / Category3 (so the dashboard's
/// `EXPENSE/` prefix filter keeps it in the pie chart) and `__NO_DETAILS__`
/// for Product, named by the localised `aggregation.no_details` resource.
#[tokio::test]
async fn latent_m10_detailless_group_key_and_name() {
    let pool = setup_db().await;
    sqlx::query(
        "INSERT INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE) \
         VALUES (1, 'aggregation.no_details', 'ja', '（明細なし）')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let _t = insert_header(&pool, 0, 1, 500).await;

    for (gb, key) in [
        (GroupBy::Category2, "EXPENSE/__NO_DETAILS__"),
        (GroupBy::Category3, "EXPENSE/__NO_DETAILS__"),
        (GroupBy::Product, "__NO_DETAILS__"),
    ] {
        let label = format!("{:?}", gb);
        let rows = run(&pool, gb).await.unwrap_or_else(|e| panic!("{}: {}", label, e));
        assert_eq!(rows.len(), 1, "{}: {:?}", label, rows);
        assert_eq!(rows[0].group_key, key, "{}", label);
        assert_eq!(rows[0].group_name, "（明細なし）", "{}", label);
        assert_eq!(rows[0].total_amount, -500, "{}", label);
        assert_eq!(rows[0].count, 1, "{}", label);
    }
}

// -----------------------------------------------------------------------------
// L9
// -----------------------------------------------------------------------------

/// L9 (accepted as spec, 2026-09-28) — Category2 rounds per
/// (transaction × group × rate) slice, while the header total rounds once per
/// (transaction × rate). Splitting one transaction across groups makes the
/// Category2 sum drift from Category1 by up to (#groups − 1) yen per tax
/// rate; a header-level rounding cannot be split across groups, so the
/// drift is kept and documented on `build_detail_query`.
///
/// Scenario: floor rounding, 8%, FOOD 999 + DAILY 999.
/// Header recommended total = floor(1998 × 1.08) = 2157;
/// per-group rounding gives 1078 + 1078 = 2156.
///
/// Pinned: Category1 is −2157, the two Category2 groups sum to −2156
/// (1 yen = groups − 1, single tax rate).
#[tokio::test]
async fn latent_l9_category2_rounding_drift_is_bounded() {
    let pool = setup_db().await;
    let t = insert_header(&pool, /*floor*/ 0, /*excluded*/ 1, 2157).await;
    insert_detail_full(&pool, t, 1, Some("FOOD"), Some("RICE"), Some(1), 999, 8, Some(1078)).await;
    insert_detail_full(&pool, t, 2, Some("DAILY"), Some("RICE"), Some(1), 999, 8, Some(1078)).await;

    let category1 = run(&pool, GroupBy::Category1).await.expect("Category1");
    assert_eq!(sum_total(&category1), -2157, "sanity: {:?}", category1);

    let category2 = run(&pool, GroupBy::Category2).await.expect("Category2");
    assert_eq!(category2.len(), 2, "{:?}", category2);
    assert_eq!(sum_total(&category2), -2156, "per-group rounding: {:?}", category2);
    let drift = (sum_total(&category2) - sum_total(&category1)).abs();
    assert!(
        drift <= category2.len() as i64 - 1,
        "drift must stay within (groups − 1) yen for a single tax rate: {} for {:?}",
        drift,
        category2
    );
}

// -----------------------------------------------------------------------------
// L11
// -----------------------------------------------------------------------------

/// L11 — `calculate_week_range` (backing `get_weekly_aggregation`) starts
/// week 1 at the first Monday/Sunday ON OR AFTER Jan 1, so the leading days
/// of the year (e.g. 2026-01-01..04, Thu–Sun) belong to no week, and the
/// numbering disagrees with the frontend's ISO-8601 `getWeekNumber`.
///
/// Expected: 2026-01-01 lies inside week 1 (Monday start), and for every
/// day of 2026 whose ISO week-year is 2026, the Monday-start range for its
/// ISO week number contains that day.
#[test]
fn latent_l11_weekly_week1_covers_jan1_and_matches_iso() {
    let jan1 = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    let (s, e) = calculate_week_range(2026, 1, WeekStart::Monday).expect("week 1");
    assert!(
        s <= jan1 && jan1 <= e,
        "2026-01-01 must fall within week 1 (Monday start); got {}..{}",
        s,
        e
    );

    let mut d = jan1;
    while d.year() == 2026 {
        let iso = d.iso_week();
        if iso.year() == 2026 {
            let (s, e) = calculate_week_range(2026, iso.week(), WeekStart::Monday)
                .expect("week range");
            assert!(
                s <= d && d <= e,
                "{} is ISO week {} but backend week {} range is {}..{}",
                d,
                iso.week(),
                iso.week(),
                s,
                e
            );
        }
        d = d.succ_opt().unwrap();
    }
}

/// L11 — Coverage for both week-start modes: every day of the year must
/// belong to some week number 1..=53 returned by `weekly_aggregation`.
///
/// Expected: no day of 2026 is left uncovered (currently Jan 1–3/4 are).
#[test]
fn latent_l11_weekly_every_day_of_year_is_covered() {
    for ws in [WeekStart::Monday, WeekStart::Sunday] {
        let ranges: Vec<(NaiveDate, NaiveDate)> = (1..=53)
            .filter_map(|w| calculate_week_range(2026, w, ws.clone()).ok())
            .collect();
        let mut d = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        while d.year() == 2026 {
            assert!(
                ranges.iter().any(|(s, e)| *s <= d && d <= *e),
                "{} ({:?} start) is not covered by any week 1..=53",
                d,
                ws
            );
            d = d.succ_opt().unwrap();
        }
    }
}

/// L11 (chosen fix): ISO week numbering — a year without week 53 rejects
/// it, and a Sunday-start week begins the day before the same ISO week.
#[test]
fn latent_l11_week_53_and_sunday_start_follow_iso_weeks() {
    // 2025 has 52 ISO weeks; 2026 has 53.
    assert!(calculate_week_range(2025, 53, WeekStart::Monday).is_err());
    assert!(calculate_week_range(2026, 53, WeekStart::Monday).is_ok());

    // 2026-W01 is Mon 2025-12-29 .. Sun 2026-01-04.
    let d = |y, m, dd| NaiveDate::from_ymd_opt(y, m, dd).unwrap();
    assert_eq!(
        calculate_week_range(2026, 1, WeekStart::Monday).unwrap(),
        (d(2025, 12, 29), d(2026, 1, 4))
    );
    assert_eq!(
        calculate_week_range(2026, 1, WeekStart::Sunday).unwrap(),
        (d(2025, 12, 28), d(2026, 1, 3))
    );
}

// -----------------------------------------------------------------------------
// H5 (aggregation side)
// -----------------------------------------------------------------------------

/// H5 (aggregation side) — Under a tax-included header (TAX_INCLUDED_TYPE=0)
/// the detail query treats AMOUNT as already tax-included, but the form
/// always saves AMOUNT tax-excluded, so Category2 under-reports by the tax.
///
/// Spec decided 2026-09-26: AMOUNT is ALWAYS tax-excluded; a tax-included
/// header's total = SUM(AMOUNT_INCLUDING_TAX).
///
/// Expected: AMOUNT=1000, AMOUNT_INCLUDING_TAX=1100, TAX_RATE=10 under an
/// included header aggregates as 1100 (EXPENSE → -1100) in Category2.
#[tokio::test]
async fn latent_h5_included_header_category2_uses_amount_including_tax() {
    let pool = setup_db().await;
    let t = insert_header(&pool, 0, /*tax_included*/ 0, 1100).await;
    insert_detail_full(&pool, t, 1, Some("FOOD"), Some("RICE"), Some(1), 1000, 10, Some(1100)).await;

    let rows = run(&pool, GroupBy::Category2).await.expect("Category2");
    assert_eq!(rows.len(), 1, "{:?}", rows);
    assert_eq!(
        rows[0].total_amount, -1100,
        "included header must aggregate SUM(AMOUNT_INCLUDING_TAX), not tax-excluded AMOUNT"
    );
}

// -----------------------------------------------------------------------------
// Latent scan 2 (2026-09-29)
// -----------------------------------------------------------------------------

/// Insert a header + single detail on 2024-06-15 with an arbitrary category1.
async fn insert_scan2_transaction(
    pool: &sqlx::SqlitePool,
    category1: &str,
    category2: Option<&str>,
    category3: Option<&str>,
    amount: i64,
) {
    use sqlx::Row;
    let row = sqlx::query(
        "INSERT INTO TRANSACTIONS_HEADER \
         (USER_ID, CATEGORY1_CODE, FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE, TRANSACTION_DATE, \
          TOTAL_AMOUNT, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, IS_SCHEDULED) \
         VALUES (1, ?, 'CASH', NULL, '2024-06-15', ?, 0, 1, 0) \
         RETURNING TRANSACTION_ID",
    )
    .bind(category1)
    .bind(amount)
    .fetch_one(pool)
    .await
    .unwrap();
    let transaction_id = row.get::<i64, _>("TRANSACTION_ID");
    sqlx::query(
        "INSERT INTO TRANSACTIONS_DETAIL \
         (USER_ID, TRANSACTION_ID, DETAIL_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, \
          PRODUCT_ID, ITEM_NAME, AMOUNT, TAX_RATE, AMOUNT_INCLUDING_TAX) \
         VALUES (1, ?, 1, ?, ?, ?, NULL, 'item', ?, 0, ?)",
    )
    .bind(transaction_id)
    .bind(category1)
    .bind(category2)
    .bind(category3)
    .bind(amount)
    .bind(amount)
    .execute(pool)
    .await
    .unwrap();
}

/// Checks the three uncategorised amounts stayed in separate, category1-scoped
/// groups: `EXPENSE/...` -5000 and `INCOME/...` +200000.
fn assert_scan2_a6_groups(rows: &[AggregationResult], categorised_key: &str, label: &str) {
    let cat = rows.iter().find(|r| r.group_key == categorised_key);
    assert_eq!(
        cat.map(|r| r.total_amount),
        Some(-3000),
        "{}: categorised row missing/wrong: {:?}",
        label,
        rows
    );
    let expense_unspec: Vec<_> = rows
        .iter()
        .filter(|r| r.group_key.starts_with("EXPENSE/") && r.group_key != categorised_key)
        .collect();
    assert_eq!(
        expense_unspec.iter().map(|r| r.total_amount).sum::<i64>(),
        -5000,
        "{}: the uncategorised EXPENSE detail must stay in an EXPENSE/ group \
         (dashboard filters on the prefix), not be netted with INCOME: {:?}",
        label,
        rows
    );
    let income: Vec<_> = rows.iter().filter(|r| r.group_key.starts_with("INCOME/")).collect();
    assert_eq!(
        income.iter().map(|r| r.total_amount).sum::<i64>(),
        200_000,
        "{}: the uncategorised INCOME detail must stay in an INCOME/ group: {:?}",
        label,
        rows
    );
    assert!(
        rows.iter().all(|r| !r.group_key.is_empty()),
        "{}: no group may have an empty (NULL) key mixing category1s: {:?}",
        label,
        rows
    );
}

/// scan2-A6 — Category2 axis: a detail without CATEGORY2_CODE gets group_key
/// `'EXPENSE/' || NULL` = NULL, so every such detail (EXPENSE and INCOME
/// alike) merges into ONE row whose total is the signed net (+195,000), and
/// the dashboard's `EXPENSE/` filter drops the -5,000 expense.
///
/// Expected: the key keeps category1 when the lower code is missing
/// (e.g. `EXPENSE/`), so the expense and income stay separate.
#[tokio::test]
async fn latent_scan2_a6_category2_missing_code_keeps_category1_in_key() {
    let pool = setup_db().await;
    insert_scan2_transaction(&pool, "EXPENSE", Some("FOOD"), Some("RICE"), 3000).await;
    insert_scan2_transaction(&pool, "EXPENSE", None, None, 5000).await;
    insert_scan2_transaction(&pool, "INCOME", None, None, 200_000).await;

    let rows = run(&pool, GroupBy::Category2).await.expect("Category2");
    assert_scan2_a6_groups(&rows, "EXPENSE/FOOD", "Category2");
}

/// scan2-A6 — Category3 axis: details that have a category2 but no
/// category3 collapse into the NULL-key group across category2s and across
/// EXPENSE/INCOME.
///
/// Expected: the uncategorised-category3 expense stays under an `EXPENSE/`
/// key and the income under an `INCOME/` key.
#[tokio::test]
async fn latent_scan2_a6_category3_missing_code_keeps_category1_in_key() {
    let pool = setup_db().await;
    insert_scan2_transaction(&pool, "EXPENSE", Some("FOOD"), Some("RICE"), 3000).await;
    insert_scan2_transaction(&pool, "EXPENSE", Some("DAILY"), None, 5000).await;
    insert_scan2_transaction(&pool, "INCOME", Some("SALARY"), None, 200_000).await;

    let rows = run(&pool, GroupBy::Category3).await.expect("Category3");
    assert_scan2_a6_groups(&rows, "EXPENSE/FOOD/RICE", "Category3");
}

/// scan2-A5 — `weekly_aggregation_by_date` computes the week with plain
/// `NaiveDate - Duration` / `+ Duration`, which panic on overflow. The
/// command's `%Y-%m-%d` parser accepts signed years (`"+262142-12-31"`), so a
/// direct invoke with a date at the edge of chrono's range panics the
/// command task instead of returning an error.
///
/// Expected: no panic; an `Err` (e.g. `InvalidYear`) for a week that cannot
/// be represented.
#[test]
fn latent_scan2_a5_weekly_by_date_edge_dates_return_err_not_panic() {
    let parsed = NaiveDate::parse_from_str("+262142-12-31", "%Y-%m-%d")
        .expect("sanity: chrono parses a signed year");
    assert_eq!(parsed, NaiveDate::MAX, "sanity");

    for (date, ws) in [
        (NaiveDate::MAX, WeekStart::Monday),
        (NaiveDate::MIN, WeekStart::Sunday),
    ] {
        let label = format!("{} / {:?}", date, ws);
        let result = std::panic::catch_unwind(|| {
            weekly_aggregation_by_date(1, date, ws, GroupBy::Category1)
        });
        match result {
            Err(_) => panic!("{}: weekly_aggregation_by_date panicked instead of returning Err", label),
            Ok(r) => assert!(r.is_err(), "{}: expected Err for an unrepresentable week", label),
        }
    }
}
