use super::*;
use crate::consts::{
    KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, KEY_PURPOSE_ADMIN_SECRET_BY_RECOVERY_CODE,
    KEY_PURPOSE_USER_DATABASE,
};

const TEST_PASSWORD: &str = "correct horse battery staple";
const TEST_OTHER_PASSWORD: &str = "another long password here";
const TEST_USER_ID: i64 = 2;
const TEST_OTHER_USER_ID: i64 = 3;

fn user_aad(user_id: i64) -> Vec<u8> {
    key_wrap_aad(KEY_PURPOSE_USER_DATABASE, user_id)
}

#[test]
fn should_give_different_keys_when_generated_twice() {
    assert_ne!(*generate_database_key(), *generate_database_key());
}

#[test]
fn should_return_the_same_key_when_unwrapped_with_the_same_password() {
    let key = generate_database_key();
    let wrapped = wrap_key(&key, TEST_PASSWORD, &user_aad(TEST_USER_ID)).expect("wrap");
    let unwrapped = unwrap_key(&wrapped, TEST_PASSWORD, &user_aad(TEST_USER_ID)).expect("unwrap");
    assert_eq!(*unwrapped, *key);
}

#[test]
fn should_refuse_when_password_is_wrong() {
    let key = generate_database_key();
    let wrapped = wrap_key(&key, TEST_PASSWORD, &user_aad(TEST_USER_ID)).expect("wrap");
    let result = unwrap_key(&wrapped, TEST_OTHER_PASSWORD, &user_aad(TEST_USER_ID));
    assert_eq!(result.err(), Some(DatabaseKeyError::WrongSecret));
}

#[test]
fn should_refuse_when_wrap_is_copied_to_another_user() {
    let key = generate_database_key();
    let wrapped = wrap_key(&key, TEST_PASSWORD, &user_aad(TEST_USER_ID)).expect("wrap");
    let result = unwrap_key(&wrapped, TEST_PASSWORD, &user_aad(TEST_OTHER_USER_ID));
    assert_eq!(result.err(), Some(DatabaseKeyError::WrongSecret));
}

#[test]
fn should_refuse_when_wrap_is_used_for_another_purpose() {
    let key = generate_database_key();
    let aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_PASSWORD, TEST_USER_ID);
    let wrapped = wrap_key(&key, TEST_PASSWORD, &aad).expect("wrap");
    let other_aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_RECOVERY_CODE, TEST_USER_ID);
    let result = unwrap_key(&wrapped, TEST_PASSWORD, &other_aad);
    assert_eq!(result.err(), Some(DatabaseKeyError::WrongSecret));
}

#[test]
fn should_use_a_new_salt_and_nonce_when_the_same_key_is_wrapped_again() {
    let key = generate_database_key();
    let first = wrap_key(&key, TEST_PASSWORD, &user_aad(TEST_USER_ID)).expect("wrap");
    let second = wrap_key(&key, TEST_PASSWORD, &user_aad(TEST_USER_ID)).expect("wrap");
    assert_ne!(first.salt, second.salt);
    assert_ne!(first.ciphertext, second.ciphertext);
}

#[test]
fn should_report_malformed_when_stored_value_is_not_base64() {
    let wrapped = WrappedKey { salt: "!!!".to_string(), ciphertext: "!!!".to_string() };
    let result = unwrap_key(&wrapped, TEST_PASSWORD, &user_aad(TEST_USER_ID));
    assert!(matches!(result, Err(DatabaseKeyError::Malformed(_))));
}

#[test]
fn should_open_sealed_key_when_admin_secret_key_matches() {
    let pair = generate_admin_key_pair();
    let key = generate_database_key();
    let sealed = seal_for_admin(&key, &pair.public_key).expect("seal");
    let opened = open_as_admin(&sealed, &pair.secret_key).expect("open");
    assert_eq!(*opened, *key);
}

#[test]
fn should_refuse_sealed_key_when_admin_secret_key_is_another() {
    let pair = generate_admin_key_pair();
    let other_pair = generate_admin_key_pair();
    let key = generate_database_key();
    let sealed = seal_for_admin(&key, &pair.public_key).expect("seal");
    let result = open_as_admin(&sealed, &other_pair.secret_key);
    assert_eq!(result.err(), Some(DatabaseKeyError::WrongSecret));
}

#[test]
fn should_keep_public_key_when_encoded_and_decoded() {
    let pair = generate_admin_key_pair();
    let encoded = encode_admin_public_key(&pair.public_key);
    assert_eq!(decode_admin_public_key(&encoded).expect("decode"), pair.public_key);
}

#[test]
fn should_open_admin_secret_key_when_recovery_code_is_typed_in_lower_case() {
    let pair = generate_admin_key_pair();
    let code = generate_recovery_code();
    let aad = key_wrap_aad(KEY_PURPOSE_ADMIN_SECRET_BY_RECOVERY_CODE, TEST_USER_ID);
    let wrapped = wrap_key(&pair.secret_key, &code, &aad).expect("wrap");

    let typed = format!(" {} ", code.to_lowercase().replace('-', " "));
    let normalized = normalize_recovery_code(&typed);
    let opened = unwrap_key(&wrapped, &normalized, &aad).expect("unwrap");
    assert_eq!(*opened, *pair.secret_key);
}

#[test]
fn should_have_six_groups_of_four_letters_when_recovery_code_is_generated() {
    let code = generate_recovery_code();
    let groups: Vec<&str> = code.split(RECOVERY_CODE_SEPARATOR).collect();
    assert_eq!(groups.len(), RECOVERY_CODE_GROUP_COUNT);
    for group in groups {
        assert_eq!(group.len(), RECOVERY_CODE_GROUP_LEN);
        assert!(group.bytes().all(|letter| RECOVERY_CODE_ALPHABET.contains(&letter)));
    }
    assert_eq!(*normalize_recovery_code(&code), *code);
}

#[test]
fn should_read_look_alike_letters_as_digits_when_recovery_code_is_normalized() {
    assert_eq!(*normalize_recovery_code("o0il-abcd"), *"0011-ABCD".to_string());
}
