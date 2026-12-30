use super::*;
use crate::services;

// Regression pins for PR6 / Fable-5 #22. `monthly_bounds_with_shift_for`
// used to hand an unvalidated `month` down to
// `services::period::monthly_period_bounds`, whose `.expect("end_of_month:
// year/month must be valid")` panicked the backend thread on `month == 13`.
// A dummy in-memory pool is enough because the guard short-circuits before
// any query runs.
#[tokio::test]
async fn monthly_bounds_with_shift_rejects_out_of_range_month() {
    let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();
    for bad_month in [0u32, 13, 100] {
        let result = monthly_bounds_with_shift_for(
            &pool,
            /*user_id*/ 1,
            2026,
            bad_month,
            /*start_day*/ 1,
            services::holiday::HolidayShift::None,
        )
        .await;
        assert!(
            result.is_err(),
            "month={} must be rejected before period::end_of_month runs",
            bad_month
        );
        let message = result.unwrap_err();
        assert!(
            message.contains(&bad_month.to_string()),
            "error must name the offending month: {}",
            message
        );
    }
}

#[tokio::test]
async fn monthly_bounds_with_shift_accepts_boundary_months() {
    let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();
    for good_month in [1u32, 12] {
        let result = monthly_bounds_with_shift_for(
            &pool,
            1,
            2026,
            good_month,
            1,
            services::holiday::HolidayShift::None,
        )
        .await;
        assert!(
            result.is_ok(),
            "month={} boundary must still be accepted: {:?}",
            good_month,
            result.err()
        );
    }
}
