use super::*;

// A tiny stand-in spec used only in the pure-Rust helper tests below.
// Every string is nonsense on purpose — these tests do not touch the
// database, they only pin the two `expect_one` mappers.
const TEST_SPEC: MasterCrudSpec = MasterCrudSpec {
    entity_label: "Shop",
    name_label: "Shop name",
    check_duplicate_for_add_sql: "SELECT 1",
    check_duplicate_for_update_sql: "SELECT 1",
    delete_sql: "DELETE",
};

#[test]
fn ensure_update_affected_one_maps_zero_to_not_found() {
    let err = ensure_update_affected_one(&TEST_SPEC, 0).unwrap_err();
    assert_eq!(err.code, ApiError::CODE_NOT_FOUND);
    assert_eq!(err.entity.as_deref(), Some("shop"));
}

#[test]
fn ensure_update_affected_one_passes_positive_count() {
    assert!(ensure_update_affected_one(&TEST_SPEC, 1).is_ok());
    assert!(ensure_update_affected_one(&TEST_SPEC, 42).is_ok());
}

#[test]
fn reject_if_in_use_maps_positive_flag_to_in_use() {
    let err = reject_if_in_use(TEST_SPEC.entity_label, 1).unwrap_err();
    assert_eq!(err.code, ApiError::CODE_IN_USE);
    assert_eq!(err.entity.as_deref(), Some("shop"));
}

#[test]
fn reject_if_in_use_passes_when_flag_is_zero() {
    assert!(reject_if_in_use(TEST_SPEC.entity_label, 0).is_ok());
}
