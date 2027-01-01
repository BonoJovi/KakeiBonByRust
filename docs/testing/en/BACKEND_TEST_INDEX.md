# Backend Test Index

This document lists the main backend tests in Rust. It is not complete: `cargo test -- --list` prints every test.

**Last Updated**: 2026-12-31 JST

The `docs-sync` check makes sure every test named here still exists and that its file is right.

---

## Table of Contents

- [Common Test Suites](#common-test-suites)
  - [validation_tests.rs](#validation_testsrs)
  - [test_helpers.rs](#test_helpersrs)
  - [font_size_tests.rs](#font_size_testsrs)
- [Inline Tests](#inline-tests)
  - [validation.rs](#validationrs)
  - [security.rs](#securityrs)
  - [crypto.rs](#cryptors)
  - [db.rs](#dbrs)
  - [settings.rs](#settingsrs)
  - [api_error.rs](#api_errorrs)
  - [sql_queries.rs](#sql_queriesrs)
  - [services/master_data.rs](#servicesmaster_datars)
  - [services/like_escape.rs](#serviceslike_escapers)
  - [database_key.rs](#database_keyrs)
  - [services/key_store.rs](#serviceskey_storers)
  - [user_database.rs](#user_databasers)
  - [legacy_database.rs](#legacy_databasers)
  - [services/auth.rs](#servicesauthrs)
  - [services/user_management.rs](#servicesuser_managementrs)
  - [services/encryption.rs](#servicesencryptionrs)
  - [services/account.rs](#servicesaccountrs)
  - [services/category.rs](#servicescategoryrs)
  - [services/manufacturer.rs](#servicesmanufacturerrs)
  - [services/product.rs](#servicesproductrs)
  - [services/shop.rs](#servicesshoprs)
  - [services/transaction.rs](#servicestransactionrs)
  - [services/aggregation.rs](#servicesaggregationrs)
  - [services/period.rs](#servicesperiodrs)
  - [services/session.rs](#servicessessionrs)
  - [services/i18n.rs](#servicesi18nrs)
  - [services/recurring.rs](#servicesrecurringrs)
  - [lib.rs](#librs)

---

## Common Test Suites

### validation_tests.rs

Reusable test suite for password validation.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_empty_passwords` | Reject completely empty and whitespace-only passwords | src/unit_tests/validation_tests.rs |
| `test_whitespace_only_passwords` | Reject passwords with only spaces, tabs, newlines | src/unit_tests/validation_tests.rs |
| `test_short_passwords` | Reject passwords shorter than 16 characters | src/unit_tests/validation_tests.rs |
| `test_password_length_boundaries` | Boundary value test: 15 (reject), 16 (accept), 17 (accept) | src/unit_tests/validation_tests.rs |
| `test_valid_password_variations` | Accept valid passwords with special chars, Unicode, spaces | src/unit_tests/validation_tests.rs |
| `test_password_confirmation_logic` | Test password confirmation match/mismatch/case sensitivity | src/unit_tests/validation_tests.rs |
| `test_full_validation` | Full validation combining password and confirmation | src/unit_tests/validation_tests.rs |
| `test_validation_error_priority` | Test error priority when multiple errors exist | src/unit_tests/validation_tests.rs |
| `test_passwords_with_spaces` | Handle passwords with leading/trailing/internal spaces | src/unit_tests/validation_tests.rs |
| `test_boundary_cases` | Test very long passwords and special strings | src/unit_tests/validation_tests.rs |

**Total**: 10 tests

### test_helpers.rs

Test helper functions (no test functions, utilities only)

### font_size_tests.rs

Test suite for font size settings functionality.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_font_size_default` | Verify default font size | src/unit_tests/font_size_tests.rs |
| `test_set_font_size_small` | Test setting Small size | src/unit_tests/font_size_tests.rs |
| `test_set_font_size_medium` | Test setting Medium size | src/unit_tests/font_size_tests.rs |
| `test_set_font_size_large` | Test setting Large size | src/unit_tests/font_size_tests.rs |
| `test_validate_font_size_preset` | Validate preset sizes | src/unit_tests/font_size_tests.rs |
| `test_validate_font_size_custom_percentage` | Validate custom percentage | src/unit_tests/font_size_tests.rs |
| `test_invalid_font_size_custom_percentage` | Reject invalid custom percentage | src/unit_tests/font_size_tests.rs |
| `test_invalid_font_size_string` | Reject invalid strings | src/unit_tests/font_size_tests.rs |
| `test_font_size_persistence` | Test font size persistence | src/unit_tests/font_size_tests.rs |
| `test_font_size_custom_percentage_persistence` | Test custom percentage persistence | src/unit_tests/font_size_tests.rs |
| `test_font_size_boundary_values` | Test boundary values (50%, 200%) | src/unit_tests/font_size_tests.rs |
| `test_font_size_overwrite` | Test font size overwrite | src/unit_tests/font_size_tests.rs |
| `test_font_size_constants` | Verify font size constants | src/unit_tests/font_size_tests.rs |

**Total**: 13 tests

---

## Inline Tests

Tests implemented in `#[cfg(test)]` blocks within each functional module.

### validation.rs

Password validation logic tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_all_password_validations` | Run all password validation tests | src/unit_tests/validation.rs |
| `test_empty_password` | Reject empty password | src/unit_tests/validation.rs |
| `test_whitespace_only_password` | Reject whitespace-only password | src/unit_tests/validation.rs |
| `test_password_too_short` | Reject password that's too short (5 chars) | src/unit_tests/validation.rs |
| `test_single_character_password` | Reject single character password | src/unit_tests/validation.rs |
| `test_password_exactly_15_characters` | Reject exactly 15 character password | src/unit_tests/validation.rs |
| `test_password_exactly_16_characters` | Accept exactly 16 character password | src/unit_tests/validation.rs |
| `test_password_more_than_16_characters` | Accept 16+ character password | src/unit_tests/validation.rs |
| `test_password_with_spaces` | Accept password with spaces | src/unit_tests/validation.rs |
| `test_password_with_special_characters` | Accept password with special characters | src/unit_tests/validation.rs |
| `test_password_with_unicode` | Accept password with Unicode characters (16 BMP JA chars) | src/unit_tests/validation.rs |
| `test_multibyte_password_below_min_length_rejected` | Reject 15-char JA password despite byte count >= 16 (Fable-5 #9 regression guard) | src/unit_tests/validation.rs |
| `test_multibyte_password_at_min_length_accepted` | Accept 16-char JA password at Unicode-scalar boundary | src/unit_tests/validation.rs |
| `test_very_long_password` | Accept very long password (128 chars) | src/unit_tests/validation.rs |
| `test_password_confirmation_matching` | Test password confirmation match | src/unit_tests/validation.rs |
| `test_password_confirmation_not_matching` | Test password confirmation mismatch | src/unit_tests/validation.rs |
| `test_password_confirmation_case_sensitive` | Test case sensitivity in confirmation | src/unit_tests/validation.rs |
| `test_full_validation_with_valid_passwords` | Full validation (valid) | src/unit_tests/validation.rs |
| `test_full_validation_with_empty_password` | Full validation (empty password) | src/unit_tests/validation.rs |
| `test_full_validation_with_short_password` | Full validation (short password) | src/unit_tests/validation.rs |
| `test_full_validation_with_non_matching_passwords` | Full validation (mismatch) | src/unit_tests/validation.rs |
| `test_full_validation_error_priority` | Test error priority | src/unit_tests/validation.rs |
| `test_password_with_leading_trailing_spaces` | Password with leading/trailing spaces | src/unit_tests/validation.rs |
| `test_numeric_password` | Numeric-only password | src/unit_tests/validation.rs |
| `test_password_boundary_cases` | Boundary cases (15, 16, 17 chars) | src/unit_tests/validation.rs |

**Total**: 25 tests

### security.rs

Security functionality tests (password hashing, encryption key derivation).

| Test Function | Description | File |
|---------------|-------------|------|
| `test_hash_password` | Test password hashing | src/unit_tests/security.rs |
| `test_verify_password_success` | Test successful password verification | src/unit_tests/security.rs |
| `test_verify_password_failure` | Test failed password verification | src/unit_tests/security.rs |
| `test_hash_uniqueness` | Test hash uniqueness (same password, different hash) | src/unit_tests/security.rs |
| `test_derive_encryption_key` | Test encryption key derivation | src/unit_tests/security.rs |
| `test_derive_encryption_key_deterministic` | Test key derivation determinism (same input, same key) | src/unit_tests/security.rs |
| `test_derive_encryption_key_different_passwords` | Generate different keys for different passwords | src/unit_tests/security.rs |
| `test_derive_encryption_key_different_salts` | Generate different keys for different salts | src/unit_tests/security.rs |
| `test_derive_encryption_key_short_salt` | Error handling for short salt | src/unit_tests/security.rs |
| `test_empty_password_hash` | Hash empty password | src/unit_tests/security.rs |
| `test_long_password` | Hash long password | src/unit_tests/security.rs |
| `test_unicode_password` | Hash Unicode password | src/unit_tests/security.rs |
| `test_special_characters_password` | Hash password with special characters | src/unit_tests/security.rs |
| `should_not_equal_the_stored_hash_when_the_key_uses_the_hash_salt` | A key derived with a stored hash's salt differs from that hash (Devin security review, round 3) | src/unit_tests/security.rs |

**Total**: 14 tests

### crypto.rs

AES-256-GCM encryption/decryption tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_encrypt_decrypt_basic` | Basic encryption/decryption | src/unit_tests/crypto.rs |
| `test_encrypt_produces_different_outputs` | Same plaintext produces different ciphertexts | src/unit_tests/crypto.rs |
| `test_empty_string` | Encrypt empty string | src/unit_tests/crypto.rs |
| `test_long_string` | Encrypt long string | src/unit_tests/crypto.rs |
| `test_unicode_text` | Encrypt Unicode string | src/unit_tests/crypto.rs |
| `test_special_characters` | Encrypt special characters | src/unit_tests/crypto.rs |
| `test_newlines_and_whitespace` | Encrypt string with newlines and whitespace | src/unit_tests/crypto.rs |
| `test_different_keys_produce_different_results` | Different keys produce different ciphertexts | src/unit_tests/crypto.rs |
| `test_wrong_key_fails_decryption` | Decryption fails with wrong key | src/unit_tests/crypto.rs |
| `test_corrupted_ciphertext` | Decryption fails with corrupted ciphertext | src/unit_tests/crypto.rs |
| `test_invalid_base64` | Decryption fails with invalid Base64 | src/unit_tests/crypto.rs |
| `test_too_short_ciphertext` | Decryption fails with too short ciphertext | src/unit_tests/crypto.rs |
| `test_numeric_strings` | Encrypt numeric strings | src/unit_tests/crypto.rs |
| `test_json_like_string` | Encrypt JSON-like string | src/unit_tests/crypto.rs |
| `test_sql_like_string` | Encrypt SQL-like string | src/unit_tests/crypto.rs |
| `should_fail_to_decrypt_when_the_associated_data_differs` | Decryption fails when the associated data differs (Devin security review, round 3) | src/unit_tests/crypto.rs |

**Total**: 16 tests

### db.rs

Database initialization and migration tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_wal_mode_enabled` | Verify WAL mode is enabled | src/unit_tests/db.rs |
| `test_transactions_detail_migration` | Test transactions_detail table migration | src/unit_tests/db.rs |
| `test_migrate_survives_orphaned_memo_reference` | Migration cope with FK-orphaned MEMO_ID from legacy DBs (Fable-5 #11) | src/unit_tests/db.rs |
| `test_migrate_leaves_foreign_keys_on` | PRAGMA foreign_keys is restored to ON on the acquired connection after migration (Fable-5 #11) | src/unit_tests/db.rs |
| `migrate_shops_unique_dedupes_and_repoints_references` | End-to-end proof that duplicate SHOPS rows collapse onto the smallest SHOP_ID, TRANSACTIONS_HEADER + RECURRING_RULES references are repointed, the unique index is created, and further duplicate inserts are rejected (PR15, Fable-5 #20) | src/unit_tests/db.rs |
| `migrate_shops_unique_is_idempotent` | A second run of a successful migration is a no-op and leaves the data untouched (PR15, Fable-5 #20) | src/unit_tests/db.rs |
| `migrate_shops_unique_scopes_per_user` | User A and User B may each own a shop with the same SHOP_NAME — the uniqueness scope is per-user (PR15, Fable-5 #20) | src/unit_tests/db.rs |
| `migrate_shops_unique_keeps_active_row_over_soft_deleted_older_id` | When a soft-deleted old shop (smaller SHOP_ID, `IS_DISABLED=1`) coexists with a re-created active shop of the same name (larger SHOP_ID, `IS_DISABLED=0`), the migration keeps the active row as survivor and repoints legacy transaction references onto it (PR15, Devin #118 review) | src/unit_tests/db.rs |
| `pool_connections_all_enforce_foreign_keys` | Every connection the pool hands out enforces `PRAGMA foreign_keys = ON`, not just the first one. Pre-fix, only the connection that ran the one-shot `execute()` at startup had FKs enabled; the SHOPS user-cascade migration was toothless on any borrower that got a later connection (CodeRabbit outside-diff on #128) | src/unit_tests/db.rs |
| `migrate_shops_user_id_cascade_adds_cascade_fk_and_preserves_rows` | Table recreate swaps the SHOPS.USER_ID FK to `ON DELETE CASCADE` while keeping every SHOP_ID and column value verbatim (Fable-5 #11) | src/unit_tests/db.rs |
| `migrate_shops_user_id_cascade_is_idempotent` | Second run of the SHOPS cascade migration finds the CASCADE FK already present and returns early — no DROP/RENAME on already-migrated DBs (Fable-5 #11) | src/unit_tests/db.rs |
| `user_delete_cascades_to_shops_after_migration` | End-to-end guarantee: after the cascade migration, deleting a user with SHOPS rows succeeds and takes those rows with it — the pre-fix DELETE aborted with `FOREIGN KEY constraint failed` (Fable-5 #11) | src/unit_tests/db.rs |
| `should_migrate_shops_when_an_unrelated_table_already_has_a_dangling_reference` | A foreign-key violation that was already in another table (for example a detail row whose header is gone) no longer fails the SHOPS cascade migration and stops the app from starting; only violations the recreate adds fail it | src/unit_tests/db.rs |
| `should_report_only_new_violations_when_some_were_already_there` | The before/after comparison of `PRAGMA foreign_key_check` returns only the violations that appeared after the recreate, nothing when the two lists are equal, and lets one old row cancel only one equal new row | src/unit_tests/db.rs |
| `should_update_the_wording_when_the_database_has_an_older_seeded_text` | Startup brings an i18n wording that was fixed in dbaccess.sql up to date in a database that still has the older text, and records UPDATE_DT; before, INSERT OR IGNORE left the old text (latent-audit L33) | src/unit_tests/db.rs |
| `should_update_the_wording_when_the_key_is_stored_under_another_resource_id` | The wording is brought up to date even when the existing row has the same key and language under a different RESOURCE_ID (latent-audit L33) | src/unit_tests/db.rs |
| `should_keep_the_other_row_when_only_the_resource_id_is_taken` | When the seed's RESOURCE_ID already holds a different key, startup does not fail and that row is kept as it is (latent-audit L33) | src/unit_tests/db.rs |
| `should_seed_each_resource_id_and_key_once_when_dbaccess_sql_is_read` | dbaccess.sql seeds every RESOURCE_ID and every RESOURCE_KEY + LANG_CODE only once, so a second row can neither be skipped silently nor overwrite the first (latent-audit L33) | src/unit_tests/db.rs |
| `latent_h5_migration_backfills_null_amount_including_tax` | Startup migration backfills NULL AMOUNT_INCLUDING_TAX from AMOUNT + TAX_AMOUNT (latent-audit H5) | src/latent_audit/db.rs |
| `latent_m3_startup_removes_orphan_user_categories` | Startup cleanup removes category rows of deleted users and keeps live users' (latent-audit M3) | src/latent_audit/db.rs |
| `latent_m2_startup_repairs_header_category1_mismatch` | Startup sets a header whose category1 disagrees with its details back to the details' category1 and moves its account to that side; mixed-detail and consistent headers are left alone (latent-audit M2) | src/latent_audit/db.rs |
| `latent_m2_accounts_follow_category1_side` | The account moves to the side the new category1 uses (expense: FROM, income: TO) (latent-audit M2) | src/latent_audit/db.rs |
| `latent_scan2_r3_2021_holidays_are_correct_and_repaired` | A fresh DB has the real 2021 holidays (07-22, 07-23, 08-08, 08-09, not 07-19 / 08-11 / 10-11), and the startup seeding repairs a DB that an older build seeded with the wrong rows (latent-audit scan2-R3) | src/latent_audit/db.rs |

**Total**: 23 tests

### settings.rs

Settings management functionality tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_settings_manager_creation` | Test SettingsManager creation | src/unit_tests/settings.rs |
| `test_get_and_set_string` | Get and set string values | src/unit_tests/settings.rs |
| `test_get_and_set_int` | Get and set integer values | src/unit_tests/settings.rs |
| `test_get_and_set_bool` | Get and set boolean values | src/unit_tests/settings.rs |
| `test_save_and_reload` | Save and reload settings | src/unit_tests/settings.rs |
| `test_remove_entry` | Remove entry | src/unit_tests/settings.rs |
| `test_entry_not_found` | Error handling for non-existent entry | src/unit_tests/settings.rs |
| `test_complex_type` | Save and retrieve complex types (JSON) | src/unit_tests/settings.rs |
| `test_keys_list` | Retrieve keys list | src/unit_tests/settings.rs |
| `test_save_leaves_no_temporary_sibling_and_target_is_parseable` | Successful save renames tmp away and leaves target valid (Fable-5 #10) | src/unit_tests/settings.rs |
| `test_repeated_saves_do_not_accumulate_temporary_files` | Repeated saves keep the filesystem clean (Fable-5 #10) | src/unit_tests/settings.rs |
| `test_stale_temporary_file_is_not_loaded` | A leftover `.tmp` from a crashed save is inert; real target still loads (Fable-5 #10) | src/unit_tests/settings.rs |
| `latent_l28_null_settings_file_falls_back_to_defaults` | A `null` settings file falls back to defaults instead of failing startup (latent-audit L28) | src/latent_audit/settings.rs |
| `latent_l28_array_settings_file_falls_back_to_defaults` | A `[]` settings file falls back to defaults (latent-audit L28) | src/latent_audit/settings.rs |
| `latent_l28_truncated_settings_file_falls_back_to_defaults` | A truncated JSON settings file falls back to defaults (latent-audit L28) | src/latent_audit/settings.rs |
| `latent_l28_corrupt_settings_file_is_backed_up_and_replaced_on_save` | The unreadable file is kept as `<name>.corrupt` and the next save writes a valid file (latent-audit L28) | src/latent_audit/settings.rs |
| `latent_l28_existing_backup_is_kept_and_unbackupable_file_is_not_replaced` | An earlier `.corrupt` backup is never overwritten (next free name is used); with no backup possible the load fails and the original stays untouched (latent-audit L28) | src/latent_audit/settings.rs |
| `latent_l28_backup_holds_the_content_that_failed_to_parse` | The `.corrupt` backup holds exactly the content that failed to parse, even if the file changed after it was read (latent-audit L28) | src/latent_audit/settings.rs |

**Total**: 18 tests

### api_error.rs

`ApiError` — structured error type serialised into `{ code, message, entity? }` for the Tauri master-CRUD command wrappers. Introduced by Fable-5 review #23/#D4 so the frontend classifier can key off `err.code` instead of substring-matching English messages.

| Test Function | Description | File |
|---------------|-------------|------|
| `duplicate_name_carries_lowercased_entity_and_stable_code` | `ApiError::duplicate_name("Shop")` → `code="duplicate_name"`, `entity="shop"` | src/unit_tests/api_error.rs |
| `not_found_carries_lowercased_entity_and_stable_code` | `ApiError::not_found("Manufacturer")` → `code="not_found"`, `entity="manufacturer"` | src/unit_tests/api_error.rs |
| `duplicate_code_carries_lowercased_entity_and_distinct_code` | `ApiError::duplicate_code("Account")` → `code="duplicate_code"` (distinct from `duplicate_name`) | src/unit_tests/api_error.rs |
| `admin_protected_carries_lowercased_entity_and_stable_code` | `ApiError::admin_protected("User")` → `code="admin_protected"` (for user-management delete guard) | src/unit_tests/api_error.rs |
| `manufacturer_not_found_has_its_own_code` | `ApiError::manufacturer_not_found()` → `code="manufacturer_not_found"` (distinct from generic `not_found`) | src/unit_tests/api_error.rs |
| `validation_carries_message_through_and_omits_entity` | `ApiError::validation(msg)` → `code="validation"`, message passed through, no entity | src/unit_tests/api_error.rs |
| `database_from_sqlx_row_not_found` | `sqlx::Error → ApiError::database` via `From<sqlx::Error>` | src/unit_tests/api_error.rs |
| `serialises_with_snake_case_code_and_optional_entity` | Serialised JSON has snake_case `code` and populated `entity` field | src/unit_tests/api_error.rs |
| `serialises_without_entity_key_when_none` | Serialised JSON omits `entity` when None (via `skip_serializing_if`) | src/unit_tests/api_error.rs |
| `in_use_carries_lowercased_entity_and_stable_code` | `ApiError::in_use("Shop")` → `code="in_use"`, `entity="shop"` (master delete-lock guard) | src/unit_tests/api_error.rs |
| `last_general_user_has_its_own_code_and_no_entity` | `UserManagementError::LastGeneralUser` → `code="last_general_user"`, no entity (latent-audit scan2-C5) | src/unit_tests/api_error.rs |

**Total**: 11 tests

### sql_queries.rs

SQL statement definitions. Created/updated timestamps (`ENTRY_DT` / `UPDATE_DT`) are stored in UTC everywhere (`datetime('now')`; `chrono::Utc::now()` on the Rust side).

| Test Function | Description | File |
|---------------|-------------|------|
| `test_sql_queries_store_timestamps_in_utc` | No statement in `sql_queries.rs` writes local time (memos, recurring-generated transactions and table defaults used to) | src/unit_tests/sql_queries.rs |
| `test_init_sql_stores_timestamps_in_utc` | `dbaccess.sql` defaults timestamps to UTC, not local time | src/unit_tests/sql_queries.rs |
| `test_recurring_rules_insert_sets_entry_dt_explicitly` | `RECURRING_RULES_INSERT` sets `ENTRY_DT` itself, because databases created before this change keep the local-time column default | src/unit_tests/sql_queries.rs |

**Total**: 3 tests

### services/master_data.rs

Pure-Rust tests for the shared master-CRUD helpers (`MasterCrudSpec` + `ensure_update_affected_one` + `run_delete_expect_one`) introduced in PR3 (Fable-5 #26).

| Test Function | Description | File |
|---------------|-------------|------|
| `ensure_update_affected_one_maps_zero_to_not_found` | `rows_affected == 0` on an UPDATE maps to `ApiError::not_found(entity)` from the spec | src/services/unit_tests/master_data.rs |
| `ensure_update_affected_one_passes_positive_count` | Positive rows_affected returns Ok (boundary: 1, 42) | src/services/unit_tests/master_data.rs |
| `reject_if_in_use_maps_positive_flag_to_in_use` | Positive in-use flag maps to `ApiError::in_use(entity)` (master delete-lock guard) | src/services/unit_tests/master_data.rs |
| `reject_if_in_use_passes_when_flag_is_zero` | Zero in-use flag returns Ok (master delete-lock guard) | src/services/unit_tests/master_data.rs |

**Total**: 4 tests

### services/like_escape.rs

Pure-function tests for `escape_like_pattern`, the shared LIKE-metacharacter escaper used by every `LIKE ? ESCAPE '\'` search path (Fable-5 review #23 extracted this from a private helper in `transaction.rs` so `product::search_products_by_name` could share the contract).

| Test Function | Description | File |
|---------------|-------------|------|
| `plain_text_passes_through_unchanged` | Plain ASCII text is returned verbatim | src/services/unit_tests/like_escape.rs |
| `percent_is_escaped` | `%` → `\%` | src/services/unit_tests/like_escape.rs |
| `underscore_is_escaped` | `_` → `\_` | src/services/unit_tests/like_escape.rs |
| `backslash_is_escaped_first_then_metacharacters` | `\` is escaped before `%` / `_` so escapes are not re-escaped | src/services/unit_tests/like_escape.rs |
| `multiple_metacharacters_all_escaped` | `50%_off` → `50\%\_off` | src/services/unit_tests/like_escape.rs |
| `empty_input_yields_empty_output` | Empty input returns empty output | src/services/unit_tests/like_escape.rs |
| `japanese_text_with_percent_escapes_only_the_metacharacter` | 果汁100%ジュース → 果汁100\%ジュース (the Fable-5 #23 pin scenario) | src/services/unit_tests/like_escape.rs |

**Total**: 7 tests

### database_key.rs

Tests for the key parts of the per-user databases (random key, wrapping with the password, sealing with the administrator's public key, recovery code).

| Test Function | Description | File |
|---------------|-------------|------|
| `should_give_different_keys_when_generated_twice` | Each generated key is different | src/unit_tests/database_key.rs |
| `should_return_the_same_key_when_unwrapped_with_the_same_password` | Unwrapping with the same password returns the original key | src/unit_tests/database_key.rs |
| `should_refuse_when_password_is_wrong` | A wrong password does not open the wrap | src/unit_tests/database_key.rs |
| `should_refuse_when_wrap_is_copied_to_another_user` | A wrap copied to another user does not open | src/unit_tests/database_key.rs |
| `should_refuse_when_wrap_is_used_for_another_purpose` | A wrap used for another purpose does not open | src/unit_tests/database_key.rs |
| `should_use_a_new_salt_and_nonce_when_the_same_key_is_wrapped_again` | Wrapping the same key again uses a new salt and nonce | src/unit_tests/database_key.rs |
| `should_report_malformed_when_stored_value_is_not_base64` | A stored value that is not Base64 is reported as malformed | src/unit_tests/database_key.rs |
| `should_open_sealed_key_when_admin_secret_key_matches` | The matching administrator secret key opens a sealed key | src/unit_tests/database_key.rs |
| `should_refuse_sealed_key_when_admin_secret_key_is_another` | Another secret key does not open a sealed key | src/unit_tests/database_key.rs |
| `should_keep_public_key_when_encoded_and_decoded` | The public key survives encoding and decoding | src/unit_tests/database_key.rs |
| `should_open_admin_secret_key_when_recovery_code_is_typed_in_lower_case` | A recovery code typed in lower case still opens the administrator secret key | src/unit_tests/database_key.rs |
| `should_have_six_groups_of_four_letters_when_recovery_code_is_generated` | A recovery code has six groups of four characters | src/unit_tests/database_key.rs |
| `should_read_look_alike_letters_as_digits_when_recovery_code_is_normalized` | Look-alike letters (O, I, L) in a recovery code are read as digits | src/unit_tests/database_key.rs |

**Total**: 13 tests

### services/key_store.rs

Tests for the key tables in the common file (USER_DATABASE_KEYS / ADMIN_KEYS / PASSWORD_RESET_LOG).

| Test Function | Description | File |
|---------------|-------------|------|
| `should_read_back_user_database_key_when_added` | A user's database key reads back after it is added | src/services/unit_tests/key_store.rs |
| `should_return_none_when_user_has_no_database_key` | A user without a database key gives None | src/services/unit_tests/key_store.rs |
| `should_keep_reset_time_until_user_sets_own_password` | The reset time stays until the user sets their own password | src/services/unit_tests/key_store.rs |
| `should_delete_database_key_when_user_is_deleted` | Deleting the user deletes their database key | src/services/unit_tests/key_store.rs |
| `should_read_back_admin_keys_when_added` | The administrator keys read back after they are added | src/services/unit_tests/key_store.rs |
| `should_refuse_second_admin_key_pair` | A second administrator key pair is refused | src/services/unit_tests/key_store.rs |
| `should_list_newest_first_when_resets_are_recorded` | Reset records are listed newest first | src/services/unit_tests/key_store.rs |
| `should_refuse_to_change_or_delete_reset_record` | A reset record cannot be changed or deleted | src/services/unit_tests/key_store.rs |

**Total**: 8 tests

### user_database.rs

Tests for each user's encrypted database (creating, opening at login, password change, delete).

| Test Function | Description | File |
|---------------|-------------|------|
| `should_open_own_database_when_password_is_right` | The right password opens the user's own database | src/unit_tests/user_database.rs |
| `should_refuse_to_open_when_password_is_wrong` | A wrong password does not open it | src/unit_tests/user_database.rs |
| `should_keep_household_data_out_of_common_database_when_user_is_registered` | A registered user's budget data stays out of the common file | src/unit_tests/user_database.rs |
| `should_refuse_general_user_when_administrator_keys_are_missing` | A general user is refused while the administrator keys are missing | src/unit_tests/user_database.rs |
| `should_give_recovery_code_and_own_database_when_admin_registers` | Registering the administrator gives a recovery code and their own database | src/unit_tests/user_database.rs |
| `should_remove_side_files_and_ignore_missing_ones` | Side files (-wal / -shm) are removed and missing ones are ignored | src/unit_tests/user_database.rs |
| `should_open_with_new_password_only_when_password_is_changed` | After a password change only the new password opens it | src/unit_tests/user_database.rs |
| `should_keep_sealed_keys_openable_when_admin_changes_password` | Sealed keys still open after the administrator changes their password | src/unit_tests/user_database.rs |
| `should_remove_database_file_when_user_is_deleted` | Deleting the user removes their file | src/unit_tests/user_database.rs |
| `should_keep_an_existing_file_when_a_new_user_would_get_its_id` | A new user never takes the id of an existing file | src/unit_tests/user_database.rs |
| `should_refuse_to_open_when_the_database_file_is_missing` | A missing file is an error, not recreated empty | src/unit_tests/user_database.rs |
| `should_find_only_user_database_files_when_the_folder_is_checked` | Finds only users' data files (`<id>.sqlite3` and `.moving` files mid-move) in the folder | src/unit_tests/user_database.rs |
| `should_find_no_user_database_files_when_the_folder_does_not_exist` | A missing folder has no data files | src/unit_tests/user_database.rs |

**Total**: 13 tests

### legacy_database.rs

Tests for moving from the single database of older versions (KakeiBonDB.sqlite3) to per-user files.

| Test Function | Description | File |
|---------------|-------------|------|
| `should_copy_the_users_when_the_common_database_is_empty_and_an_older_one_exists` | Users are copied when the common file is empty and an older database exists | src/unit_tests/legacy_database.rs |
| `should_not_copy_when_the_common_database_already_has_users` | Nothing is copied when the common file already has users | src/unit_tests/legacy_database.rs |
| `should_do_nothing_when_there_is_no_older_database` | Nothing happens without an older database | src/unit_tests/legacy_database.rs |
| `should_move_only_the_users_own_rows_when_they_log_in_the_first_time` | A user's first login moves only their own rows | src/unit_tests/legacy_database.rs |
| `should_refuse_a_general_user_when_the_administrator_has_not_logged_in` | A general user is refused before the administrator has logged in | src/unit_tests/legacy_database.rs |
| `should_delete_the_older_database_only_when_every_user_has_moved` | The older database is deleted only once every user has moved | src/unit_tests/legacy_database.rs |
| `should_delete_the_older_unencrypted_backups_with_the_older_database` | The older unencrypted backups are deleted with the older database | src/unit_tests/legacy_database.rs |
| `should_do_nothing_when_the_user_has_already_moved` | Nothing happens for a user who has already moved | src/unit_tests/legacy_database.rs |
| `should_leave_no_key_and_no_file_when_the_move_fails` | A failed move leaves no key and no file | src/unit_tests/legacy_database.rs |
| `should_move_the_users_rows_when_the_administrator_resets_their_password` | An administrator reset also moves the user's rows | src/unit_tests/legacy_database.rs |
| `should_leave_a_moved_users_file_alone_when_the_common_database_was_lost` | A moved user's file is left alone when the common file was lost | src/unit_tests/legacy_database.rs |
| `should_keep_an_older_database_put_back_after_every_user_has_moved` | An older database put back after everyone moved is kept | src/unit_tests/legacy_database.rs |
| `should_drop_the_rows_of_a_user_deleted_before_moving` | A user deleted before moving has their rows dropped from the older database | src/unit_tests/legacy_database.rs |
| `should_accept_the_recovery_code_when_the_older_admin_name_has_surrounding_spaces` | The recovery code works when the older administrator name has surrounding spaces | src/unit_tests/legacy_database.rs |
| `should_leave_no_file_when_a_reset_that_moves_the_user_fails_afterwards` | A reset that moves the user and then fails leaves no file | src/unit_tests/legacy_database.rs |
| `should_finish_the_rename_at_login_when_the_app_stopped_after_the_commit` | A rename interrupted after the commit finishes at the next login | src/unit_tests/legacy_database.rs |
| `should_not_touch_the_moving_file_when_another_run_already_committed_the_key` | The file being built is left alone when another run already committed the key | src/unit_tests/legacy_database.rs |

**Total**: 17 tests

### services/auth.rs

Authentication service tests (user registration, login).

| Test Function | Description | File |
|---------------|-------------|------|
| `test_register_admin_user` | Test admin user registration | src/services/unit_tests/auth.rs |
| `test_authenticate_user_success` | Test successful authentication | src/services/unit_tests/auth.rs |
| `test_authenticate_user_wrong_password` | Test authentication failure with wrong password | src/services/unit_tests/auth.rs |
| `test_authenticate_user_nonexistent` | Test authentication failure with non-existent user | src/services/unit_tests/auth.rs |
| `test_has_users_empty` | Check user existence on empty DB | src/services/unit_tests/auth.rs |
| `test_has_users_with_user` | Check user existence with users | src/services/unit_tests/auth.rs |
| `test_password_is_hashed` | Verify password is hashed | src/services/unit_tests/auth.rs |
| `test_admin_role_assigned` | Verify admin role assignment | src/services/unit_tests/auth.rs |
| `test_multiple_authentication_attempts` | Test multiple authentication attempts | src/services/unit_tests/auth.rs |
| `test_special_characters_in_credentials` | Test special characters in credentials | src/services/unit_tests/auth.rs |
| `test_unicode_credentials` | Test Unicode in credentials | src/services/unit_tests/auth.rs |
| `test_role_constants_values` | Verify role constant values | src/services/unit_tests/auth.rs |
| `test_role_constants_uniqueness` | Verify role constant uniqueness | src/services/unit_tests/auth.rs |
| `invalid_credentials_maps_to_auth_invalid_credentials_code` | `AuthError::InvalidCredentials` → `ApiError { code: "auth_invalid_credentials" }` (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs |
| `database_error_maps_to_database_code` | `AuthError::DatabaseError` → `ApiError { code: "database" }` (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs |
| `security_error_maps_to_validation_code_with_message` | `AuthError::SecurityError` → `ApiError { code: "validation" }` with message preserved (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs |
| `latent_l25_register_rejects_blank_username` | Setup registration rejects an empty / whitespace-only username (latent-audit L25) | src/services/latent_audit/auth.rs |
| `latent_l25_register_rejects_overlong_username` | Setup registration rejects an over-long username (latent-audit L25) | src/services/latent_audit/auth.rs |
| `latent_l25_register_duplicate_name_maps_to_duplicate_code` | A duplicate username on registration maps to `duplicate_name`, not a raw UNIQUE error (latent-audit L25) | src/services/latent_audit/auth.rs |
| `latent_l26_admin_category_seed_failure_rolls_back_user` | A failed category seed on admin registration removes the admin again so setup can be retried (latent-audit L26) | src/services/latent_audit/auth.rs |
| `latent_l26_admin_none_account_failure_rolls_back_user_and_categories` | A failed NONE-account seed removes the admin and the categories already written (latent-audit L26) | src/services/latent_audit/auth.rs |
| `latent_l26_register_user_seed_failure_rolls_back_user` | A failed seed on general-user registration removes the user again (latent-audit L26) | src/services/latent_audit/auth.rs |
| `latent_scan2_c1_register_does_not_keep_surrounding_whitespace` | Setup never stores a username with surrounding whitespace, and the visible name logs in (latent-audit scan2-C1) | src/services/latent_audit/auth.rs |
| `latent_scan2_c1_register_rejects_surrounding_whitespace` | `register_admin_user` / `register_user` reject a username with leading or trailing whitespace (latent-audit scan2-C1) | src/services/latent_audit/auth.rs |
| `latent_scan2_c1_login_falls_back_to_trimmed_name` | Login with a stray surrounding space falls back to the trimmed name; a name stored with whitespace by an older build still logs in exactly (latent-audit scan2-C1) | src/services/latent_audit/auth.rs |
| `should_report_the_common_database_missing_when_user_files_exist_without_users` | Data files with no users means the common file is missing | src/services/unit_tests/auth.rs |
| `should_not_report_the_common_database_missing_when_users_exist` | With users, the common file is not reported missing | src/services/unit_tests/auth.rs |
| `should_refuse_admin_registration_when_the_common_database_is_missing` | Registering an administrator is refused while the common file is missing | src/services/unit_tests/auth.rs |

**Total**: 28 tests

### services/user_management.rs

User management service tests (CRUD operations).

| Test Function | Description | File |
|---------------|-------------|------|
| `test_register_general_user` | Test general user registration | src/services/unit_tests/user_management.rs |
| `test_update_general_user` | Test general user update | src/services/unit_tests/user_management.rs |
| `test_update_general_user_username_only` | Update username only | src/services/unit_tests/user_management.rs |
| `test_update_general_user_password_only` | Update password only via `_with_password` (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_username_and_password` | Update username + password atomically via `_with_password` (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_admin_user` | Test admin user update | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_username_only` | Update admin username only | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_password_only` | Update admin password only via `_with_password` (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_username_and_password` | Update admin username + password atomically (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_delete_general_user` | Test general user deletion | src/services/unit_tests/user_management.rs |
| `test_cannot_delete_admin_user` | Prevent admin user deletion | src/services/unit_tests/user_management.rs |
| `test_duplicate_username` | Test duplicate username error | src/services/unit_tests/user_management.rs |
| `test_list_users` | Test user list retrieval | src/services/unit_tests/user_management.rs |
| `test_register_general_user_accepts_max_chars_of_multibyte_name` | USERS.NAME length guard counts characters, not bytes: accept MAX_NAME_LEN multibyte (issue #37) | src/services/unit_tests/user_management.rs |
| `test_register_general_user_rejects_over_max_chars_of_multibyte_name` | Reject MAX_NAME_LEN+1 multibyte on registration (issue #37) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_with_password_rejects_wrong_old_password` | Wrong current password → `OldPasswordIncorrect`; hash + username unchanged (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_with_password_rename_only_rejects_wrong_old_password` | Rename-only branch also classifies as `OldPasswordIncorrect` (CodeRabbit on #123) | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_with_password_rejects_wrong_old_password` | Admin-side counterpart: wrong current password → `OldPasswordIncorrect`; hash unchanged (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_rejects_over_max_chars_of_multibyte_name` | Reject MAX_NAME_LEN+1 multibyte on rename (issue #37) | src/services/unit_tests/user_management.rs |
| `should_set_the_new_password_when_an_administrator_resets_a_general_user` | The administrator sets a new password for a general user without their current password; the old one stops working, UPDATE_DT is set (latent-audit L23) | src/services/unit_tests/user_management.rs |
| `should_rename_and_set_the_password_together_when_a_new_username_is_given` | A new user name given with the reset is saved in the same transaction (latent-audit L23) | src/services/unit_tests/user_management.rs |
| `should_keep_the_old_password_when_the_new_username_is_taken` | A taken user name → `DuplicateUsername`, and the password is not changed (latent-audit L23) | src/services/unit_tests/user_management.rs |
| `should_refuse_when_the_target_is_the_administrator` | The reset applies to general users only; the administrator → `InvalidRole`, password unchanged (latent-audit L23) | src/services/unit_tests/user_management.rs |
| `should_record_the_reset_and_keep_the_data_openable_when_an_administrator_resets` | An administrator reset opens the user's key from the copy sealed for the administrator and wraps it with the new password: the new password opens the user's database, and the time (for the user's notice) and a record (who, whose) are kept. Encrypted values no longer stop it | src/services/unit_tests/user_management.rs |
| `should_set_admin_password_when_recovery_code_is_right` | The administrator's recovery code sets a new password. A wrong code or a name that is not the administrator's gives `RecoveryCodeIncorrect`; lower case and surrounding spaces are accepted; the administrator's database and secret key open with the new password, and the use is recorded | src/services/unit_tests/user_management.rs |
| `should_reset_when_an_encrypted_column_exists_but_the_user_has_no_value_in_it` | A NULL value of the user, or a value of another user, in an encrypted field does not block the reset (latent-audit L23) | src/services/unit_tests/user_management.rs |
| `should_map_encrypted_data_present_to_its_own_api_code_when_converted` | `EncryptedDataPresent` maps to the `password_reset_encrypted_data` ApiError code (latent-audit L23) | src/services/unit_tests/user_management.rs |
| `latent_m3_delete_user_removes_categories` | Deleting a general user removes their CATEGORY1/2/3 and *_I18N rows (latent-audit M3) | src/services/latent_audit/user_management.rs |
| `latent_m3_reused_user_id_gets_default_categories` | A new user reusing a deleted USER_ID gets the default categories, not the deleted user's (latent-audit M3) | src/services/latent_audit/user_management.rs |
| `latent_m13_create_rejects_blank_username` | Creating a user with an empty / whitespace-only name is rejected (latent-audit M13) | src/services/latent_audit/user_management.rs |
| `latent_m13_update_rejects_blank_username` | Renaming a user (general / admin, with or without password) to a blank name is rejected (latent-audit M13) | src/services/latent_audit/user_management.rs |
| `latent_scan2_c1_user_management_rejects_surrounding_whitespace` | Registering or renaming a general user with surrounding whitespace is rejected (latent-audit scan2-C1) | src/services/latent_audit/user_management.rs |
| `latent_scan2_c5_delete_last_general_user_is_refused` | Deleting one of two general users is allowed; deleting the last one is refused with `LastGeneralUser` and the row stays (latent-audit scan2-C5) | src/services/latent_audit/user_management.rs |
| `should_record_the_current_admin_name_when_the_admin_renamed_after_login` | The reset record uses the administrator's current name after a rename | src/services/unit_tests/user_management.rs |
| `should_keep_the_reset_notice_when_the_user_saves_the_same_password` | Saving the same password keeps the reset notice | src/services/unit_tests/user_management.rs |

**Total**: 34 tests

### services/encryption.rs

Encryption service tests (field encryption, re-encryption).

| Test Function | Description | File |
|---------------|-------------|------|
| `test_register_encrypted_field` | Test encrypted field registration | src/services/unit_tests/encryption.rs |
| `test_encrypt_decrypt_field` | Test field encryption/decryption | src/services/unit_tests/encryption.rs |
| `test_re_encrypt_user_data` | Test user data re-encryption | src/services/unit_tests/encryption.rs |
| `test_decrypt_with_wrong_password_fails` | Decryption fails with wrong password | src/services/unit_tests/encryption.rs |
| `test_re_encrypt_user_data_preserves_per_row_plaintext` | Multi-row re-encryption keeps each row's own plaintext (Fable-5 #14) | src/services/unit_tests/encryption.rs |
| `test_encrypt_uses_per_user_salt_not_user_id` | Same password/plaintext produces distinct ciphertext across users (Fable-5 #15) | src/services/unit_tests/encryption.rs |
| `test_encrypt_decrypt_salt_survives_service_reconstruction` | Salt is refetched from DB so a new service instance round-trips ciphertext (Fable-5 #15) | src/services/unit_tests/encryption.rs |
| `test_encrypt_errors_when_user_missing` | Missing USERS row errors loudly instead of falling back to user_id salt (Fable-5 #15) | src/services/unit_tests/encryption.rs |
| `test_register_encrypted_field_rejects_ineligible_fields` | Registration rejects USERS, non-per-user tables, non-TEXT/missing columns, views, WITHOUT ROWID tables, tables declaring a ROWID column, and columns already holding plaintext; column names match case-insensitively (latent-audit L27) | src/services/unit_tests/encryption.rs |
| `latent_l27_password_change_survives_plaintext_column_registration` | Password change still succeeds after an attempt to register USERS.NAME (latent-audit L27) | src/services/latent_audit/encryption.rs |
| `latent_l27_password_change_survives_non_text_column_registration` | Password change still succeeds after an attempt to register an INTEGER column (latent-audit L27) | src/services/latent_audit/encryption.rs |
| `should_fail_to_decrypt_when_a_value_is_copied_to_another_row` | A ciphertext copied to another row fails to decrypt (Devin security review, round 3) | src/services/unit_tests/encryption.rs |
| `should_fail_to_decrypt_when_a_value_is_copied_to_another_column` | A ciphertext copied to another column fails to decrypt (Devin security review, round 3) | src/services/unit_tests/encryption.rs |
| `should_decrypt_when_table_and_column_names_differ_only_in_case` | The cell context ignores the case of table and column names | src/services/unit_tests/encryption.rs |

**Total**: 14 tests

### services/account.rs

Account management service tests. Assertions on empty-name and duplicate-code paths migrated to `ApiError { code: "validation" | "duplicate_code" }` when moved off `Result<_, String>` (Fable-5 #23); behaviour is unchanged.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_add_account_rejects_empty_name` | Empty account name returns `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/unit_tests/account.rs |
| `test_add_account_rejects_whitespace_only_name` | Whitespace-only account name returns `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/unit_tests/account.rs |
| `test_update_account_rejects_empty_name` | Empty account name via update returns `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/unit_tests/account.rs |
| `test_update_account_not_found_has_stable_code_and_entity` | Updating a missing account returns `ApiError { code: "not_found", entity: "account" }` (Fable-5 #23) | src/services/unit_tests/account.rs |
| `test_delete_account_not_found_has_stable_code_and_entity` | Deleting a missing account returns `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/unit_tests/account.rs |
| `test_delete_account_rejected_when_referenced_as_from_account` | Delete rejected with `ApiError { code: "in_use" }` when a TRANSACTIONS_HEADER row names the account as FROM (master delete-lock) | src/services/unit_tests/account.rs |
| `test_delete_account_rejected_when_referenced_as_to_account` | Delete rejected with `ApiError { code: "in_use" }` when a TRANSACTIONS_HEADER row names the account as TO (master delete-lock) | src/services/unit_tests/account.rs |
| `test_delete_account_rejected_when_referenced_by_recurring_rule` | Delete rejected with `ApiError { code: "in_use" }` when any RECURRING_RULES row names the account (master delete-lock) | src/services/unit_tests/account.rs |
| `test_delete_account_ignores_other_users_references` | Cross-user references to the same ACCOUNT_CODE do NOT block delete — codes are user-scoped (master delete-lock) | src/services/unit_tests/account.rs |
| `test_delete_account_normalizes_input_before_in_use_check` | Delete input (`"  cash  "`) is uppercased/trimmed before the CHECK_IN_USE query so the guard fires (master delete-lock) | src/services/unit_tests/account.rs |
| `test_get_account_balances_as_of_self_transfer_nets_to_zero` | Stale TRANSFER row with FROM == TO nets to zero on the dashboard instead of inflating the balance (Fable-5 #20) | src/services/unit_tests/account.rs |
| `test_get_accounts_lists_only_own_accounts` | Every user, the admin included, lists only their own accounts (latent-audit M4) | src/services/unit_tests/account.rs |
| `test_get_accounts_include_disabled` | Disabled accounts are listed only with `include_disabled` (latent-audit M7) | src/services/unit_tests/account.rs |
| `test_delete_disabled_account_removes_row` | A disabled account that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/unit_tests/account.rs |
| `test_disable_account_allowed_while_referenced` | An account used by a transaction can be disabled (not deleted) and enabled again (latent-audit M7) | src/services/unit_tests/account.rs |
| `test_account_is_disabled_must_be_zero_or_one` | The disabled flag only accepts 0 or 1, on add and update (latent-audit M7) | src/services/unit_tests/account.rs |
| `test_none_account_cannot_be_changed` | The NONE (unspecified) account cannot be added, edited, disabled or deleted (latent-audit M7) | src/services/unit_tests/account.rs |
| `test_get_account_balances_as_of_keeps_disabled_accounts_with_balance` | A disabled account that still holds money stays on the dashboard, marked `is_disabled` (latent-audit M7) | src/services/unit_tests/account.rs |
| `latent_m4_admin_account_list_excludes_other_users_and_deleted` | The account list served to the admin holds only the admin's own active accounts (latent-audit M4) | src/services/latent_audit/account.rs |
| `test_add_account_accepts_max_chars_code` | A 50-character account code (`MAX_ACCOUNT_CODE_LEN`) is accepted and saved | src/services/unit_tests/account.rs |
| `test_add_account_rejects_over_max_chars_code` | A 51-character account code is rejected with `ApiError { code: "validation" }` naming the limit, and nothing is saved | src/services/unit_tests/account.rs |
| `test_add_account_code_limit_counts_chars_not_bytes` | The code limit counts characters, not bytes: 50 Japanese characters are accepted, 51 are rejected | src/services/unit_tests/account.rs |
| `test_add_account_code_limit_applies_after_trim` | Surrounding spaces are trimmed before the code is counted | src/services/unit_tests/account.rs |
| `test_update_account_keeps_existing_over_limit_code` | An existing code longer than 50 characters (saved before the limit) stays editable through `update_account` | src/services/unit_tests/account.rs |

**Total**: 24 tests

### services/category.rs

Category management service tests (3-tier category CRUD). Internal `CategoryError` variants map to `ApiError { code, message, entity? }` at the Tauri wrapper boundary via `From<CategoryError>` (Fable-5 #23).

| Test Function | Description | File |
|---------------|-------------|------|
| `test_populate_default_categories` | Register default categories | src/services/unit_tests/category.rs |
| `test_get_category1_list` | Get major category list | src/services/unit_tests/category.rs |
| `test_add_category2` | Add medium category | src/services/unit_tests/category.rs |
| `test_add_category2_duplicate_name` | Medium category duplicate name error | src/services/unit_tests/category.rs |
| `test_add_category3` | Add minor category | src/services/unit_tests/category.rs |
| `test_add_category3_duplicate_name` | Minor category duplicate name error | src/services/unit_tests/category.rs |
| `test_move_category2_order` | Change medium category display order | src/services/unit_tests/category.rs |
| `test_move_category3_order` | Change minor category display order | src/services/unit_tests/category.rs |
| `test_update_category2` | Update medium category | src/services/unit_tests/category.rs |
| `test_update_category3` | Update minor category | src/services/unit_tests/category.rs |
| `test_update_category2_duplicate_name` | Medium category duplicate name update error | src/services/unit_tests/category.rs |
| `test_move_category2_boundary` | Medium category boundary value move test | src/services/unit_tests/category.rs |
| `test_get_category_for_edit` | Get category info for editing | src/services/unit_tests/category.rs |
| `test_get_category2_for_edit_returns_not_found_for_missing` | Missing CATEGORY2 edit fetch returns NotFound (Fable-5 #6) | src/services/unit_tests/category.rs |
| `test_get_category3_for_edit_returns_not_found_for_missing` | Missing CATEGORY3 edit fetch returns NotFound (Fable-5 #6) | src/services/unit_tests/category.rs |
| `test_disable_category2_returns_not_found_for_missing` | Missing CATEGORY2 disable returns NotFound (Fable-5 #7) | src/services/unit_tests/category.rs |
| `test_disable_category3_returns_not_found_for_missing` | Missing CATEGORY3 disable returns NotFound (Fable-5 #7) | src/services/unit_tests/category.rs |
| `test_disable_category2_succeeds_with_no_children` | Leaf CATEGORY2 disable succeeds (child sweep tolerates 0 rows) | src/services/unit_tests/category.rs |
| `not_found_maps_to_not_found_code_with_category_entity` | `CategoryError::NotFound` → `ApiError { code: "not_found", entity: "category" }` (Fable-5 #23) | src/services/unit_tests/category.rs |
| `duplicate_name_maps_to_duplicate_name_code_with_category_entity` | `CategoryError::DuplicateName(_)` → `ApiError { code: "duplicate_name", entity: "category" }` (Fable-5 #23) | src/services/unit_tests/category.rs |
| `validation_preserves_message_and_omits_entity` | `CategoryError::Validation(msg)` → `ApiError { code: "validation" }` with message preserved (Fable-5 #23) | src/services/unit_tests/category.rs |
| `database_error_maps_to_database_code` | `CategoryError::DatabaseError(_)` → `ApiError { code: "database" }` (Fable-5 #23) | src/services/unit_tests/auth.rs |
| `test_get_category_tree_groups_children_under_parent` | Regression pin for the 3-flat-queries + HashMap grouping shape: cat1 → cat2 → cat3 parent/child pairing is preserved (PR11, Fable-5 #31) | src/services/unit_tests/category.rs |
| `test_get_category_tree_preserves_display_order` | Confirms that a `move_category2_up` reorder survives the flat-query regrouping (PR11, Fable-5 #31) | src/services/unit_tests/category.rs |
| `test_get_category_tree_all_includes_disabled_flags` | `get_category_tree_all` still includes disabled rows and their `is_disabled` fields; the visible-only `get_category_tree` filters them out (PR11, Fable-5 #31) | src/services/unit_tests/category.rs |
| `latent_m8_enable_category2_restores_cascaded_category3` | Showing a hidden CATEGORY2 again also re-enables the CATEGORY3 rows hiding it disabled (latent-audit M8) | src/services/latent_audit/category.rs |
| `latent_l19_enable_missing_category2_returns_not_found` | Enabling a non-existent CATEGORY2 returns not_found (latent-audit L19, CATEGORY2 enable only) | src/services/latent_audit/category.rs |
| `latent_m8_enable_already_enabled_category2_keeps_hidden_children` | Enabling an already enabled CATEGORY2 is a no-op that keeps a separately hidden CATEGORY3 hidden (latent-audit M8) | src/services/latent_audit/category.rs |
| `latent_scan2_m6_enable_category2_restores_individually_hidden_category3` | Accepted specification: a CATEGORY3 hidden on its own before its CATEGORY2 was hidden comes back when the CATEGORY2 is shown again; documented in the user manual (latent-audit scan2-M6) | src/services/latent_audit/category.rs |
| `latent_l18_update_missing_category2_returns_not_found` | Renaming a non-existent CATEGORY2 returns not_found instead of a silent success (latent-audit L18) | src/services/latent_audit/category.rs |
| `latent_l18_update_missing_category3_returns_not_found` | Renaming a non-existent CATEGORY3 returns not_found (latent-audit L18) | src/services/latent_audit/category.rs |
| `latent_l18_add_category2_is_atomic_on_i18n_failure` | A failed i18n insert leaves no half-created CATEGORY2 (add runs in one transaction) (latent-audit L18) | src/services/latent_audit/category.rs |
| `latent_l19_move_missing_category2_returns_not_found` | Moving a non-existent CATEGORY2 returns not_found, not a raw RowNotFound (latent-audit L19) | src/services/latent_audit/category.rs |
| `latent_l19_move_missing_category3_returns_not_found` | Moving a non-existent CATEGORY3 returns not_found (latent-audit L19) | src/services/latent_audit/category.rs |
| `latent_l19_enable_missing_category3_returns_not_found` | Showing a non-existent CATEGORY3 returns not_found (latent-audit L19) | src/services/latent_audit/category.rs |
| `latent_l20_category3_code_unique_across_category2_parents` | CATEGORY3 codes under C2_E_1 and C2_E_11 no longer collide (code built from the full parent code, unique per user) (latent-audit L20) | src/services/latent_audit/category.rs |
| `latent_l20_add_category2_empty_category1_code_does_not_panic` | An empty CATEGORY1 code is rejected instead of panicking (latent-audit L20) | src/services/latent_audit/category.rs |
| `latent_l20_add_category2_multibyte_category1_code_does_not_panic` | An unknown multibyte CATEGORY1 code is rejected instead of panicking (latent-audit L20) | src/services/latent_audit/category.rs |
| `latent_l20_add_category3_multibyte_category1_code_does_not_panic` | Adding a CATEGORY3 under an unknown multibyte CATEGORY1 is rejected instead of panicking (latent-audit L20) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_move_up_skips_hidden_sibling` | With A, hidden B and C, one "up" click on C moves it above A, skipping the hidden B (latent-audit scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_move_down_skips_hidden_sibling` | With A, hidden B and C, one "down" click on A moves it below C, skipping the hidden B (latent-audit scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_move_down_past_only_hidden_siblings_is_noop` | "Down" on the last visible CATEGORY2 (only hidden rows follow) changes nothing, not even its order number (latent-audit scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_category3_moves_skip_hidden_sibling` | CATEGORY3 "up" and "down" skip a hidden sibling the same way (latent-audit scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m3_detail_list_shows_renamed_category_names` | The transaction detail list shows the CATEGORY1 name and the renamed CATEGORY2 / CATEGORY3 names in the display language (ja and en), and the base names for a language with no i18n row (latent-audit scan2-M3) | src/services/latent_audit/category.rs |
| `latent_scan2_m8_transaction_list_category1_follows_language` | The transaction list shows the CATEGORY1 name of the display language (支出 / Expense), and the base name for a language with no row (latent-audit scan2-M8) | src/services/latent_audit/category.rs |

**Total**: 45 tests

### services/manufacturer.rs

Manufacturer management service tests. Empty/duplicate assertion tests renamed to `_returns_validation_code` / `_returns_duplicate_name_code` when migrated to `ApiError` (Fable-5 #23) — behaviour unchanged, only assertion targets.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_add_manufacturer` | Test manufacturer addition | src/services/unit_tests/manufacturer.rs |
| `test_update_manufacturer` | Test manufacturer update | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer` | An unused manufacturer is removed, not just hidden (latent-audit M7) | src/services/unit_tests/manufacturer.rs |
| `test_delete_disabled_manufacturer_removes_row` | A disabled manufacturer that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/unit_tests/manufacturer.rs |
| `test_disable_manufacturer_allowed_while_referenced` | A manufacturer used by a product can be disabled (not deleted); the product still shows its name (latent-audit M7) | src/services/unit_tests/manufacturer.rs |
| `test_empty_manufacturer_name_returns_validation_code` | Empty manufacturer name returns `ApiError { code: "validation" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_add_duplicate_manufacturer_returns_duplicate_name_code` | Duplicate returns `ApiError { code: "duplicate_name", entity: "manufacturer" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_update_to_duplicate_manufacturer_name_returns_duplicate_name_code` | Update to duplicate returns `ApiError { code: "duplicate_name" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_update_missing_manufacturer_returns_not_found_code` | Updating a missing manufacturer returns `ApiError { code: "not_found", entity: "manufacturer" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_delete_missing_manufacturer_returns_not_found_code` | Deleting a missing manufacturer returns `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_update_same_manufacturer_name` | Same name update (allowed) | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer_rejected_when_referenced_by_product` | Delete rejected with `ApiError { code: "in_use", entity: "manufacturer" }` when any PRODUCTS row names the manufacturer (master delete-lock) | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer_rejected_when_only_disabled_products_reference` | Even IS_DISABLED products count as a reference — the FK link exists and the products screen still surfaces them (master delete-lock) | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer_ignores_other_users_references` | Cross-user products with the same MANUFACTURER_ID do NOT block delete — scoping is by USER_ID (master delete-lock) | src/services/unit_tests/manufacturer.rs |
| `latent_m6_readd_deleted_manufacturer_name_is_not_database_error` | Re-adding a deleted manufacturer name never surfaces a generic database error (latent-audit M6) | src/services/latent_audit/manufacturer.rs |
| `latent_m6_readd_disabled_manufacturer_name_revives_original_row` | Re-adding a disabled manufacturer name reuses the original row, enabled, with the new memo (latent-audit M6) | src/services/latent_audit/manufacturer.rs |
| `latent_m6_rename_onto_disabled_manufacturer_name_is_duplicate_name` | Renaming onto a disabled manufacturer name is rejected with duplicate_name (latent-audit M6) | src/services/latent_audit/manufacturer.rs |

**Total**: 17 tests

### services/product.rs

Product management service tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_add_product_without_manufacturer` | Add product without manufacturer | src/services/unit_tests/product.rs |
| `test_add_product_with_manufacturer` | Add product with manufacturer | src/services/unit_tests/product.rs |
| `test_update_product` | Test product update | src/services/unit_tests/product.rs |
| `test_delete_product` | An unused product is removed, not just hidden (latent-audit M7) | src/services/unit_tests/product.rs |
| `test_delete_disabled_product_removes_row` | A disabled product that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/unit_tests/product.rs |
| `test_disable_product_allowed_while_referenced` | A product named by a transaction detail can be disabled (not deleted) (latent-audit M7) | src/services/unit_tests/product.rs |
| `test_empty_product_name` | Empty product name error | src/services/unit_tests/product.rs |
| `test_manufacturer_deletion_rejected_while_product_references_it` | Manufacturer delete rejected with `ApiError { code: "in_use", entity: "manufacturer" }` while any product still references it — renamed from `test_manufacturer_deletion_sets_product_manufacturer_to_null` when the master delete-lock landed (was: fallback ON DELETE SET NULL) | src/services/unit_tests/product.rs |
| `test_add_product_rejects_foreign_manufacturer_id` | Cross-owner manufacturer_id on add returns "Manufacturer not found" (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_add_product_rejects_nonexistent_manufacturer_id` | Nonexistent manufacturer_id on add returns "Manufacturer not found" (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_update_product_rejects_foreign_manufacturer_id` | Cross-owner manufacturer_id on update returns "Manufacturer not found" (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_product_join_scopes_manufacturer_by_user_id` | PRODUCT_GET_* JOIN must not leak another user's manufacturer name (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_delete_product_rejected_when_referenced_by_transaction_detail` | Delete rejected with `ApiError { code: "in_use", entity: "product" }` when any TRANSACTIONS_DETAIL row (scoped via TRANSACTIONS_HEADER.USER_ID) names the product (master delete-lock) | src/services/unit_tests/product.rs |
| `test_delete_product_ignores_other_users_transaction_details` | Cross-user detail rows do NOT block delete — scoping runs through TRANSACTIONS_HEADER.USER_ID (master delete-lock) | src/services/unit_tests/product.rs |
| `test_search_products_escapes_percent_metacharacter` | Autocomplete search of `"100%ジ"` matches only "果汁100%ジュース", not "果汁100リンゴジュース" — `%` is escaped and paired with `LIKE ? ESCAPE '\'` (Fable-5 #23) | src/services/unit_tests/product.rs |
| `test_search_products_escapes_underscore_metacharacter` | Autocomplete search of `"A_1"` matches only literal "A_1", not "AB1" — `_` is escaped (Fable-5 #23) | src/services/unit_tests/product.rs |
| `latent_m6_readd_deleted_product_name_is_not_database_error` | Re-adding a deleted product name never surfaces a generic database error (latent-audit M6) | src/services/latent_audit/product.rs |
| `latent_m6_readd_disabled_product_name_revives_original_row` | Re-adding a disabled product name reuses the original row (same PRODUCT_ID), enabled, with the new memo (latent-audit M6) | src/services/latent_audit/product.rs |
| `latent_m6_rename_onto_disabled_product_name_is_duplicate_name` | Renaming onto a disabled product name is rejected with duplicate_name (latent-audit M6) | src/services/latent_audit/product.rs |
| `test_search_products_empty_query_lists_products` | An empty (or blank) query lists products, so suggestions can be shown as soon as the item-name field gets focus (replaces the old empty-query-returns-nothing rule) | src/services/unit_tests/product.rs |
| `test_suggest_products_ranks_selected_category_then_used_then_unused` | Suggestions: products used in details of the selected category first, then other used products, both by latest use; never-used products last, by name | src/services/unit_tests/product.rs |
| `test_suggest_products_without_category_ranks_by_recent_use` | Without a category, used products come first by latest use, then never-used products by name | src/services/unit_tests/product.rs |
| `test_suggest_products_category3_must_match_when_given` | With a minor category selected, only uses in that minor category count for the first tier; with only a medium category, any use in it counts | src/services/unit_tests/product.rs |
| `test_suggest_products_uses_the_latest_use_of_each_product` | A product used several times is ranked by its latest use | src/services/unit_tests/product.rs |
| `test_suggest_products_query_filters_and_keeps_the_ranking` | A typed query narrows the suggestions and keeps the same ranking | src/services/unit_tests/product.rs |
| `test_suggest_products_counts_typed_details_with_the_same_name` | A detail typed by hand (no product link) counts as a use of the product whose name it equals exactly; a partial match does not count | src/services/unit_tests/product.rs |
| `test_suggest_products_typed_detail_linked_elsewhere_is_not_counted_twice` | A detail linked to one product is not also counted for another product that has its typed name | src/services/unit_tests/product.rs |
| `test_suggest_products_returns_at_most_20` | At most 20 suggestions are returned | src/services/unit_tests/product.rs |

**Total**: 28 tests

### services/shop.rs

Shop management service tests. Empty/duplicate assertion tests renamed to `_returns_validation_code` / `_returns_duplicate_name_code` when migrated to `ApiError` (Fable-5 #23) — behaviour unchanged, only assertion targets.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_add_shop` | Test shop addition | src/services/unit_tests/shop.rs |
| `test_update_shop` | Test shop update | src/services/unit_tests/shop.rs |
| `test_delete_shop` | An unused shop is removed, not just hidden (latent-audit M7) | src/services/unit_tests/shop.rs |
| `test_delete_disabled_shop_removes_row` | A disabled shop that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/unit_tests/shop.rs |
| `test_shop_is_disabled_must_be_zero_or_one` | The disabled flag only accepts 0 or 1, on add and update (validation error otherwise) (latent-audit M7) | src/services/unit_tests/shop.rs |
| `test_disable_shop_allowed_while_referenced` | A shop named by a transaction can be disabled (not deleted) and enabled again (latent-audit M7) | src/services/unit_tests/shop.rs |
| `test_empty_shop_name_returns_validation_code` | Empty shop name returns `ApiError { code: "validation" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_add_duplicate_shop_returns_duplicate_name_code` | Duplicate returns `ApiError { code: "duplicate_name", entity: "shop" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_update_to_duplicate_shop_name_returns_duplicate_name_code` | Update to duplicate returns `ApiError { code: "duplicate_name" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_update_missing_shop_returns_not_found_code` | Updating a missing shop returns `ApiError { code: "not_found", entity: "shop" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_delete_missing_shop_returns_not_found_code` | Deleting a missing shop returns `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_update_same_shop_name` | Same name update (allowed) | src/services/unit_tests/shop.rs |
| `test_delete_shop_rejected_when_referenced_by_transaction` | Delete rejected with `ApiError { code: "in_use", entity: "shop" }` when any TRANSACTIONS_HEADER row names the shop (master delete-lock) | src/services/unit_tests/shop.rs |
| `test_delete_shop_rejected_when_referenced_by_recurring_rule` | Delete rejected with `ApiError { code: "in_use" }` when any RECURRING_RULES row names the shop (master delete-lock) | src/services/unit_tests/shop.rs |
| `test_delete_shop_ignores_other_users_references` | Cross-user references to the same SHOP_ID do NOT block delete — scoping is by USER_ID (master delete-lock) | src/services/unit_tests/shop.rs |
| `latent_h6_readd_deleted_shop_name_is_not_database_error` | Re-adding a deleted shop name never surfaces a generic database error (latent-audit H6) | src/services/latent_audit/shop.rs |
| `latent_h6_readd_disabled_shop_name_revives_original_row` | Re-adding a disabled shop name revives the original row (same SHOP_ID, new memo) (latent-audit H6) | src/services/latent_audit/shop.rs |
| `latent_h6_rename_onto_disabled_shop_name_is_duplicate_name` | Renaming onto a disabled shop name is rejected with duplicate_name (latent-audit H6) | src/services/latent_audit/shop.rs |
| `latent_h6_insert_unique_violation_maps_to_duplicate_name` | An add_shop INSERT that races past the duplicate pre-check maps the UNIQUE violation to duplicate_name (latent-audit H6) | src/services/latent_audit/shop.rs |

**Total**: 19 tests

### services/transaction.rs

Transaction management service tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_save_transaction_header_with_tax_excluded` | Save tax-excluded transaction header | src/services/unit_tests/transaction.rs |
| `test_save_transaction_header_with_tax_included` | Save tax-included transaction header | src/services/unit_tests/transaction.rs |
| `test_update_transaction_header_tax_type` | Update transaction header tax type | src/services/unit_tests/transaction.rs |
| `test_default_tax_type_is_excluded` | Verify default tax type is excluded | src/services/unit_tests/transaction.rs |
| `test_tax_type_validation_values` | Verify valid tax type values | src/services/unit_tests/transaction.rs |
| `test_get_transactions_end_date_includes_boundary_day` | End-date filter must include same-day timestamps (bare 'YYYY-MM-DD' anchored to 23:59:59) | src/services/unit_tests/transaction.rs |
| `test_get_transactions_keyword_matches_header_and_detail_memo` | Keyword must substring-match memo text on both header and detail rows | src/services/unit_tests/transaction.rs |
| `test_update_detail_memo_does_not_corrupt_shared_header_memo` | Detail memo edit must not clobber header memo sharing MEMO_ID | src/services/unit_tests/transaction.rs |
| `test_delete_detail_preserves_memo_still_referenced_by_header` | Detail delete must keep memo row when header still references it | src/services/unit_tests/transaction.rs |
| `test_update_detail_memo_updates_in_place_when_not_shared` | Solo-referenced memo still updates in place | src/services/unit_tests/transaction.rs |
| `test_delete_detail_removes_orphaned_memo` | Solo-referenced memo is deleted when detail removed | src/services/unit_tests/transaction.rs |
| `test_clear_detail_memo_does_not_delete_memo_still_used_by_header` | Clearing shared detail memo must not delete memo row used by header | src/services/unit_tests/transaction.rs |
| `test_update_detail_memo_does_not_corrupt_recurring_rule_memo` | Detail memo edit must not overwrite memo shared with a recurring rule | src/services/unit_tests/transaction.rs |
| `test_delete_detail_preserves_memo_still_referenced_by_recurring_rule` | Detail delete must keep memo row still referenced by a recurring rule | src/services/unit_tests/transaction.rs |
| `test_clear_detail_memo_succeeds_under_foreign_keys_on` | Clearing a detail memo must not violate the MEMOS foreign key | src/services/unit_tests/transaction.rs |
| `test_add_detail_rejects_foreign_transaction_id` | Adding a detail against another user's transaction_id must return NotFound (Fable-5 #12) | src/services/unit_tests/transaction.rs |
| `test_add_detail_rejects_nonexistent_transaction_id` | Adding a detail against a missing transaction_id must return NotFound (Fable-5 #12) | src/services/unit_tests/transaction.rs |
| `not_found_maps_to_not_found_code_with_transaction_entity` | TransactionError::NotFound maps to ApiError::not_found("transaction") (PR2b) | src/services/unit_tests/transaction.rs |
| `validation_preserves_message_and_omits_entity` | TransactionError::ValidationError maps to ApiError::CODE_VALIDATION with the message preserved (PR2b) | src/services/unit_tests/category.rs |
| `database_error_maps_to_database_code` | TransactionError::DatabaseError maps to ApiError::CODE_DATABASE (PR2b) | src/services/unit_tests/auth.rs |
| `field_needle_message_survives_conversion_for_frontend_routing` | Two field needles (`"Item name must be"` / `"Memo must be"`) survive at the head of the wire message so the frontend `startsWith` routing keeps working (PR2b) | src/services/unit_tests/recurring.rs |
| `test_find_matching_pattern_preserves_user_half_up_when_settings_match` | `HALF_UP + EXCLUDED` stored on a round-cent receipt (500円 × 10% = 550円) survives bulk recalc instead of being silently downgraded to FLOOR (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_find_matching_pattern_preserves_user_ceil_when_settings_match` | Same guarantee for `UP + EXCLUDED` (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_find_matching_pattern_falls_back_to_priority_when_preferred_mismatches` | When the stored settings do not reproduce the total, fall back to the priority-ordered PATTERNS scan (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_find_matching_pattern_returns_none_when_no_pattern_fits` | No combination reproduces the target → `None`, caller overwrites TOTAL_AMOUNT instead of the setting columns (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_save_header_rejects_invalid_tax_included_type` | `save_transaction_header` rejects `tax_included_type` outside `{TAX_INCLUDED, TAX_EXCLUDED}` so a bogus value cannot survive `find_matching_pattern`'s preferred-first check (CodeRabbit on #125) | src/services/unit_tests/transaction.rs |
| `test_update_header_rejects_invalid_tax_included_type` | Same guard on the update entry point (CodeRabbit on #125) | src/services/unit_tests/transaction.rs |
| `test_save_header_rejects_transfer_from_equals_to` | `save_transaction_header` rejects TRANSFER with FROM == TO so a self-transfer cannot inflate the dashboard balance (Fable-5 #20) | src/services/unit_tests/transaction.rs |
| `test_update_header_rejects_transfer_from_equals_to` | Same guard on the update entry point (Fable-5 #20) | src/services/unit_tests/transaction.rs |
| `test_save_header_rejects_missing_account_when_category_needs_it` | `save_transaction_header` refuses an EXPENSE without a FROM account, an INCOME without a TO account and a TRANSFER missing either (`account_required`), so no amount is counted on the hidden NONE account | src/services/unit_tests/transaction.rs |
| `test_update_header_rejects_missing_account_when_category_needs_it` | Same `account_required` check on the update entry point | src/services/unit_tests/transaction.rs |
| `test_update_header_accepts_income_when_only_to_account_is_given` | An INCOME with a TO account and FROM left as NONE is still saved (only the side the category needs is required) | src/services/unit_tests/transaction.rs |
| `test_confirm_scheduled_rejects_missing_account_when_category_needs_it` | Confirming a scheduled header that lacks the account its category needs (saved before the account check) is refused with `account_required`, and the header stays scheduled | src/services/unit_tests/transaction.rs |
| `test_save_header_failure_rolls_back_memo_insert_in_same_tx` | HEADER insert failure inside the tx (via a local `RAISE(FAIL)` trigger) rolls the MEMO insert back too — MEMOS stays empty (Fable-5 #6) | src/services/unit_tests/transaction.rs |
| `test_save_header_dedupes_memo_text_across_multiple_saves` | Two saves with the same memo body land on one MEMOS row and share the MEMO_ID (dedup side effect of the tx-based helper reuse, Fable-5 #6) | src/services/unit_tests/transaction.rs |
| `test_add_detail_dedupes_memo_text_across_multiple_adds` | `add_transaction_detail` reuses the existing MEMOS row when the memo text already exists for the user — no duplicate row, and both details share one MEMO_ID (Fable-5 #7) | src/services/unit_tests/transaction.rs |
| `test_add_detail_reuses_memo_shared_with_header` | An add whose memo text matches the parent header's MEMO_ID reuses that MEMO_ID so the "shared memo" update path is reachable from adds too (Fable-5 #7) | src/services/unit_tests/transaction.rs |
| `test_add_detail_failure_rolls_back_memo_insert_in_same_tx` | An FK failure inside the DETAIL_INSERT (missing `(USER_ID, CATEGORY1_CODE) → CATEGORY1`) rolls the MEMO insert back too — MEMOS stays empty (Fable-5 #7) | src/services/unit_tests/transaction.rs |
| `transfer_same_account_maps_to_stable_wire_code_and_omits_entity` | `TransactionError::TransferSameAccount` maps to `ApiError { code: "transfer_same_account", entity: None }` — pins the wire contract so a future refactor cannot silently downgrade to the generic `validation` fallback (CodeRabbit on #127) | src/services/unit_tests/transaction.rs |
| `latent_h5_included_header_total_sums_amount_including_tax` | Tax-included header total = SUM(AMOUNT_INCLUDING_TAX) (latent-audit H5) | src/services/latent_audit/transaction.rs |
| `latent_h5_compute_recommended_total_honours_included_header` | `compute_recommended_total` honours the header TAX_INCLUDED_TYPE (latent-audit H5) | src/services/latent_audit/transaction.rs |
| `latent_h5_bulk_recalc_keeps_consistent_included_header` | Bulk recalc leaves a consistent tax-included header untouched (latent-audit H5) | src/services/latent_audit/transaction.rs |
| `latent_l1_small_detail_with_zero_tax_is_still_grossed_up` | Small rows whose tax rounds to 0 are still grossed up per rate (latent-audit L1) | src/services/latent_audit/transaction.rs |
| `test_calculate_recommended_total_uses_amount_not_amount_including_tax` | Tax-excluded total grosses up AMOUNT regardless of AMOUNT_INCLUDING_TAX (AMOUNT is always tax-excluded) | src/services/unit_tests/transaction.rs |
| `test_calculate_recommended_total_with_settings_included_derives_missing_rows` | Tax-included total derives NULL / 0-sentinel rows from AMOUNT + TAX_RATE | src/services/unit_tests/transaction.rs |
| `latent_h4_bulk_recalc_keeps_total_without_details` | Bulk recalc leaves a header without details untouched (latent-audit H4) | src/services/latent_audit/transaction.rs |
| `latent_h4_compute_recommended_total_is_none_without_details` | `compute_recommended_total` returns None for a header without details (latent-audit H4) | src/services/latent_audit/transaction.rs |
| `latent_m1_update_header_persists_is_scheduled` | Header update persists the IS_SCHEDULED checkbox (latent-audit M1) | src/services/latent_audit/transaction.rs |
| `latent_m1_update_header_without_flag_keeps_is_scheduled` | Header update with `is_scheduled: None` keeps the stored flag (latent-audit M1) | src/services/latent_audit/transaction.rs |
| `latent_m1_invalid_is_scheduled_is_rejected` | Save and update reject an IS_SCHEDULED value other than 0/1 (latent-audit M1) | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_reverts_tax_settings_changed_by_recalc` | Rollback restores the tax settings the recalc changed, not only TOTAL_AMOUNT (latent-audit M9) | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_keeps_edits_made_after_recalc` | Rollback leaves a header the recalc did not change (and the user edited afterwards) alone (latent-audit M9) | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_keeps_edit_on_a_header_the_recalc_changed` | A header the recalc changed and the user then edited keeps the edit (latent-audit M9) | src/services/latent_audit/transaction.rs |
| `latent_m2_header_category1_change_keeps_details_consistent` | Changing the category1 of a header with details is refused (`Category1HasDetails`); header and details stay consistent (latent-audit M2) | src/services/latent_audit/transaction.rs |
| `latent_m2_header_without_details_can_change_category1` | A header without details can still change its category1 (latent-audit M2) | src/services/latent_audit/transaction.rs |
| `latent_m2_detail_category1_must_match_header` | A detail cannot be added or edited with a category1 other than its header's (latent-audit M2) | src/services/latent_audit/transaction.rs |
| `should_keep_the_change_journal_out_of_plain_files_when_totals_are_recalculated` | The recalculation's change journal is stored in the database (no `.json` file beside the backup) and the rollback still works | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_without_journal_is_rejected` | Rollback of a backup without a change journal is rejected and changes nothing (latent-audit M9) | src/services/latent_audit/transaction.rs |
| `latent_l4_restore_detaches_backup_when_update_fails` | A failed rollback leaves no `recalc_backup` attached (resolved by M9: rollback no longer ATTACHes the backup) (latent-audit L4) | src/services/latent_audit/transaction.rs |
| `latent_m9_back_to_back_recalcs_keep_separate_journals` | Two recalc runs in quick succession get separate backups / journals, so the first stays restorable (latent-audit M9) | src/services/latent_audit/transaction.rs |
| `latent_l2_save_header_rejects_foreign_shop_id` | Saving a header with another user's SHOP_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_update_header_rejects_foreign_shop_id` | Updating a header to another user's SHOP_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_add_detail_rejects_foreign_product_id` | Adding a detail with another user's PRODUCT_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_update_detail_rejects_foreign_product_id` | Updating a detail to another user's PRODUCT_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_header_with_info_does_not_leak_foreign_shop_name` | Header-with-info does not expose another user's shop name (SHOPS JOIN scoped to USER_ID) (latent-audit L2) | src/services/latent_audit/transaction.rs |
| `latent_l8_save_header_rejects_malformed_datetime` | Saving a header with a malformed / impossible datetime is rejected (latent-audit L8) | src/services/latent_audit/transaction.rs |
| `latent_l8_update_header_rejects_malformed_datetime` | Updating a header with a malformed / impossible datetime is rejected (latent-audit L8) | src/services/latent_audit/transaction.rs |
| `latent_l3_failed_detail_update_rolls_back_memo_change` | A detail update that fails rolls back its memo change too (memo handling runs in the same transaction) (latent-audit L3) | src/services/latent_audit/transaction.rs |
| `latent_l3_in_place_memo_update_is_trimmed` | An in-place memo update stores the trimmed text, matching memo dedup (latent-audit L3) | src/services/latent_audit/transaction.rs |
| `should_create_a_whole_refund_into_the_paying_account_when_an_expense_is_cancelled` | Cancelling an expense creates an INCOME refund of the same total into the paying account and links the pair | src/services/unit_tests/transaction_cancellation.rs |
| `should_mark_both_rows_with_their_role_when_the_list_and_the_edit_window_read_a_pair` | The list and the edit window read `cancel_role` (expense / refund) and the partner date | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_transaction_is_not_an_expense` | An income cannot be cancelled (`CancellationNotAllowed`) | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_expense_is_scheduled` | A scheduled expense cannot be cancelled | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_again_when_the_expense_or_its_refund_is_already_in_a_pair` | Neither the cancelled expense nor its refund can be cancelled again | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_refund_date_is_before_the_expense` | A refund date before the expense is refused; the same moment is allowed | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_refund_date_is_malformed` | A malformed refund date is a validation error and links nothing | src/services/unit_tests/transaction_cancellation.rs |
| `should_not_cancel_when_the_expense_belongs_to_another_user` | Another user's expense is not found | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_change_the_amount_category_or_account_when_the_transaction_is_in_a_pair` | Amount, accounts, scheduled flag and category1 of a pair are locked (`CancellationLocked`) | src/services/unit_tests/transaction_cancellation.rs |
| `should_allow_a_memo_or_a_date_that_keeps_the_order_when_the_transaction_is_in_a_pair` | Memo and dates that keep the refund after the expense can still be edited | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_a_date_that_puts_the_refund_before_the_expense_when_either_is_edited` | Editing either date so the refund precedes the expense is refused | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_a_new_total_from_the_details_prompt_when_the_transaction_is_in_a_pair` | The header-total overwrite from the details prompt is refused for a pair | src/services/unit_tests/transaction_cancellation.rs |
| `should_offer_no_recommended_total_when_the_expense_is_in_a_pair` | `compute_recommended_total` returns None for a pair, so no overwrite is offered | src/services/unit_tests/transaction_cancellation.rs |
| `should_undo_the_cancellation_and_keep_the_expense_when_the_refund_is_deleted` | Deleting the refund undoes the cancellation; the expense stays and is editable again | src/services/unit_tests/transaction_cancellation.rs |
| `should_delete_the_refund_too_when_the_cancelled_expense_is_deleted` | Deleting a cancelled expense deletes its refund too | src/services/unit_tests/transaction_cancellation.rs |
| `should_leave_both_totals_when_the_bulk_recalculation_reaches_a_cancelled_pair` | The bulk recalc skips both rows of a pair | src/services/unit_tests/transaction_cancellation.rs |
| `should_return_the_first_detail_name_and_the_count_when_a_transaction_has_details` | The list returns the first detail's item name (DETAIL_ID order) and the detail count | src/services/unit_tests/transaction_list_summary.rs |
| `should_return_no_item_name_and_zero_when_a_transaction_has_no_details` | A transaction without details has no item name and a count of 0 | src/services/unit_tests/transaction_list_summary.rs |
| `should_not_take_another_header_detail_when_two_transactions_have_details` | Each row takes the item name of its own details | src/services/unit_tests/transaction_list_summary.rs |

**Total**: 87 tests

### services/aggregation.rs

Aggregation service tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_detail_query_grosses_up_null_tax_included_row` | NULL AMOUNT_INCLUDING_TAX at TAX_RATE>0 is grossed up, not dropped (Fable-5 #3) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_grosses_up_zero_tax_included_row` | AMOUNT_INCLUDING_TAX=0 (frontend empty-input sentinel) is treated as pre-tax (Fable-5 #3) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_included_header_derives_null_tax_included_row` | Tax-included header + legacy `AMOUNT_INCLUDING_TAX = NULL` row derives the tax-included price from the tax-excluded AMOUNT (supersedes Fable-5 #3 reading; latent-audit H5) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_included_header_derives_zero_tax_included_row` | Same fallback for the `AMOUNT_INCLUDING_TAX = 0` empty-input sentinel under a tax-included header (latent-audit H5) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_matches_header_query_for_included_ledger` | Header-dim vs detail-dim aggregation agree on the same tax-included transaction (Fable-5 #4) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_avg_matches_total_over_count_with_mixed_rates` | avg × count == total holds for a mixed-rate transaction (Fable-5 #4) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_avg_multi_transaction_arithmetic` | avg = total / txn_count over 2 transactions (Fable-5 #4) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_binds_category_filter_no_injection` | End-to-end proof that a category filter's value is bound, not inlined: an `EXPENSE' OR '1'='1` payload returns 0 rows (PR5, Fable-5 #25) | src/services/unit_tests/aggregation.rs |
| `test_category_filter_category2_targets_detail_column` | Category2 filter now targets the existent `td.CATEGORY2_CODE` (detail scope) instead of the non-existent `th.CATEGORY2_CODE` (PR6, Fable-5 #17) | src/services/unit_tests/aggregation.rs |
| `test_category_filter_category3_targets_detail_column` | Category3 filter targets `td.CATEGORY2/3_CODE` (PR6, Fable-5 #17) | src/services/unit_tests/aggregation.rs |
| `test_account_query_applies_category_filter_to_all_union_branches` | Account UNION ALL query now applies the category filter to all 4 branches and binds the value 4x — regression pin for the silent drop (PR6, Fable-5 #18) | src/services/unit_tests/aggregation.rs |
| `test_build_query_shop_uses_empty_string_fallback_no_hardcoded_ja` | Shop grouping returns `COALESCE(s.SHOP_NAME, '')` sentinel, no hardcoded Japanese `'指定なし'` (Fable-5 #22) | src/services/unit_tests/aggregation.rs |
| `test_build_query_product_uses_empty_string_fallback_no_hardcoded_ja` | Product grouping returns `COALESCE(p.PRODUCT_NAME, '')` sentinel, no hardcoded Japanese `'指定なし'` (Fable-5 #22) | src/services/unit_tests/aggregation.rs |
| `test_build_query_account_uses_empty_string_for_none_no_hardcoded_ja` | Account grouping maps `account_code = 'NONE'` to empty string and returns `COALESCE(a.ACCOUNT_NAME, '')` for missing rows — no hardcoded Japanese `'指定なし'` (Fable-5 #22) | src/services/unit_tests/aggregation.rs |
| `latent_h1_category2_null_code_goes_to_unspecified_group` | Category2 grouping with a NULL CATEGORY2_CODE detail succeeds and lands in the unspecified ('') group (latent-audit H1 regression guard) | src/services/latent_audit/aggregation.rs |
| `latent_h1_category3_null_code_goes_to_unspecified_group` | Category3 grouping with NULL CATEGORY2/3 codes succeeds and lands in the unspecified group (latent-audit H1 regression guard) | src/services/latent_audit/aggregation.rs |
| `latent_h1_category3_only_code3_null_does_not_fail` | Category3 grouping with only CATEGORY3_CODE NULL does not fail (latent-audit H1 regression guard) | src/services/latent_audit/aggregation.rs |
| `latent_h5_included_header_category2_uses_amount_including_tax` | Category2 aggregation of a tax-included header uses AMOUNT_INCLUDING_TAX (latent-audit H5) | src/services/latent_audit/aggregation.rs |
| `latent_l11_weekly_week1_covers_jan1_and_matches_iso` | Week 1 covers January 1st and every week number matches ISO 8601 (the frontend's getWeekNumber) (latent-audit L11) | src/services/latent_audit/aggregation.rs |
| `latent_l11_weekly_every_day_of_year_is_covered` | Every day of the year falls in some week 1..=53, for Monday and Sunday starts (latent-audit L11) | src/services/latent_audit/aggregation.rs |
| `latent_l11_week_53_and_sunday_start_follow_iso_weeks` | Week 53 is rejected in a 52-week year; a Sunday-start week begins the day before the ISO week (latent-audit L11) | src/services/latent_audit/aggregation.rs |
| `latent_m10_detailless_header_counted_in_detail_groupings` | A header without details is counted in Category2 / Category3 / Product, so each sums to the Category1 total (latent-audit M10) | src/services/latent_audit/aggregation.rs |
| `latent_m10_detailless_group_key_and_name` | The detail-less group is keyed `<category1>/__NO_DETAILS__` (Product: `__NO_DETAILS__`) and named by `aggregation.no_details` (latent-audit M10) | src/services/latent_audit/aggregation.rs |
| `latent_l9_category2_rounding_drift_is_bounded` | Accepted spec: Category2 groups of one split transaction may differ from Category1 by up to (groups − 1) yen per tax rate (latent-audit L9) | src/services/latent_audit/aggregation.rs |
| `latent_scan2_a6_category2_missing_code_keeps_category1_in_key` | Category2 details with no CATEGORY2_CODE keep their category1 in the group key (`EXPENSE/`, `INCOME/`), so expense and income are not netted into one group (latent-audit scan2-A6) | src/services/latent_audit/aggregation.rs |
| `latent_scan2_a6_category3_missing_code_keeps_category1_in_key` | Same on the Category3 axis: a missing CATEGORY2/3 code keeps the key's category1 prefix (latent-audit scan2-A6) | src/services/latent_audit/aggregation.rs |
| `latent_scan2_a5_weekly_by_date_edge_dates_return_err_not_panic` | `weekly_aggregation_by_date` returns `Err` instead of panicking when the week runs past chrono's date range (`NaiveDate::MAX` with a Monday start, `NaiveDate::MIN` with a Sunday start; reachable by direct invoke with a signed year such as `+262142-12-31`) (latent-audit scan2-A5) | src/services/latent_audit/aggregation.rs |
| `should_drop_the_cancelled_expense_from_its_category_with_count_and_amount_together_when_a_pair_exists` | A cancelled expense leaves its Category2 group with count and amount together (avg = total / count), even when refunded in a later month | src/services/unit_tests/aggregation.rs |
| `should_leave_out_both_the_expense_and_its_refund_when_header_groups_are_summed` | Header-shape groups sum neither the cancelled expense nor its refund | src/services/unit_tests/aggregation.rs |
| `should_keep_the_account_total_and_drop_the_pair_from_the_count_when_grouped_by_account` | Account grouping drops the pair from the count; the paying account's total is unchanged (the pair nets to 0) | src/services/unit_tests/aggregation.rs |

**Total**: 30 tests

### services/period.rs

Monthly / yearly period boundary helpers.

| Test Function | Description | File |
|---------------|-------------|------|
| `latent_l10_monthly_bounds_rejects_out_of_range_year_without_shift` | Monthly bounds return Err (not a panic) for an out-of-range year without holiday shift (latent-audit L10) | src/services/latent_audit/period.rs |
| `latent_l10_monthly_bounds_rejects_out_of_range_year_with_shift` | Monthly bounds return Err (not a panic) for an out-of-range year with holiday shift (latent-audit L10) | src/services/latent_audit/period.rs |
| `latent_l10_period_helpers_return_none_on_out_of_range_year` | The period helpers return None instead of panicking for dates chrono cannot represent (latent-audit L10) | src/services/latent_audit/period.rs |

**Total**: 3 tests

### services/session.rs

Session management service tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_session_state_initialization` | Session state initialization | src/services/unit_tests/session.rs |
| `test_set_and_get_user` | Set and get user info | src/services/unit_tests/session.rs |
| `test_clear_user` | Clear user info | src/services/unit_tests/session.rs |
| `test_set_and_get_source_screen` | Set and get source screen | src/services/unit_tests/session.rs |
| `test_clear_source_screen` | Clear source screen | src/services/unit_tests/session.rs |
| `test_set_and_get_category1_code` | Set and get category1 code | src/services/unit_tests/session.rs |
| `test_clear_category1_code` | Clear category1 code | src/services/unit_tests/session.rs |
| `test_clear_all` | Clear all session info | src/services/unit_tests/session.rs |
| `test_multiple_session_operations` | Multiple session operations | src/services/unit_tests/session.rs |

**Total**: 9 tests

### services/i18n.rs

Internationalization (i18n) service tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_get_resource` | Test resource retrieval | src/services/unit_tests/i18n.rs |
| `test_get_with_params` | Retrieve resource with parameters | src/services/unit_tests/i18n.rs |
| `test_fallback_to_default` | Fallback to default language | src/services/unit_tests/i18n.rs |
| `test_get_by_category` | Retrieve resource by category | src/services/unit_tests/i18n.rs |
| `test_error_messages_exist` | Verify error messages exist | src/services/unit_tests/i18n.rs |
| `test_language_and_font_error_messages_exist` | Verify language/font error messages exist | src/services/unit_tests/i18n.rs |
| `test_validation_messages_exist` | Verify validation messages exist | src/services/unit_tests/i18n.rs |
| `test_all_error_messages_have_both_languages` | Verify all error messages exist in both languages | src/services/unit_tests/i18n.rs |

**Total**: 8 tests

### services/recurring.rs

Recurring transaction rule service tests.

| Test Function | Description | File |
|---------------|-------------|------|
| `test_delete_rule_returns_not_found_for_missing` | Delete of a missing rule returns NotFound instead of empty-commit fake success (Fable-5 #8) | src/services/unit_tests/recurring.rs |
| `not_found_maps_to_not_found_code_with_recurring_rule_entity` | RecurringError::NotFound maps to ApiError::not_found("recurring rule") (PR2a) | src/services/unit_tests/recurring.rs |
| `validation_preserves_message_and_omits_entity` | RecurringError::Validation maps to ApiError::CODE_VALIDATION with the message preserved (PR2a) | src/services/unit_tests/category.rs |
| `database_error_maps_to_database_code` | RecurringError::Database maps to ApiError::CODE_DATABASE (PR2a) | src/services/unit_tests/auth.rs |
| `field_needle_message_survives_conversion_for_frontend_routing` | Four field needles (`"Rule name must be"` etc.) survive at the head of the wire message so the frontend `startsWith` routing keeps working (PR2a) | src/services/unit_tests/recurring.rs |
| `latent_h2_cascade_delete_keeps_confirmed_headers` | Cascade rule delete removes only still-scheduled occurrences; confirmed (IS_SCHEDULED = 0) headers survive, detached (latent-audit H2) | src/services/latent_audit/recurring.rs |
| `latent_m16_transfer_same_account_rejected` | Creating a TRANSFER rule with from == to account is rejected (latent-audit M16) | src/services/latent_audit/recurring.rs |
| `recurring_rule_rejects_missing_account_when_category_needs_it` | Creating a rule whose category needs an account left as NONE (EXPENSE: FROM, INCOME: TO, TRANSFER: both) is refused with `account_required` | src/services/latent_audit/recurring.rs |
| `latent_m16_tax_rounding_type_out_of_range_rejected` | Out-of-range tax rounding type is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs |
| `latent_m16_tax_included_type_out_of_range_rejected` | Out-of-range tax included type is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs |
| `latent_m15_holiday_shift_applies_beyond_seeded_range` | A rule beyond the seeded holiday years is rejected (`PeriodOutOfRange`) instead of silently skipping the holiday shift (latent-audit M15) | src/services/latent_audit/recurring.rs |
| `latent_m18_huge_generation_rejected` | A daily rule ending 9999-12-31 is rejected (`PeriodOutOfRange`) instead of generating millions of rows (latent-audit M18) | src/services/latent_audit/recurring.rs |
| `latent_m15_m18_period_limits_are_inclusive` | The first and last allowed day are accepted; one day outside is rejected (latent-audit M15 / M18) | src/services/latent_audit/recurring.rs |
| `latent_m15_period_limit_follows_seeded_holidays` | With holidays seeded only up to the year before the date-based limit (app left running across New Year), that last year and the last seeded year are rejected, and the year before the last seeded one is allowed (latent-audit M15, scan2-R7) | src/services/latent_audit/recurring.rs |
| `latent_m15_m18_period_limits_service_clamps_to_seeded_years` | `RecurringService::period_limits` (served to the screen by `get_recurring_period_limits` and enforced on create) is the date-based window clamped to the seeded holiday years, ending one year before the last seeded year (latent-audit M15 / M18, scan2-R7) | src/services/latent_audit/recurring.rs |
| `latent_m15_m18_period_limits_follow_seeded_years` | The limits are Jan 1 of (year − 5) .. Dec 31 of (year + 10), the holiday seeding window (latent-audit M15 / M18) | src/services/latent_audit/recurring.rs |
| `latent_m17_total_is_derived_from_the_detail` | A rule's total (and every occurrence's) is derived from its single detail under the header's rounding / tax-included settings (latent-audit M17) | src/services/latent_audit/recurring.rs |
| `latent_l13_daily_rule_rejects_holiday_shift` | A daily rule with a holiday shift is rejected; daily without shift and monthly with shift are accepted (latent-audit L13) | src/services/latent_audit/recurring.rs |
| `latent_m16_detail_amount_out_of_range_rejected` | Out-of-range detail amount is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs |
| `latent_m16_detail_tax_rate_out_of_range_rejected` | Out-of-range detail tax rate is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs |
| `transfer_same_account_maps_to_transfer_same_account_code` | `RecurringError::TransferSameAccount` maps to the `transfer_same_account` wire code (latent-audit M16) | src/services/unit_tests/recurring.rs |
| `latent_l2_recurring_rejects_foreign_shop_and_product` | Recurring rule creation accepts own shop / product and rejects another user's (latent-audit L2) | src/services/latent_audit/recurring.rs |
| `latent_l10_generation_terminates_at_the_end_of_the_date_range` | Monthly / yearly generation near the end of chrono's range terminates instead of looping forever (latent-audit L10) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r1_shifted_date_inside_period_is_kept` | A calendar date just outside the period whose holiday shift lands inside it is generated, at both ends (latent-audit scan2-R1) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r2_daily_anchor_is_checked_against_the_period` | A blank daily anchor falls back to the start date; an anchor after the end date is rejected (latent-audit scan2-R2) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r6_detail_category1_must_match_header` | A recurring rule whose detail category1 differs from the header's (header INCOME, detail EXPENSE) is rejected as a validation error, as for a normal transaction (latent-audit M2) (latent-audit scan2-R6) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r7_next_shift_past_the_last_seeded_year` | With holidays seeded through 2028 only, a month-end rule ending 2028-12-31 with a "next business day" shift is rejected (`PeriodOutOfRange`) instead of landing on 元日 2029-01-01 (latent-audit scan2-R7) | src/services/latent_audit/recurring.rs |
| `err_interval_above_max` | An interval above `MAX_PERIOD_INTERVAL` (999, the form's max) is rejected; the limit itself is accepted (CodeRabbit on #171) | src/services/unit_tests/recurring.rs |
| `shift_beyond_window_is_refused` | A holiday shift beyond the 14-day window (non-business days through the whole window after the period, for Prev) refuses creation; a 13-day shift is still generated (CodeRabbit on #171) | src/services/unit_tests/recurring.rs |

**Total**: 29 tests

### lib.rs

Settings value validation used by the `set_language` / `set_font_size` / `update_user_settings` commands, and who may rename a user without the current password (`update_*_user_info`).

| Test Function | Description | File |
|---------------|-------------|------|
| `should_refuse_when_a_user_renames_themselves_without_a_password` | A user renaming their own account through the rename-only command (no password) is refused | src/commands/unit_tests/user.rs |
| `should_refuse_when_an_administrator_renames_themselves_without_a_password` | The administrator renaming their own account without a password is refused too | src/commands/unit_tests/user.rs |
| `should_allow_when_an_administrator_renames_another_user` | The administrator may rename another user without that user's password | src/commands/unit_tests/user.rs |
| `should_refuse_when_a_general_user_renames_another_user` | A general user may not rename another user | src/commands/unit_tests/user.rs |
| `normalize_language_accepts_names_and_codes` | Accept language names and codes (en/English/ja/日本語/Japanese) | src/commands/unit_tests/settings.rs |
| `normalize_language_rejects_unknown_values` | Reject unknown language values | src/commands/unit_tests/settings.rs |
| `normalize_font_size_accepts_keywords_and_percentages` | Accept size keywords and percentages in 50-200 | src/commands/unit_tests/settings.rs |
| `normalize_font_size_rejects_out_of_range_and_garbage` | Reject out-of-range percentages and invalid strings | src/commands/unit_tests/settings.rs |
| `monthly_bounds_with_shift_rejects_out_of_range_month` | month=0/13/100 short-circuits to Err before reaching `services::period::end_of_month` — prevents the backend thread crash (PR6, Fable-5 #22) | src/commands/unit_tests/period.rs |
| `monthly_bounds_with_shift_accepts_boundary_months` | month=1/12 boundaries still accepted (PR6, Fable-5 #22) | src/commands/unit_tests/period.rs |
| `should_not_allow_every_inline_script_when_the_csp_is_read` | The CSP `script-src` in tauri.conf.json keeps `'self'` and no longer contains `'unsafe-inline'`; Tauri adds the hash of each inline `<script>` (the importmap) when it embeds the pages (latent-audit L32) | src/unit_tests/lib.rs |
| `should_have_no_inline_event_handler_when_the_pages_are_read` | No page in res/*.html has an inline event handler attribute (`onclick=` etc.), which the CSP would block now that `'unsafe-inline'` is gone (latent-audit L32) | src/unit_tests/lib.rs |
| `should_find_an_inline_event_handler_when_any_whitespace_comes_before_it` | The page check finds `on<name>=` after a space, a tab or a newline (case-insensitive) and ignores ordinary text such as "Phone on desk" (latent-audit L32) | src/unit_tests/lib.rs |
| `should_grant_no_core_permission_when_the_main_window_capability_is_read` | capabilities/default.json grants the main window no core permissions (no `core:default`), so injected script cannot call the window / tray / image / menu / path / event APIs (Devin security review #1) | src/unit_tests/lib.rs |
| `should_leave_the_window_alone_when_it_is_maximized_or_fullscreen` | The window fit (run on every page load) does nothing while the window is maximized or fullscreen, so a maximized window no longer drops back to its default size on a screen change | src/commands/unit_tests/window.rs |
| `should_fit_the_window_when_it_is_neither_maximized_nor_fullscreen` | A normal window is still fitted to the monitor | src/commands/unit_tests/window.rs |

**Total**: 16 tests

---

## Test Statistics Summary

| Category | Test Count |
|----------|------------|
| **Common Test Suites** | **23** |
| validation_tests.rs | 10 |
| font_size_tests.rs | 13 |
| **Inline Tests** | **563** |
| validation.rs | 25 |
| security.rs | 14 |
| crypto.rs | 16 |
| db.rs | 23 |
| settings.rs | 18 |
| api_error.rs | 11 |
| sql_queries.rs | 3 |
| services/master_data.rs | 4 |
| services/like_escape.rs | 7 |
| database_key.rs | 13 |
| services/key_store.rs | 8 |
| user_database.rs | 13 |
| legacy_database.rs | 17 |
| services/auth.rs | 28 |
| services/user_management.rs | 34 |
| services/encryption.rs | 14 |
| services/account.rs | 24 |
| services/category.rs | 45 |
| services/manufacturer.rs | 17 |
| services/product.rs | 28 |
| services/shop.rs | 19 |
| services/transaction.rs | 87 |
| services/aggregation.rs | 30 |
| services/period.rs | 3 |
| services/session.rs | 9 |
| services/i18n.rs | 8 |
| services/recurring.rs | 29 |
| lib.rs | 16 |
| **Total** | **586** |

---

## How to Run Tests

### Run all tests

```bash
cargo test
```

### Run specific module

```bash
# Common test suites
cargo test validation_tests::
cargo test font_size_tests::

# Inline tests
cargo test validation::
cargo test security::
cargo test services::auth::
cargo test services::user_management::
```

### Run specific test function

```bash
cargo test test_empty_passwords
cargo test test_register_admin_user
```

### Run with output

```bash
cargo test -- --nocapture
```

### Generate coverage report

```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

---

## Related Documents

- [Frontend Test Index](FRONTEND_TEST_INDEX.md) - Complete list of JavaScript tests
- [Test Overview](TEST_OVERVIEW.md) - Test strategy and execution guide
- [Test Design](TEST_DESIGN.md) - Test architecture and design philosophy
- [Test Results](TEST_RESULTS.md) - Latest test execution results
