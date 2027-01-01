use super::*;

#[test]
fn should_refuse_when_a_user_renames_themselves_without_a_password() {
    assert!(check_rename_without_password(2, false, 2).is_err());
}

#[test]
fn should_refuse_when_an_administrator_renames_themselves_without_a_password() {
    assert!(check_rename_without_password(1, true, 1).is_err());
}

#[test]
fn should_allow_when_an_administrator_renames_another_user() {
    assert!(check_rename_without_password(1, true, 2).is_ok());
}

#[test]
fn should_refuse_when_a_general_user_renames_another_user() {
    assert!(check_rename_without_password(2, false, 3).is_err());
}
