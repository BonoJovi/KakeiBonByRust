# Backend Test Index

This document provides a complete index of all backend tests implemented in Rust.

**Last Updated**: 2026-12-16 JST  
**Total Tests**: 530 (delta-tracked; the full authoritative count from `cargo test --lib` is 798, and a follow-up pass will backfill the remaining pre-existing gap)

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

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_empty_passwords` | Reject completely empty and whitespace-only passwords | src/unit_tests/validation_tests.rs | 11 |
| `test_whitespace_only_passwords` | Reject passwords with only spaces, tabs, newlines | src/unit_tests/validation_tests.rs | 21 |
| `test_short_passwords` | Reject passwords shorter than 16 characters | src/unit_tests/validation_tests.rs | 45 |
| `test_password_length_boundaries` | Boundary value test: 15 (reject), 16 (accept), 17 (accept) | src/unit_tests/validation_tests.rs | 62 |
| `test_valid_password_variations` | Accept valid passwords with special chars, Unicode, spaces | src/unit_tests/validation_tests.rs | 84 |
| `test_password_confirmation_logic` | Test password confirmation match/mismatch/case sensitivity | src/unit_tests/validation_tests.rs | 114 |
| `test_full_validation` | Full validation combining password and confirmation | src/unit_tests/validation_tests.rs | 135 |
| `test_validation_error_priority` | Test error priority when multiple errors exist | src/unit_tests/validation_tests.rs | 163 |
| `test_passwords_with_spaces` | Handle passwords with leading/trailing/internal spaces | src/unit_tests/validation_tests.rs | 179 |
| `test_boundary_cases` | Test very long passwords and special strings | src/unit_tests/validation_tests.rs | 194 |

**Total**: 10 tests

### test_helpers.rs

Test helper functions (no test functions, utilities only)

### font_size_tests.rs

Test suite for font size settings functionality.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_font_size_default` | Verify default font size | src/font_size_tests.rs | 39 |
| `test_set_font_size_small` | Test setting Small size | src/font_size_tests.rs | 59 |
| `test_set_font_size_medium` | Test setting Medium size | src/font_size_tests.rs | 74 |
| `test_set_font_size_large` | Test setting Large size | src/font_size_tests.rs | 89 |
| `test_validate_font_size_preset` | Validate preset sizes | src/font_size_tests.rs | 104 |
| `test_validate_font_size_custom_percentage` | Validate custom percentage | src/font_size_tests.rs | 120 |
| `test_invalid_font_size_custom_percentage` | Reject invalid custom percentage | src/font_size_tests.rs | 135 |
| `test_invalid_font_size_string` | Reject invalid strings | src/font_size_tests.rs | 151 |
| `test_font_size_persistence` | Test font size persistence | src/font_size_tests.rs | 167 |
| `test_font_size_custom_percentage_persistence` | Test custom percentage persistence | src/font_size_tests.rs | 185 |
| `test_font_size_boundary_values` | Test boundary values (50%, 200%) | src/font_size_tests.rs | 203 |
| `test_font_size_overwrite` | Test font size overwrite | src/font_size_tests.rs | 228 |
| `test_font_size_constants` | Verify font size constants | src/font_size_tests.rs | 250 |

**Total**: 13 tests

---

## Inline Tests

Tests implemented in `#[cfg(test)]` blocks within each functional module.

### validation.rs

Password validation logic tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_all_password_validations` | Run all password validation tests | src/unit_tests/validation.rs | 12 |
| `test_empty_password` | Reject empty password | src/unit_tests/validation.rs | 22 |
| `test_whitespace_only_password` | Reject whitespace-only password | src/unit_tests/validation.rs | 31 |
| `test_password_too_short` | Reject password that's too short (5 chars) | src/unit_tests/validation.rs | 40 |
| `test_single_character_password` | Reject single character password | src/unit_tests/validation.rs | 49 |
| `test_password_exactly_15_characters` | Reject exactly 15 character password | src/unit_tests/validation.rs | 58 |
| `test_password_exactly_16_characters` | Accept exactly 16 character password | src/unit_tests/validation.rs | 69 |
| `test_password_more_than_16_characters` | Accept 16+ character password | src/unit_tests/validation.rs | 76 |
| `test_password_with_spaces` | Accept password with spaces | src/unit_tests/validation.rs | 83 |
| `test_password_with_special_characters` | Accept password with special characters | src/unit_tests/validation.rs | 90 |
| `test_password_with_unicode` | Accept password with Unicode characters (16 BMP JA chars) | src/unit_tests/validation.rs | 97 |
| `test_multibyte_password_below_min_length_rejected` | Reject 15-char JA password despite byte count >= 16 (Fable-5 #9 regression guard) | src/unit_tests/validation.rs | 110 |
| `test_multibyte_password_at_min_length_accepted` | Accept 16-char JA password at Unicode-scalar boundary | src/unit_tests/validation.rs | 123 |
| `test_very_long_password` | Accept very long password (128 chars) | src/unit_tests/validation.rs | 130 |
| `test_password_confirmation_matching` | Test password confirmation match | src/unit_tests/validation.rs | 136 |
| `test_password_confirmation_not_matching` | Test password confirmation mismatch | src/unit_tests/validation.rs | 145 |
| `test_password_confirmation_case_sensitive` | Test case sensitivity in confirmation | src/unit_tests/validation.rs | 156 |
| `test_full_validation_with_valid_passwords` | Full validation (valid) | src/unit_tests/validation.rs | 163 |
| `test_full_validation_with_empty_password` | Full validation (empty password) | src/unit_tests/validation.rs | 169 |
| `test_full_validation_with_short_password` | Full validation (short password) | src/unit_tests/validation.rs | 176 |
| `test_full_validation_with_non_matching_passwords` | Full validation (mismatch) | src/unit_tests/validation.rs | 187 |
| `test_full_validation_error_priority` | Test error priority | src/unit_tests/validation.rs | 196 |
| `test_password_with_leading_trailing_spaces` | Password with leading/trailing spaces | src/unit_tests/validation.rs | 205 |
| `test_numeric_password` | Numeric-only password | src/unit_tests/validation.rs | 214 |
| `test_password_boundary_cases` | Boundary cases (15, 16, 17 chars) | src/unit_tests/validation.rs | 220 |

**Total**: 25 tests

### security.rs

Security functionality tests (password hashing, encryption key derivation).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_hash_password` | Test password hashing | src/security.rs | 128 |
| `test_verify_password_success` | Test successful password verification | src/security.rs | 137 |
| `test_verify_password_failure` | Test failed password verification | src/security.rs | 146 |
| `test_hash_uniqueness` | Test hash uniqueness (same password, different hash) | src/security.rs | 172 |
| `test_derive_encryption_key` | Test encryption key derivation | src/security.rs | 186 |
| `test_derive_encryption_key_deterministic` | Test key derivation determinism (same input, same key) | src/security.rs | 196 |
| `test_derive_encryption_key_different_passwords` | Generate different keys for different passwords | src/security.rs | 208 |
| `test_derive_encryption_key_different_salts` | Generate different keys for different salts | src/security.rs | 219 |
| `test_derive_encryption_key_short_salt` | Error handling for short salt | src/security.rs | 232 |
| `test_empty_password_hash` | Hash empty password | src/security.rs | 242 |
| `test_long_password` | Hash long password | src/security.rs | 248 |
| `test_unicode_password` | Hash Unicode password | src/security.rs | 256 |
| `test_special_characters_password` | Hash password with special characters | src/security.rs | 264 |
| `should_not_equal_the_stored_hash_when_the_key_uses_the_hash_salt` | A key derived with a stored hash's salt differs from that hash (Devin security review, round 3) | src/unit_tests/security.rs | 153 |

**Total**: 14 tests

### crypto.rs

AES-256-GCM encryption/decryption tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_encrypt_decrypt_basic` | Basic encryption/decryption | src/crypto.rs | 119 |
| `test_encrypt_produces_different_outputs` | Same plaintext produces different ciphertexts | src/crypto.rs | 130 |
| `test_empty_string` | Encrypt empty string | src/crypto.rs | 146 |
| `test_long_string` | Encrypt long string | src/crypto.rs | 157 |
| `test_unicode_text` | Encrypt Unicode string | src/crypto.rs | 168 |
| `test_special_characters` | Encrypt special characters | src/crypto.rs | 179 |
| `test_newlines_and_whitespace` | Encrypt string with newlines and whitespace | src/crypto.rs | 190 |
| `test_different_keys_produce_different_results` | Different keys produce different ciphertexts | src/crypto.rs | 201 |
| `test_wrong_key_fails_decryption` | Decryption fails with wrong key | src/crypto.rs | 215 |
| `test_corrupted_ciphertext` | Decryption fails with corrupted ciphertext | src/crypto.rs | 229 |
| `test_invalid_base64` | Decryption fails with invalid Base64 | src/crypto.rs | 245 |
| `test_too_short_ciphertext` | Decryption fails with too short ciphertext | src/crypto.rs | 254 |
| `test_numeric_strings` | Encrypt numeric strings | src/crypto.rs | 264 |
| `test_json_like_string` | Encrypt JSON-like string | src/crypto.rs | 275 |
| `test_sql_like_string` | Encrypt SQL-like string | src/crypto.rs | 286 |
| `should_fail_to_decrypt_when_the_associated_data_differs` | Decryption fails when the associated data differs (Devin security review, round 3) | src/unit_tests/crypto.rs | 191 |

**Total**: 16 tests

### db.rs

Database initialization and migration tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_wal_mode_enabled` | Verify WAL mode is enabled | src/db.rs | 960 |
| `test_transactions_detail_migration` | Test transactions_detail table migration | src/db.rs | 990 |
| `test_migrate_survives_orphaned_memo_reference` | Migration cope with FK-orphaned MEMO_ID from legacy DBs (Fable-5 #11) | src/db.rs | 1599 |
| `test_migrate_leaves_foreign_keys_on` | PRAGMA foreign_keys is restored to ON on the acquired connection after migration (Fable-5 #11) | src/db.rs | 1704 |
| `migrate_shops_unique_dedupes_and_repoints_references` | End-to-end proof that duplicate SHOPS rows collapse onto the smallest SHOP_ID, TRANSACTIONS_HEADER + RECURRING_RULES references are repointed, the unique index is created, and further duplicate inserts are rejected (PR15, Fable-5 #20) | src/db.rs | 1831 |
| `migrate_shops_unique_is_idempotent` | A second run of a successful migration is a no-op and leaves the data untouched (PR15, Fable-5 #20) | src/db.rs | 1882 |
| `migrate_shops_unique_scopes_per_user` | User A and User B may each own a shop with the same SHOP_NAME — the uniqueness scope is per-user (PR15, Fable-5 #20) | src/db.rs | 1895 |
| `migrate_shops_unique_keeps_active_row_over_soft_deleted_older_id` | When a soft-deleted old shop (smaller SHOP_ID, `IS_DISABLED=1`) coexists with a re-created active shop of the same name (larger SHOP_ID, `IS_DISABLED=0`), the migration keeps the active row as survivor and repoints legacy transaction references onto it (PR15, Devin #118 review) | src/db.rs | 1917 |
| `pool_connections_all_enforce_foreign_keys` | Every connection the pool hands out enforces `PRAGMA foreign_keys = ON`, not just the first one. Pre-fix, only the connection that ran the one-shot `execute()` at startup had FKs enabled; the SHOPS user-cascade migration was toothless on any borrower that got a later connection (CodeRabbit outside-diff on #128) | src/db.rs | 1971 |
| `migrate_shops_user_id_cascade_adds_cascade_fk_and_preserves_rows` | Table recreate swaps the SHOPS.USER_ID FK to `ON DELETE CASCADE` while keeping every SHOP_ID and column value verbatim (Fable-5 #11) | src/db.rs | 2052 |
| `migrate_shops_user_id_cascade_is_idempotent` | Second run of the SHOPS cascade migration finds the CASCADE FK already present and returns early — no DROP/RENAME on already-migrated DBs (Fable-5 #11) | src/db.rs | 2140 |
| `user_delete_cascades_to_shops_after_migration` | End-to-end guarantee: after the cascade migration, deleting a user with SHOPS rows succeeds and takes those rows with it — the pre-fix DELETE aborted with `FOREIGN KEY constraint failed` (Fable-5 #11) | src/db.rs | 2164 |
| `should_migrate_shops_when_an_unrelated_table_already_has_a_dangling_reference` | A foreign-key violation that was already in another table (for example a detail row whose header is gone) no longer fails the SHOPS cascade migration and stops the app from starting; only violations the recreate adds fail it | src/db.rs | 2223 |
| `should_report_only_new_violations_when_some_were_already_there` | The before/after comparison of `PRAGMA foreign_key_check` returns only the violations that appeared after the recreate, nothing when the two lists are equal, and lets one old row cancel only one equal new row | src/db.rs | 2238 |
| `should_update_the_wording_when_the_database_has_an_older_seeded_text` | Startup brings an i18n wording that was fixed in dbaccess.sql up to date in a database that still has the older text, and records UPDATE_DT; before, INSERT OR IGNORE left the old text (latent-audit L33) | src/db.rs | 1299 |
| `should_update_the_wording_when_the_key_is_stored_under_another_resource_id` | The wording is brought up to date even when the existing row has the same key and language under a different RESOURCE_ID (latent-audit L33) | src/db.rs | 1332 |
| `should_keep_the_other_row_when_only_the_resource_id_is_taken` | When the seed's RESOURCE_ID already holds a different key, startup does not fail and that row is kept as it is (latent-audit L33) | src/db.rs | 1356 |
| `should_seed_each_resource_id_and_key_once_when_dbaccess_sql_is_read` | dbaccess.sql seeds every RESOURCE_ID and every RESOURCE_KEY + LANG_CODE only once, so a second row can neither be skipped silently nor overwrite the first (latent-audit L33) | src/db.rs | 1416 |
| `latent_h5_migration_backfills_null_amount_including_tax` | Startup migration backfills NULL AMOUNT_INCLUDING_TAX from AMOUNT + TAX_AMOUNT (latent-audit H5) | src/latent_audit/db.rs | 34 |
| `latent_m3_startup_removes_orphan_user_categories` | Startup cleanup removes category rows of deleted users and keeps live users' (latent-audit M3) | src/latent_audit/db.rs | 106 |
| `latent_m2_startup_repairs_header_category1_mismatch` | Startup sets a header whose category1 disagrees with its details back to the details' category1 and moves its account to that side; mixed-detail and consistent headers are left alone (latent-audit M2) | src/latent_audit/db.rs | 143 |
| `latent_m2_accounts_follow_category1_side` | The account moves to the side the new category1 uses (expense: FROM, income: TO) (latent-audit M2) | src/latent_audit/db.rs | 238 |
| `latent_scan2_r3_2021_holidays_are_correct_and_repaired` | A fresh DB has the real 2021 holidays (07-22, 07-23, 08-08, 08-09, not 07-19 / 08-11 / 10-11), and the startup seeding repairs a DB that an older build seeded with the wrong rows (latent-audit scan2-R3) | src/latent_audit/db.rs | 272 |

**Total**: 23 tests

### settings.rs

Settings management functionality tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_settings_manager_creation` | Test SettingsManager creation | src/settings.rs | 284 |
| `test_get_and_set_string` | Get and set string values | src/settings.rs | 291 |
| `test_get_and_set_int` | Get and set integer values | src/settings.rs | 301 |
| `test_get_and_set_bool` | Get and set boolean values | src/settings.rs | 311 |
| `test_save_and_reload` | Save and reload settings | src/settings.rs | 321 |
| `test_remove_entry` | Remove entry | src/settings.rs | 337 |
| `test_entry_not_found` | Error handling for non-existent entry | src/settings.rs | 349 |
| `test_complex_type` | Save and retrieve complex types (JSON) | src/settings.rs | 362 |
| `test_keys_list` | Retrieve keys list | src/settings.rs | 385 |
| `test_save_leaves_no_tmp_sibling_and_target_is_parseable` | Successful save renames tmp away and leaves target valid (Fable-5 #10) | src/settings.rs | 404 |
| `test_repeated_saves_do_not_accumulate_tmp_files` | Repeated saves keep the filesystem clean (Fable-5 #10) | src/settings.rs | 437 |
| `test_stale_tmp_file_is_not_loaded` | A leftover `.tmp` from a crashed save is inert; real target still loads (Fable-5 #10) | src/settings.rs | 463 |
| `latent_l28_null_settings_file_falls_back_to_defaults` | A `null` settings file falls back to defaults instead of failing startup (latent-audit L28) | src/latent_audit/settings.rs | 45 |
| `latent_l28_array_settings_file_falls_back_to_defaults` | A `[]` settings file falls back to defaults (latent-audit L28) | src/latent_audit/settings.rs | 53 |
| `latent_l28_truncated_settings_file_falls_back_to_defaults` | A truncated JSON settings file falls back to defaults (latent-audit L28) | src/latent_audit/settings.rs | 61 |
| `latent_l28_corrupt_settings_file_is_backed_up_and_replaced_on_save` | The unreadable file is kept as `<name>.corrupt` and the next save writes a valid file (latent-audit L28) | src/latent_audit/settings.rs | 68 |
| `latent_l28_existing_backup_is_kept_and_unbackupable_file_is_not_replaced` | An earlier `.corrupt` backup is never overwritten (next free name is used); with no backup possible the load fails and the original stays untouched (latent-audit L28) | src/latent_audit/settings.rs | 95 |
| `latent_l28_backup_holds_the_content_that_failed_to_parse` | The `.corrupt` backup holds exactly the content that failed to parse, even if the file changed after it was read (latent-audit L28) | src/latent_audit/settings.rs | 128 |

**Total**: 18 tests

### api_error.rs

`ApiError` — structured error type serialised into `{ code, message, entity? }` for the Tauri master-CRUD command wrappers. Introduced by Fable-5 review #23/#D4 so the frontend classifier can key off `err.code` instead of substring-matching English messages.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `duplicate_name_carries_lowercased_entity_and_stable_code` | `ApiError::duplicate_name("Shop")` → `code="duplicate_name"`, `entity="shop"` | src/api_error.rs | 315 |
| `not_found_carries_lowercased_entity_and_stable_code` | `ApiError::not_found("Manufacturer")` → `code="not_found"`, `entity="manufacturer"` | src/api_error.rs | 323 |
| `duplicate_code_carries_lowercased_entity_and_distinct_code` | `ApiError::duplicate_code("Account")` → `code="duplicate_code"` (distinct from `duplicate_name`) | src/api_error.rs | 330 |
| `admin_protected_carries_lowercased_entity_and_stable_code` | `ApiError::admin_protected("User")` → `code="admin_protected"` (for user-management delete guard) | src/api_error.rs | 339 |
| `manufacturer_not_found_has_its_own_code` | `ApiError::manufacturer_not_found()` → `code="manufacturer_not_found"` (distinct from generic `not_found`) | src/api_error.rs | 363 |
| `validation_carries_message_through_and_omits_entity` | `ApiError::validation(msg)` → `code="validation"`, message passed through, no entity | src/api_error.rs | 370 |
| `database_from_sqlx_row_not_found` | `sqlx::Error → ApiError::database` via `From<sqlx::Error>` | src/api_error.rs | 378 |
| `serialises_with_snake_case_code_and_optional_entity` | Serialised JSON has snake_case `code` and populated `entity` field | src/api_error.rs | 386 |
| `serialises_without_entity_key_when_none` | Serialised JSON omits `entity` when None (via `skip_serializing_if`) | src/api_error.rs | 395 |
| `in_use_carries_lowercased_entity_and_stable_code` | `ApiError::in_use("Shop")` → `code="in_use"`, `entity="shop"` (master delete-lock guard) | src/api_error.rs | 347 |
| `last_general_user_has_its_own_code_and_no_entity` | `UserManagementError::LastGeneralUser` → `code="last_general_user"`, no entity (latent-audit scan2-C5) | src/api_error.rs | 355 |

**Total**: 11 tests

### sql_queries.rs

SQL statement definitions. Created/updated timestamps (`ENTRY_DT` / `UPDATE_DT`) are stored in UTC everywhere (`datetime('now')`; `chrono::Utc::now()` on the Rust side).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_sql_queries_store_timestamps_in_utc` | No statement in `sql_queries.rs` writes local time (memos, recurring-generated transactions and table defaults used to) | src/sql_queries.rs | 2915 |
| `test_init_sql_stores_timestamps_in_utc` | `dbaccess.sql` defaults timestamps to UTC, not local time | src/sql_queries.rs | 2924 |
| `test_recurring_rules_insert_sets_entry_dt_explicitly` | `RECURRING_RULES_INSERT` sets `ENTRY_DT` itself, because databases created before this change keep the local-time column default | src/sql_queries.rs | 2933 |

**Total**: 3 tests

### services/master_data.rs

Pure-Rust tests for the shared master-CRUD helpers (`MasterCrudSpec` + `ensure_update_affected_one` + `run_delete_expect_one`) introduced in PR3 (Fable-5 #26).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `ensure_update_affected_one_maps_zero_to_not_found` | `rows_affected == 0` on an UPDATE maps to `ApiError::not_found(entity)` from the spec | src/services/master_data.rs | 279 |
| `ensure_update_affected_one_passes_positive_count` | Positive rows_affected returns Ok (boundary: 1, 42) | src/services/master_data.rs | 286 |
| `reject_if_in_use_maps_positive_flag_to_in_use` | Positive in-use flag maps to `ApiError::in_use(entity)` (master delete-lock guard) | src/services/master_data.rs | 292 |
| `reject_if_in_use_passes_when_flag_is_zero` | Zero in-use flag returns Ok (master delete-lock guard) | src/services/master_data.rs | 299 |

**Total**: 4 tests

### services/like_escape.rs

Pure-function tests for `escape_like_pattern`, the shared LIKE-metacharacter escaper used by every `LIKE ? ESCAPE '\'` search path (Fable-5 review #23 extracted this from a private helper in `transaction.rs` so `product::search_products_by_name` could share the contract).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `plain_text_passes_through_unchanged` | Plain ASCII text is returned verbatim | src/services/like_escape.rs | 34 |
| `percent_is_escaped` | `%` → `\%` | src/services/like_escape.rs | 39 |
| `underscore_is_escaped` | `_` → `\_` | src/services/like_escape.rs | 44 |
| `backslash_is_escaped_first_then_metacharacters` | `\` is escaped before `%` / `_` so escapes are not re-escaped | src/services/like_escape.rs | 49 |
| `multiple_metacharacters_all_escaped` | `50%_off` → `50\%\_off` | src/services/like_escape.rs | 58 |
| `empty_input_yields_empty_output` | Empty input returns empty output | src/services/like_escape.rs | 63 |
| `japanese_text_with_percent_escapes_only_the_metacharacter` | 果汁100%ジュース → 果汁100\%ジュース (the Fable-5 #23 pin scenario) | src/services/like_escape.rs | 68 |

**Total**: 7 tests

### services/auth.rs

Authentication service tests (user registration, login).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_register_admin_user` | Test admin user registration | src/services/unit_tests/auth.rs | 19 |
| `test_authenticate_user_success` | Test successful authentication | src/services/unit_tests/auth.rs | 37 |
| `test_authenticate_user_wrong_password` | Test authentication failure with wrong password | src/services/unit_tests/auth.rs | 57 |
| `test_authenticate_user_nonexistent` | Test authentication failure with non-existent user | src/services/unit_tests/auth.rs | 73 |
| `test_has_users_empty` | Check user existence on empty DB | src/services/unit_tests/auth.rs | 85 |
| `test_has_users_with_user` | Check user existence with users | src/services/unit_tests/auth.rs | 95 |
| `test_password_is_hashed` | Verify password is hashed | src/services/unit_tests/auth.rs | 107 |
| `test_admin_role_assigned` | Verify admin role assignment | src/services/unit_tests/auth.rs | 128 |
| `test_multiple_authentication_attempts` | Test multiple authentication attempts | src/services/unit_tests/auth.rs | 145 |
| `test_special_characters_in_credentials` | Test special characters in credentials | src/services/unit_tests/auth.rs | 160 |
| `test_unicode_credentials` | Test Unicode in credentials | src/services/unit_tests/auth.rs | 175 |
| `test_role_constants_values` | Verify role constant values | src/services/unit_tests/auth.rs | 284 |
| `test_role_constants_uniqueness` | Verify role constant uniqueness | src/services/unit_tests/auth.rs | 292 |
| `invalid_credentials_maps_to_auth_invalid_credentials_code` | `AuthError::InvalidCredentials` → `ApiError { code: "auth_invalid_credentials" }` (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs | 307 |
| `database_error_maps_to_database_code` | `AuthError::DatabaseError` → `ApiError { code: "database" }` (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs | 315 |
| `security_error_maps_to_validation_code_with_message` | `AuthError::SecurityError` → `ApiError { code: "validation" }` with message preserved (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs | 323 |
| `latent_l25_register_rejects_blank_username` | Setup registration rejects an empty / whitespace-only username (latent-audit L25) | src/services/latent_audit/auth.rs | 41 |
| `latent_l25_register_rejects_overlong_username` | Setup registration rejects an over-long username (latent-audit L25) | src/services/latent_audit/auth.rs | 62 |
| `latent_l25_register_duplicate_name_maps_to_duplicate_code` | A duplicate username on registration maps to `duplicate_name`, not a raw UNIQUE error (latent-audit L25) | src/services/latent_audit/auth.rs | 82 |
| `latent_l26_admin_category_seed_failure_rolls_back_user` | A failed category seed on admin registration removes the admin again so setup can be retried (latent-audit L26) | src/services/latent_audit/auth.rs | 120 |
| `latent_l26_admin_none_account_failure_rolls_back_user_and_categories` | A failed NONE-account seed removes the admin and the categories already written (latent-audit L26) | src/services/latent_audit/auth.rs | 148 |
| `latent_l26_register_user_seed_failure_rolls_back_user` | A failed seed on general-user registration removes the user again (latent-audit L26) | src/services/latent_audit/auth.rs | 171 |
| `latent_scan2_c1_register_does_not_keep_surrounding_whitespace` | Setup never stores a username with surrounding whitespace, and the visible name logs in (latent-audit scan2-C1) | src/services/latent_audit/auth.rs | 203 |
| `latent_scan2_c1_register_rejects_surrounding_whitespace` | `register_admin_user` / `register_user` reject a username with leading or trailing whitespace (latent-audit scan2-C1) | src/services/latent_audit/auth.rs | 240 |
| `latent_scan2_c1_login_falls_back_to_trimmed_name` | Login with a stray surrounding space falls back to the trimmed name; a name stored with whitespace by an older build still logs in exactly (latent-audit scan2-C1) | src/services/latent_audit/auth.rs | 261 |

**Total**: 25 tests

### services/user_management.rs

User management service tests (CRUD operations).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_register_general_user` | Test general user registration | src/services/user_management.rs | 619 |
| `test_update_general_user` | Test general user update | src/services/user_management.rs | 636 |
| `test_update_general_user_username_only` | Update username only | src/services/user_management.rs | 664 |
| `test_update_general_user_password_only` | Update password only via `_with_password` (Fable-5 #1/#5) | src/services/user_management.rs | 685 |
| `test_update_general_user_username_and_password` | Update username + password atomically via `_with_password` (Fable-5 #1/#5) | src/services/user_management.rs | 718 |
| `test_update_admin_user` | Test admin user update | src/services/user_management.rs | 751 |
| `test_update_admin_user_username_only` | Update admin username only | src/services/user_management.rs | 767 |
| `test_update_admin_user_password_only` | Update admin password only via `_with_password` (Fable-5 #1/#5) | src/services/user_management.rs | 785 |
| `test_update_admin_user_username_and_password` | Update admin username + password atomically (Fable-5 #1/#5) | src/services/user_management.rs | 815 |
| `test_delete_general_user` | Test general user deletion | src/services/user_management.rs | 845 |
| `test_cannot_delete_admin_user` | Prevent admin user deletion | src/services/user_management.rs | 865 |
| `test_duplicate_username` | Test duplicate username error | src/services/user_management.rs | 876 |
| `test_list_users` | Test user list retrieval | src/services/user_management.rs | 890 |
| `test_register_general_user_accepts_max_chars_of_multibyte_name` | USERS.NAME length guard counts characters, not bytes: accept MAX_NAME_LEN multibyte (issue #37) | src/services/user_management.rs | 906 |
| `test_register_general_user_rejects_over_max_chars_of_multibyte_name` | Reject MAX_NAME_LEN+1 multibyte on registration (issue #37) | src/services/user_management.rs | 917 |
| `test_update_general_user_with_password_rejects_wrong_old_password` | Wrong current password → `OldPasswordIncorrect`; hash + username unchanged (Fable-5 #1/#5) | src/services/user_management.rs | 938 |
| `test_update_general_user_with_password_rename_only_rejects_wrong_old_password` | Rename-only branch also classifies as `OldPasswordIncorrect` (CodeRabbit on #123) | src/services/user_management.rs | 985 |
| `test_update_admin_user_with_password_rejects_wrong_old_password` | Admin-side counterpart: wrong current password → `OldPasswordIncorrect`; hash unchanged (Fable-5 #1/#5) | src/services/user_management.rs | 1012 |
| `test_update_general_user_rejects_over_max_chars_of_multibyte_name` | Reject MAX_NAME_LEN+1 multibyte on rename (issue #37) | src/services/user_management.rs | 1041 |
| `should_set_the_new_password_when_an_administrator_resets_a_general_user` | The administrator sets a new password for a general user without their current password; the old one stops working, UPDATE_DT is set (latent-audit L23) | src/services/user_management.rs | 1085 |
| `should_rename_and_set_the_password_together_when_a_new_username_is_given` | A new user name given with the reset is saved in the same transaction (latent-audit L23) | src/services/user_management.rs | 1102 |
| `should_keep_the_old_password_when_the_new_username_is_taken` | A taken user name → `DuplicateUsername`, and the password is not changed (latent-audit L23) | src/services/user_management.rs | 1118 |
| `should_refuse_when_the_target_is_the_administrator` | The reset applies to general users only; the administrator → `InvalidRole`, password unchanged (latent-audit L23) | src/services/user_management.rs | 1134 |
| `should_refuse_when_the_user_has_encrypted_values` | A user with a value in an active encrypted field → `EncryptedDataPresent`, password unchanged: the value could only be decrypted with the old password (latent-audit L23) | src/services/user_management.rs | 1146 |
| `should_reset_when_an_encrypted_column_exists_but_the_user_has_no_value_in_it` | A NULL value of the user, or a value of another user, in an encrypted field does not block the reset (latent-audit L23) | src/services/user_management.rs | 1165 |
| `should_map_encrypted_data_present_to_its_own_api_code_when_converted` | `EncryptedDataPresent` maps to the `password_reset_encrypted_data` ApiError code (latent-audit L23) | src/services/user_management.rs | 1186 |
| `latent_m3_delete_user_removes_categories` | Deleting a general user removes their CATEGORY1/2/3 and *_I18N rows (latent-audit M3) | src/services/latent_audit/user_management.rs | 64 |
| `latent_m3_reused_user_id_gets_default_categories` | A new user reusing a deleted USER_ID gets the default categories, not the deleted user's (latent-audit M3) | src/services/latent_audit/user_management.rs | 94 |
| `latent_m13_create_rejects_blank_username` | Creating a user with an empty / whitespace-only name is rejected (latent-audit M13) | src/services/latent_audit/user_management.rs | 141 |
| `latent_m13_update_rejects_blank_username` | Renaming a user (general / admin, with or without password) to a blank name is rejected (latent-audit M13) | src/services/latent_audit/user_management.rs | 164 |
| `latent_scan2_c1_user_management_rejects_surrounding_whitespace` | Registering or renaming a general user with surrounding whitespace is rejected (latent-audit scan2-C1) | src/services/latent_audit/user_management.rs | 222 |
| `latent_scan2_c5_delete_last_general_user_is_refused` | Deleting one of two general users is allowed; deleting the last one is refused with `LastGeneralUser` and the row stays (latent-audit scan2-C5) | src/services/latent_audit/user_management.rs | 195 |

**Total**: 32 tests

### services/encryption.rs

Encryption service tests (field encryption, re-encryption).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_register_encrypted_field` | Test encrypted field registration | src/services/encryption.rs | 575 |
| `test_encrypt_decrypt_field` | Test field encryption/decryption | src/services/encryption.rs | 670 |
| `test_re_encrypt_user_data` | Test user data re-encryption | src/services/encryption.rs | 692 |
| `test_decrypt_with_wrong_password_fails` | Decryption fails with wrong password | src/services/encryption.rs | 854 |
| `test_re_encrypt_user_data_preserves_per_row_plaintext` | Multi-row re-encryption keeps each row's own plaintext (Fable-5 #14) | src/services/encryption.rs | 757 |
| `test_encrypt_uses_per_user_salt_not_user_id` | Same password/plaintext produces distinct ciphertext across users (Fable-5 #15) | src/services/encryption.rs | 879 |
| `test_encrypt_decrypt_salt_survives_service_reconstruction` | Salt is refetched from DB so a new service instance round-trips ciphertext (Fable-5 #15) | src/services/encryption.rs | 925 |
| `test_encrypt_errors_when_user_missing` | Missing USERS row errors loudly instead of falling back to user_id salt (Fable-5 #15) | src/services/encryption.rs | 944 |
| `test_register_encrypted_field_rejects_ineligible_fields` | Registration rejects USERS, non-per-user tables, non-TEXT/missing columns, views, WITHOUT ROWID tables, tables declaring a ROWID column, and columns already holding plaintext; column names match case-insensitively (latent-audit L27) | src/services/encryption.rs | 621 |
| `latent_l27_password_change_survives_plaintext_column_registration` | Password change still succeeds after an attempt to register USERS.NAME (latent-audit L27) | src/services/latent_audit/encryption.rs | 47 |
| `latent_l27_password_change_survives_non_text_column_registration` | Password change still succeeds after an attempt to register an INTEGER column (latent-audit L27) | src/services/latent_audit/encryption.rs | 68 |
| `should_fail_to_decrypt_when_a_value_is_copied_to_another_row` | A ciphertext copied to another row fails to decrypt (Devin security review, round 3) | src/services/unit_tests/encryption.rs | 497 |
| `should_fail_to_decrypt_when_a_value_is_copied_to_another_column` | A ciphertext copied to another column fails to decrypt (Devin security review, round 3) | src/services/unit_tests/encryption.rs | 520 |
| `should_decrypt_when_table_and_column_names_differ_only_in_case` | The cell context ignores the case of table and column names | src/services/unit_tests/encryption.rs | 544 |

**Total**: 14 tests

### services/account.rs

Account management service tests. Assertions on empty-name and duplicate-code paths migrated to `ApiError { code: "validation" | "duplicate_code" }` when moved off `Result<_, String>` (Fable-5 #23); behaviour is unchanged.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_add_account_rejects_empty_name` | Empty account name returns `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/account.rs | 832 |
| `test_add_account_rejects_whitespace_only_name` | Whitespace-only account name returns `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/account.rs | 848 |
| `test_update_account_rejects_empty_name` | Empty account name via update returns `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/account.rs | 864 |
| `test_update_account_not_found_has_stable_code_and_entity` | Updating a missing account returns `ApiError { code: "not_found", entity: "account" }` (Fable-5 #23) | src/services/account.rs | 1097 |
| `test_delete_account_not_found_has_stable_code_and_entity` | Deleting a missing account returns `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/account.rs | 1120 |
| `test_delete_account_rejected_when_referenced_as_from_account` | Delete rejected with `ApiError { code: "in_use" }` when a TRANSACTIONS_HEADER row names the account as FROM (master delete-lock) | src/services/account.rs | 1128 |
| `test_delete_account_rejected_when_referenced_as_to_account` | Delete rejected with `ApiError { code: "in_use" }` when a TRANSACTIONS_HEADER row names the account as TO (master delete-lock) | src/services/account.rs | 1148 |
| `test_delete_account_rejected_when_referenced_by_recurring_rule` | Delete rejected with `ApiError { code: "in_use" }` when any RECURRING_RULES row names the account (master delete-lock) | src/services/account.rs | 1165 |
| `test_delete_account_ignores_other_users_references` | Cross-user references to the same ACCOUNT_CODE do NOT block delete — codes are user-scoped (master delete-lock) | src/services/account.rs | 1182 |
| `test_delete_account_normalizes_input_before_in_use_check` | Delete input (`"  cash  "`) is uppercased/trimmed before the CHECK_IN_USE query so the guard fires (master delete-lock) | src/services/account.rs | 1200 |
| `test_get_account_balances_as_of_self_transfer_nets_to_zero` | Stale TRANSFER row with FROM == TO nets to zero on the dashboard instead of inflating the balance (Fable-5 #20) | src/services/account.rs | 1292 |
| `test_get_accounts_lists_only_own_accounts` | Every user, the admin included, lists only their own accounts (latent-audit M4) | src/services/account.rs | 960 |
| `test_get_accounts_include_disabled` | Disabled accounts are listed only with `include_disabled` (latent-audit M7) | src/services/account.rs | 987 |
| `test_delete_disabled_account_removes_row` | A disabled account that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/account.rs | 525 |
| `test_disable_account_allowed_while_referenced` | An account used by a transaction can be disabled (not deleted) and enabled again (latent-audit M7) | src/services/account.rs | 538 |
| `test_account_is_disabled_must_be_zero_or_one` | The disabled flag only accepts 0 or 1, on add and update (latent-audit M7) | src/services/account.rs | 559 |
| `test_none_account_cannot_be_changed` | The NONE (unspecified) account cannot be added, edited, disabled or deleted (latent-audit M7) | src/services/account.rs | 592 |
| `test_get_account_balances_as_of_keeps_disabled_accounts_with_balance` | A disabled account that still holds money stays on the dashboard, marked `is_disabled` (latent-audit M7) | src/services/account.rs | 1335 |
| `latent_m4_admin_account_list_excludes_other_users_and_deleted` | The account list served to the admin holds only the admin's own active accounts (latent-audit M4) | src/services/latent_audit/account.rs | 40 |
| `test_add_account_accepts_max_chars_code` | A 50-character account code (`MAX_ACCOUNT_CODE_LEN`) is accepted and saved | src/services/account.rs | 694 |
| `test_add_account_rejects_over_max_chars_code` | A 51-character account code is rejected with `ApiError { code: "validation" }` naming the limit, and nothing is saved | src/services/account.rs | 704 |
| `test_add_account_code_limit_counts_chars_not_bytes` | The code limit counts characters, not bytes: 50 Japanese characters are accepted, 51 are rejected | src/services/account.rs | 717 |
| `test_add_account_code_limit_applies_after_trim` | Surrounding spaces are trimmed before the code is counted | src/services/account.rs | 731 |
| `test_update_account_keeps_existing_over_limit_code` | An existing code longer than 50 characters (saved before the limit) stays editable through `update_account` | src/services/account.rs | 741 |

**Total**: 24 tests

### services/category.rs

Category management service tests (3-tier category CRUD). Internal `CategoryError` variants map to `ApiError { code, message, entity? }` at the Tauri wrapper boundary via `From<CategoryError>` (Fable-5 #23).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_populate_default_categories` | Register default categories | src/services/category.rs | 1336 |
| `test_get_category1_list` | Get major category list | src/services/category.rs | 1404 |
| `test_add_category2` | Add medium category | src/services/category.rs | 1447 |
| `test_add_category2_duplicate_name` | Medium category duplicate name error | src/services/category.rs | 1483 |
| `test_add_category3` | Add minor category | src/services/category.rs | 1516 |
| `test_add_category3_duplicate_name` | Minor category duplicate name error | src/services/category.rs | 1550 |
| `test_move_category2_order` | Change medium category display order | src/services/category.rs | 1591 |
| `test_move_category3_order` | Change minor category display order | src/services/category.rs | 1675 |
| `test_update_category2` | Update medium category | src/services/category.rs | 1752 |
| `test_update_category3` | Update minor category | src/services/category.rs | 1776 |
| `test_update_category2_duplicate_name` | Medium category duplicate name update error | src/services/category.rs | 1801 |
| `test_move_category2_boundary` | Medium category boundary value move test | src/services/category.rs | 1820 |
| `test_get_category_for_edit` | Get category info for editing | src/services/category.rs | 1872 |
| `test_get_category2_for_edit_returns_not_found_for_missing` | Missing CATEGORY2 edit fetch returns NotFound (Fable-5 #6) | src/services/category.rs | 1906 |
| `test_get_category3_for_edit_returns_not_found_for_missing` | Missing CATEGORY3 edit fetch returns NotFound (Fable-5 #6) | src/services/category.rs | 1917 |
| `test_disable_category2_returns_not_found_for_missing` | Missing CATEGORY2 disable returns NotFound (Fable-5 #7) | src/services/category.rs | 1932 |
| `test_disable_category3_returns_not_found_for_missing` | Missing CATEGORY3 disable returns NotFound (Fable-5 #7) | src/services/category.rs | 1943 |
| `test_disable_category2_succeeds_with_no_children` | Leaf CATEGORY2 disable succeeds (child sweep tolerates 0 rows) | src/services/category.rs | 1959 |
| `not_found_maps_to_not_found_code_with_category_entity` | `CategoryError::NotFound` → `ApiError { code: "not_found", entity: "category" }` (Fable-5 #23) | src/services/category.rs | 2107 |
| `duplicate_name_maps_to_duplicate_name_code_with_category_entity` | `CategoryError::DuplicateName(_)` → `ApiError { code: "duplicate_name", entity: "category" }` (Fable-5 #23) | src/services/category.rs | 2114 |
| `validation_preserves_message_and_omits_entity` | `CategoryError::Validation(msg)` → `ApiError { code: "validation" }` with message preserved (Fable-5 #23) | src/services/category.rs | 2121 |
| `database_error_maps_to_database_code` | `CategoryError::DatabaseError(_)` → `ApiError { code: "database" }` (Fable-5 #23) | src/services/category.rs | 2131 |
| `test_get_category_tree_groups_children_under_parent` | Regression pin for the 3-flat-queries + HashMap grouping shape: cat1 → cat2 → cat3 parent/child pairing is preserved (PR11, Fable-5 #31) | src/services/category.rs | 2144 |
| `test_get_category_tree_preserves_display_order` | Confirms that a `move_category2_up` reorder survives the flat-query regrouping (PR11, Fable-5 #31) | src/services/category.rs | 2199 |
| `test_get_category_tree_all_includes_disabled_flags` | `get_category_tree_all` still includes disabled rows and their `is_disabled` fields; the visible-only `get_category_tree` filters them out (PR11, Fable-5 #31) | src/services/category.rs | 2228 |
| `latent_m8_enable_category2_restores_cascaded_category3` | Showing a hidden CATEGORY2 again also re-enables the CATEGORY3 rows hiding it disabled (latent-audit M8) | src/services/latent_audit/category.rs | 83 |
| `latent_l19_enable_missing_category2_returns_not_found` | Enabling a non-existent CATEGORY2 returns not_found (latent-audit L19, CATEGORY2 enable only) | src/services/latent_audit/category.rs | 266 |
| `latent_m8_enable_already_enabled_category2_keeps_hidden_children` | Enabling an already enabled CATEGORY2 is a no-op that keeps a separately hidden CATEGORY3 hidden (latent-audit M8) | src/services/latent_audit/category.rs | 110 |
| `latent_scan2_m6_enable_category2_restores_individually_hidden_category3` | Accepted specification: a CATEGORY3 hidden on its own before its CATEGORY2 was hidden comes back when the CATEGORY2 is shown again; documented in the user manual (latent-audit scan2-M6) | src/services/latent_audit/category.rs | 136 |
| `latent_l18_update_missing_category2_returns_not_found` | Renaming a non-existent CATEGORY2 returns not_found instead of a silent success (latent-audit L18) | src/services/latent_audit/category.rs | 163 |
| `latent_l18_update_missing_category3_returns_not_found` | Renaming a non-existent CATEGORY3 returns not_found (latent-audit L18) | src/services/latent_audit/category.rs | 176 |
| `latent_l18_add_category2_is_atomic_on_i18n_failure` | A failed i18n insert leaves no half-created CATEGORY2 (add runs in one transaction) (latent-audit L18) | src/services/latent_audit/category.rs | 195 |
| `latent_l19_move_missing_category2_returns_not_found` | Moving a non-existent CATEGORY2 returns not_found, not a raw RowNotFound (latent-audit L19) | src/services/latent_audit/category.rs | 240 |
| `latent_l19_move_missing_category3_returns_not_found` | Moving a non-existent CATEGORY3 returns not_found (latent-audit L19) | src/services/latent_audit/category.rs | 251 |
| `latent_l19_enable_missing_category3_returns_not_found` | Showing a non-existent CATEGORY3 returns not_found (latent-audit L19) | src/services/latent_audit/category.rs | 277 |
| `latent_l20_category3_code_unique_across_category2_parents` | CATEGORY3 codes under C2_E_1 and C2_E_11 no longer collide (code built from the full parent code, unique per user) (latent-audit L20) | src/services/latent_audit/category.rs | 299 |
| `latent_l20_add_category2_empty_category1_code_does_not_panic` | An empty CATEGORY1 code is rejected instead of panicking (latent-audit L20) | src/services/latent_audit/category.rs | 335 |
| `latent_l20_add_category2_multibyte_category1_code_does_not_panic` | An unknown multibyte CATEGORY1 code is rejected instead of panicking (latent-audit L20) | src/services/latent_audit/category.rs | 346 |
| `latent_l20_add_category3_multibyte_category1_code_does_not_panic` | Adding a CATEGORY3 under an unknown multibyte CATEGORY1 is rejected instead of panicking (latent-audit L20) | src/services/latent_audit/category.rs | 356 |
| `latent_scan2_m5_move_up_skips_hidden_sibling` | With A, hidden B and C, one "up" click on C moves it above A, skipping the hidden B (latent-audit scan2-M5) | src/services/latent_audit/category.rs | 390 |
| `latent_scan2_m5_move_down_skips_hidden_sibling` | With A, hidden B and C, one "down" click on A moves it below C, skipping the hidden B (latent-audit scan2-M5) | src/services/latent_audit/category.rs | 413 |
| `latent_scan2_m5_move_down_past_only_hidden_siblings_is_noop` | "Down" on the last visible CATEGORY2 (only hidden rows follow) changes nothing, not even its order number (latent-audit scan2-M5) | src/services/latent_audit/category.rs | 434 |
| `latent_scan2_m5_category3_moves_skip_hidden_sibling` | CATEGORY3 "up" and "down" skip a hidden sibling the same way (latent-audit scan2-M5) | src/services/latent_audit/category.rs | 474 |
| `latent_scan2_m3_detail_list_shows_renamed_category_names` | The transaction detail list shows the CATEGORY1 name and the renamed CATEGORY2 / CATEGORY3 names in the display language (ja and en), and the base names for a language with no i18n row (latent-audit scan2-M3) | src/services/latent_audit/category.rs | 572 |
| `latent_scan2_m8_transaction_list_category1_follows_language` | The transaction list shows the CATEGORY1 name of the display language (支出 / Expense), and the base name for a language with no row (latent-audit scan2-M8) | src/services/latent_audit/category.rs | 678 |

**Total**: 45 tests

### services/manufacturer.rs

Manufacturer management service tests. Empty/duplicate assertion tests renamed to `_returns_validation_code` / `_returns_duplicate_name_code` when migrated to `ApiError` (Fable-5 #23) — behaviour unchanged, only assertion targets.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_add_manufacturer` | Test manufacturer addition | src/services/manufacturer.rs | 236 |
| `test_update_manufacturer` | Test manufacturer update | src/services/manufacturer.rs | 254 |
| `test_delete_manufacturer` | An unused manufacturer is removed, not just hidden (latent-audit M7) | src/services/manufacturer.rs | 285 |
| `test_delete_disabled_manufacturer_removes_row` | A disabled manufacturer that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/manufacturer.rs | 311 |
| `test_disable_manufacturer_allowed_while_referenced` | A manufacturer used by a product can be disabled (not deleted); the product still shows its name (latent-audit M7) | src/services/manufacturer.rs | 331 |
| `test_empty_manufacturer_name_returns_validation_code` | Empty manufacturer name returns `ApiError { code: "validation" }` (Fable-5 #23) | src/services/manufacturer.rs | 369 |
| `test_add_duplicate_manufacturer_returns_duplicate_name_code` | Duplicate returns `ApiError { code: "duplicate_name", entity: "manufacturer" }` (Fable-5 #23) | src/services/manufacturer.rs | 384 |
| `test_update_to_duplicate_manufacturer_name_returns_duplicate_name_code` | Update to duplicate returns `ApiError { code: "duplicate_name" }` (Fable-5 #23) | src/services/manufacturer.rs | 406 |
| `test_update_missing_manufacturer_returns_not_found_code` | Updating a missing manufacturer returns `ApiError { code: "not_found", entity: "manufacturer" }` (Fable-5 #23) | src/services/manufacturer.rs | 437 |
| `test_delete_missing_manufacturer_returns_not_found_code` | Deleting a missing manufacturer returns `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/manufacturer.rs | 452 |
| `test_update_same_manufacturer_name` | Same name update (allowed) | src/services/manufacturer.rs | 540 |
| `test_delete_manufacturer_rejected_when_referenced_by_product` | Delete rejected with `ApiError { code: "in_use", entity: "manufacturer" }` when any PRODUCTS row names the manufacturer (master delete-lock) | src/services/manufacturer.rs | 459 |
| `test_delete_manufacturer_rejected_when_only_disabled_products_reference` | Even IS_DISABLED products count as a reference — the FK link exists and the products screen still surfaces them (master delete-lock) | src/services/manufacturer.rs | 487 |
| `test_delete_manufacturer_ignores_other_users_references` | Cross-user products with the same MANUFACTURER_ID do NOT block delete — scoping is by USER_ID (master delete-lock) | src/services/manufacturer.rs | 514 |
| `latent_m6_readd_deleted_manufacturer_name_is_not_database_error` | Re-adding a deleted manufacturer name never surfaces a generic database error (latent-audit M6) | src/services/latent_audit/manufacturer.rs | 26 |
| `latent_m6_readd_disabled_manufacturer_name_revives_original_row` | Re-adding a disabled manufacturer name reuses the original row, enabled, with the new memo (latent-audit M6) | src/services/latent_audit/manufacturer.rs | 108 |
| `latent_m6_rename_onto_disabled_manufacturer_name_is_duplicate_name` | Renaming onto a disabled manufacturer name is rejected with duplicate_name (latent-audit M6) | src/services/latent_audit/manufacturer.rs | 131 |

**Total**: 17 tests

### services/product.rs

Product management service tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_add_product_without_manufacturer` | Add product without manufacturer | src/services/product.rs | 348 |
| `test_add_product_with_manufacturer` | Add product with manufacturer | src/services/product.rs | 368 |
| `test_update_product` | Test product update | src/services/product.rs | 401 |
| `test_delete_product` | An unused product is removed, not just hidden (latent-audit M7) | src/services/product.rs | 434 |
| `test_delete_disabled_product_removes_row` | A disabled product that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/product.rs | 461 |
| `test_disable_product_allowed_while_referenced` | A product named by a transaction detail can be disabled (not deleted) (latent-audit M7) | src/services/product.rs | 482 |
| `test_empty_product_name` | Empty product name error | src/services/product.rs | 524 |
| `test_manufacturer_deletion_rejected_while_product_references_it` | Manufacturer delete rejected with `ApiError { code: "in_use", entity: "manufacturer" }` while any product still references it — renamed from `test_manufacturer_deletion_sets_product_manufacturer_to_null` when the master delete-lock landed (was: fallback ON DELETE SET NULL) | src/services/product.rs | 634 |
| `test_add_product_rejects_foreign_manufacturer_id` | Cross-owner manufacturer_id on add returns "Manufacturer not found" (Fable-5 #13) | src/services/product.rs | 1158 |
| `test_add_product_rejects_nonexistent_manufacturer_id` | Nonexistent manufacturer_id on add returns "Manufacturer not found" (Fable-5 #13) | src/services/product.rs | 1209 |
| `test_update_product_rejects_foreign_manufacturer_id` | Cross-owner manufacturer_id on update returns "Manufacturer not found" (Fable-5 #13) | src/services/product.rs | 1234 |
| `test_product_join_scopes_manufacturer_by_user_id` | PRODUCT_GET_* JOIN must not leak another user's manufacturer name (Fable-5 #13) | src/services/product.rs | 1313 |
| `test_delete_product_rejected_when_referenced_by_transaction_detail` | Delete rejected with `ApiError { code: "in_use", entity: "product" }` when any TRANSACTIONS_DETAIL row (scoped via TRANSACTIONS_HEADER.USER_ID) names the product (master delete-lock) | src/services/product.rs | 566 |
| `test_delete_product_ignores_other_users_transaction_details` | Cross-user detail rows do NOT block delete — scoping runs through TRANSACTIONS_HEADER.USER_ID (master delete-lock) | src/services/product.rs | 603 |
| `test_search_products_escapes_percent_metacharacter` | Autocomplete search of `"100%ジ"` matches only "果汁100%ジュース", not "果汁100リンゴジュース" — `%` is escaped and paired with `LIKE ? ESCAPE '\'` (Fable-5 #23) | src/services/product.rs | 896 |
| `test_search_products_escapes_underscore_metacharacter` | Autocomplete search of `"A_1"` matches only literal "A_1", not "AB1" — `_` is escaped (Fable-5 #23) | src/services/product.rs | 923 |
| `latent_m6_readd_deleted_product_name_is_not_database_error` | Re-adding a deleted product name never surfaces a generic database error (latent-audit M6) | src/services/latent_audit/product.rs | 27 |
| `latent_m6_readd_disabled_product_name_revives_original_row` | Re-adding a disabled product name reuses the original row (same PRODUCT_ID), enabled, with the new memo (latent-audit M6) | src/services/latent_audit/product.rs | 113 |
| `latent_m6_rename_onto_disabled_product_name_is_duplicate_name` | Renaming onto a disabled product name is rejected with duplicate_name (latent-audit M6) | src/services/latent_audit/product.rs | 136 |
| `test_search_products_empty_query_lists_products` | An empty (or blank) query lists products, so suggestions can be shown as soon as the item-name field gets focus (replaces the old empty-query-returns-nothing rule) | src/services/product.rs | 847 |
| `test_suggest_products_ranks_selected_category_then_used_then_unused` | Suggestions: products used in details of the selected category first, then other used products, both by latest use; never-used products last, by name | src/services/product.rs | 1029 |
| `test_suggest_products_without_category_ranks_by_recent_use` | Without a category, used products come first by latest use, then never-used products by name | src/services/product.rs | 1040 |
| `test_suggest_products_category3_must_match_when_given` | With a minor category selected, only uses in that minor category count for the first tier; with only a medium category, any use in it counts | src/services/product.rs | 1049 |
| `test_suggest_products_uses_the_latest_use_of_each_product` | A product used several times is ranked by its latest use | src/services/product.rs | 1070 |
| `test_suggest_products_query_filters_and_keeps_the_ranking` | A typed query narrows the suggestions and keeps the same ranking | src/services/product.rs | 1083 |
| `test_suggest_products_counts_typed_details_with_the_same_name` | A detail typed by hand (no product link) counts as a use of the product whose name it equals exactly; a partial match does not count | src/services/product.rs | 1095 |
| `test_suggest_products_typed_detail_linked_elsewhere_is_not_counted_twice` | A detail linked to one product is not also counted for another product that has its typed name | src/services/product.rs | 1113 |
| `test_suggest_products_returns_at_most_20` | At most 20 suggestions are returned | src/services/product.rs | 1125 |

**Total**: 28 tests

### services/shop.rs

Shop management service tests. Empty/duplicate assertion tests renamed to `_returns_validation_code` / `_returns_duplicate_name_code` when migrated to `ApiError` (Fable-5 #23) — behaviour unchanged, only assertion targets.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_add_shop` | Test shop addition | src/services/shop.rs | 249 |
| `test_update_shop` | Test shop update | src/services/shop.rs | 267 |
| `test_delete_shop` | An unused shop is removed, not just hidden (latent-audit M7) | src/services/shop.rs | 296 |
| `test_delete_disabled_shop_removes_row` | A disabled shop that nothing uses can still be deleted, removing the row (latent-audit M7) | src/services/shop.rs | 320 |
| `test_shop_is_disabled_must_be_zero_or_one` | The disabled flag only accepts 0 or 1, on add and update (validation error otherwise) (latent-audit M7) | src/services/shop.rs | 340 |
| `test_disable_shop_allowed_while_referenced` | A shop named by a transaction can be disabled (not deleted) and enabled again (latent-audit M7) | src/services/shop.rs | 376 |
| `test_empty_shop_name_returns_validation_code` | Empty shop name returns `ApiError { code: "validation" }` (Fable-5 #23) | src/services/shop.rs | 411 |
| `test_add_duplicate_shop_returns_duplicate_name_code` | Duplicate returns `ApiError { code: "duplicate_name", entity: "shop" }` (Fable-5 #23) | src/services/shop.rs | 426 |
| `test_update_to_duplicate_shop_name_returns_duplicate_name_code` | Update to duplicate returns `ApiError { code: "duplicate_name" }` (Fable-5 #23) | src/services/shop.rs | 447 |
| `test_update_missing_shop_returns_not_found_code` | Updating a missing shop returns `ApiError { code: "not_found", entity: "shop" }` (Fable-5 #23) | src/services/shop.rs | 478 |
| `test_delete_missing_shop_returns_not_found_code` | Deleting a missing shop returns `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/shop.rs | 493 |
| `test_update_same_shop_name` | Same name update (allowed) | src/services/shop.rs | 574 |
| `test_delete_shop_rejected_when_referenced_by_transaction` | Delete rejected with `ApiError { code: "in_use", entity: "shop" }` when any TRANSACTIONS_HEADER row names the shop (master delete-lock) | src/services/shop.rs | 500 |
| `test_delete_shop_rejected_when_referenced_by_recurring_rule` | Delete rejected with `ApiError { code: "in_use" }` when any RECURRING_RULES row names the shop (master delete-lock) | src/services/shop.rs | 527 |
| `test_delete_shop_ignores_other_users_references` | Cross-user references to the same SHOP_ID do NOT block delete — scoping is by USER_ID (master delete-lock) | src/services/shop.rs | 550 |
| `latent_h6_readd_deleted_shop_name_is_not_database_error` | Re-adding a deleted shop name never surfaces a generic database error (latent-audit H6) | src/services/latent_audit/shop.rs | 24 |
| `latent_h6_readd_disabled_shop_name_revives_original_row` | Re-adding a disabled shop name revives the original row (same SHOP_ID, new memo) (latent-audit H6) | src/services/latent_audit/shop.rs | 82 |
| `latent_h6_rename_onto_disabled_shop_name_is_duplicate_name` | Renaming onto a disabled shop name is rejected with duplicate_name (latent-audit H6) | src/services/latent_audit/shop.rs | 113 |
| `latent_h6_insert_unique_violation_maps_to_duplicate_name` | An add_shop INSERT that races past the duplicate pre-check maps the UNIQUE violation to duplicate_name (latent-audit H6) | src/services/latent_audit/shop.rs | 142 |

**Total**: 19 tests

### services/transaction.rs

Transaction management service tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_save_transaction_header_with_tax_excluded` | Save tax-excluded transaction header | src/services/transaction.rs | 2485 |
| `test_save_transaction_header_with_tax_included` | Save tax-included transaction header | src/services/transaction.rs | 2518 |
| `test_update_transaction_header_tax_type` | Update transaction header tax type | src/services/transaction.rs | 2550 |
| `test_default_tax_type_is_excluded` | Verify default tax type is excluded | src/services/transaction.rs | 2594 |
| `test_tax_type_validation_values` | Verify valid tax type values | src/services/transaction.rs | 2619 |
| `test_get_transactions_end_date_includes_boundary_day` | End-date filter must include same-day timestamps (bare 'YYYY-MM-DD' anchored to 23:59:59) | src/services/transaction.rs | 4124 |
| `test_get_transactions_keyword_matches_header_and_detail_memo` | Keyword must substring-match memo text on both header and detail rows | src/services/transaction.rs | 4198 |
| `test_update_detail_memo_does_not_corrupt_shared_header_memo` | Detail memo edit must not clobber header memo sharing MEMO_ID | src/services/transaction.rs | 4576 |
| `test_delete_detail_preserves_memo_still_referenced_by_header` | Detail delete must keep memo row when header still references it | src/services/transaction.rs | 4610 |
| `test_update_detail_memo_updates_in_place_when_not_shared` | Solo-referenced memo still updates in place | src/services/transaction.rs | 4636 |
| `test_delete_detail_removes_orphaned_memo` | Solo-referenced memo is deleted when detail removed | src/services/transaction.rs | 4666 |
| `test_clear_detail_memo_does_not_delete_memo_still_used_by_header` | Clearing shared detail memo must not delete memo row used by header | src/services/transaction.rs | 4698 |
| `test_update_detail_memo_does_not_corrupt_recurring_rule_memo` | Detail memo edit must not overwrite memo shared with a recurring rule | src/services/transaction.rs | 4752 |
| `test_delete_detail_preserves_memo_still_referenced_by_recurring_rule` | Detail delete must keep memo row still referenced by a recurring rule | src/services/transaction.rs | 4797 |
| `test_clear_detail_memo_succeeds_under_foreign_keys_on` | Clearing a detail memo must not violate the MEMOS foreign key | src/services/transaction.rs | 4835 |
| `test_add_detail_rejects_foreign_transaction_id` | Adding a detail against another user's transaction_id must return NotFound (Fable-5 #12) | src/services/transaction.rs | 4874 |
| `test_add_detail_rejects_nonexistent_transaction_id` | Adding a detail against a missing transaction_id must return NotFound (Fable-5 #12) | src/services/transaction.rs | 4907 |
| `not_found_maps_to_not_found_code_with_transaction_entity` | TransactionError::NotFound maps to ApiError::not_found("transaction") (PR2b) | src/services/transaction.rs | 5090 |
| `validation_preserves_message_and_omits_entity` | TransactionError::ValidationError maps to ApiError::CODE_VALIDATION with the message preserved (PR2b) | src/services/transaction.rs | 5097 |
| `database_error_maps_to_database_code` | TransactionError::DatabaseError maps to ApiError::CODE_DATABASE (PR2b) | src/services/transaction.rs | 5108 |
| `field_needle_message_survives_conversion_for_frontend_routing` | Two field needles (`"Item name must be"` / `"Memo must be"`) survive at the head of the wire message so the frontend `startsWith` routing keeps working (PR2b) | src/services/transaction.rs | 5129 |
| `test_find_matching_pattern_preserves_user_half_up_when_settings_match` | `HALF_UP + EXCLUDED` stored on a round-cent receipt (500円 × 10% = 550円) survives bulk recalc instead of being silently downgraded to FLOOR (Fable-5 #2) | src/services/transaction.rs | 2234 |
| `test_find_matching_pattern_preserves_user_ceil_when_settings_match` | Same guarantee for `UP + EXCLUDED` (Fable-5 #2) | src/services/transaction.rs | 2251 |
| `test_find_matching_pattern_falls_back_to_priority_when_preferred_mismatches` | When the stored settings do not reproduce the total, fall back to the priority-ordered PATTERNS scan (Fable-5 #2) | src/services/transaction.rs | 2268 |
| `test_find_matching_pattern_returns_none_when_no_pattern_fits` | No combination reproduces the target → `None`, caller overwrites TOTAL_AMOUNT instead of the setting columns (Fable-5 #2) | src/services/transaction.rs | 2294 |
| `test_save_header_rejects_invalid_tax_included_type` | `save_transaction_header` rejects `tax_included_type` outside `{TAX_INCLUDED, TAX_EXCLUDED}` so a bogus value cannot survive `find_matching_pattern`'s preferred-first check (CodeRabbit on #125) | src/services/transaction.rs | 3573 |
| `test_update_header_rejects_invalid_tax_included_type` | Same guard on the update entry point (CodeRabbit on #125) | src/services/transaction.rs | 3600 |
| `test_save_header_rejects_transfer_from_equals_to` | `save_transaction_header` rejects TRANSFER with FROM == TO so a self-transfer cannot inflate the dashboard balance (Fable-5 #20) | src/services/transaction.rs | 3631 |
| `test_update_header_rejects_transfer_from_equals_to` | Same guard on the update entry point (Fable-5 #20) | src/services/transaction.rs | 3659 |
| `test_save_header_rejects_missing_account_when_category_needs_it` | `save_transaction_header` refuses an EXPENSE without a FROM account, an INCOME without a TO account and a TRANSFER missing either (`account_required`), so no amount is counted on the hidden NONE account | src/services/transaction.rs | 3704 |
| `test_update_header_rejects_missing_account_when_category_needs_it` | Same `account_required` check on the update entry point | src/services/transaction.rs | 3728 |
| `test_update_header_accepts_income_when_only_to_account_is_given` | An INCOME with a TO account and FROM left as NONE is still saved (only the side the category needs is required) | src/services/transaction.rs | 3752 |
| `test_confirm_scheduled_rejects_missing_account_when_category_needs_it` | Confirming a scheduled header that lacks the account its category needs (saved before the account check) is refused with `account_required`, and the header stays scheduled | src/services/transaction.rs | 3966 |
| `test_save_header_failure_rolls_back_memo_insert_in_same_tx` | HEADER insert failure inside the tx (via a local `RAISE(FAIL)` trigger) rolls the MEMO insert back too — MEMOS stays empty (Fable-5 #6) | src/services/transaction.rs | 3774 |
| `test_save_header_dedupes_memo_text_across_multiple_saves` | Two saves with the same memo body land on one MEMOS row and share the MEMO_ID (dedup side effect of the tx-based helper reuse, Fable-5 #6) | src/services/transaction.rs | 3838 |
| `test_add_detail_dedupes_memo_text_across_multiple_adds` | `add_transaction_detail` reuses the existing MEMOS row when the memo text already exists for the user — no duplicate row, and both details share one MEMO_ID (Fable-5 #7) | src/services/transaction.rs | 4932 |
| `test_add_detail_reuses_memo_shared_with_header` | An add whose memo text matches the parent header's MEMO_ID reuses that MEMO_ID so the "shared memo" update path is reachable from adds too (Fable-5 #7) | src/services/transaction.rs | 4976 |
| `test_add_detail_failure_rolls_back_memo_insert_in_same_tx` | An FK failure inside the DETAIL_INSERT (missing `(USER_ID, CATEGORY1_CODE) → CATEGORY1`) rolls the MEMO insert back too — MEMOS stays empty (Fable-5 #7) | src/services/transaction.rs | 5042 |
| `transfer_same_account_maps_to_stable_wire_code_and_omits_entity` | `TransactionError::TransferSameAccount` maps to `ApiError { code: "transfer_same_account", entity: None }` — pins the wire contract so a future refactor cannot silently downgrade to the generic `validation` fallback (CodeRabbit on #127) | src/services/transaction.rs | 5121 |
| `latent_h5_included_header_total_sums_amount_including_tax` | Tax-included header total = SUM(AMOUNT_INCLUDING_TAX) (latent-audit H5) | src/services/latent_audit/transaction.rs | 201 |
| `latent_h5_compute_recommended_total_honours_included_header` | `compute_recommended_total` honours the header TAX_INCLUDED_TYPE (latent-audit H5) | src/services/latent_audit/transaction.rs | 213 |
| `latent_h5_bulk_recalc_keeps_consistent_included_header` | Bulk recalc leaves a consistent tax-included header untouched (latent-audit H5) | src/services/latent_audit/transaction.rs | 234 |
| `latent_l1_small_detail_with_zero_tax_is_still_grossed_up` | Small rows whose tax rounds to 0 are still grossed up per rate (latent-audit L1) | src/services/latent_audit/transaction.rs | 261 |
| `test_calculate_recommended_total_uses_amount_not_amount_including_tax` | Tax-excluded total grosses up AMOUNT regardless of AMOUNT_INCLUDING_TAX (AMOUNT is always tax-excluded) | src/services/transaction.rs | 2137 |
| `test_calculate_recommended_total_with_settings_included_derives_missing_rows` | Tax-included total derives NULL / 0-sentinel rows from AMOUNT + TAX_RATE | src/services/transaction.rs | 2190 |
| `latent_h4_bulk_recalc_keeps_total_without_details` | Bulk recalc leaves a header without details untouched (latent-audit H4) | src/services/latent_audit/transaction.rs | 180 |
| `latent_h4_compute_recommended_total_is_none_without_details` | `compute_recommended_total` returns None for a header without details (latent-audit H4) | src/services/latent_audit/transaction.rs | 870 |
| `latent_m1_update_header_persists_is_scheduled` | Header update persists the IS_SCHEDULED checkbox (latent-audit M1) | src/services/latent_audit/transaction.rs | 276 |
| `latent_m1_update_header_without_flag_keeps_is_scheduled` | Header update with `is_scheduled: None` keeps the stored flag (latent-audit M1) | src/services/latent_audit/transaction.rs | 884 |
| `latent_m1_invalid_is_scheduled_is_rejected` | Save and update reject an IS_SCHEDULED value other than 0/1 (latent-audit M1) | src/services/latent_audit/transaction.rs | 903 |
| `latent_m9_restore_reverts_tax_settings_changed_by_recalc` | Rollback restores the tax settings the recalc changed, not only TOTAL_AMOUNT (latent-audit M9) | src/services/latent_audit/transaction.rs | 414 |
| `latent_m9_restore_keeps_edits_made_after_recalc` | Rollback leaves a header the recalc did not change (and the user edited afterwards) alone (latent-audit M9) | src/services/latent_audit/transaction.rs | 453 |
| `latent_m9_restore_keeps_edit_on_a_header_the_recalc_changed` | A header the recalc changed and the user then edited keeps the edit (latent-audit M9) | src/services/latent_audit/transaction.rs | 487 |
| `latent_m2_header_category1_change_keeps_details_consistent` | Changing the category1 of a header with details is refused (`Category1HasDetails`); header and details stay consistent (latent-audit M2) | src/services/latent_audit/transaction.rs | 300 |
| `latent_m2_header_without_details_can_change_category1` | A header without details can still change its category1 (latent-audit M2) | src/services/latent_audit/transaction.rs | 342 |
| `latent_m2_detail_category1_must_match_header` | A detail cannot be added or edited with a category1 other than its header's (latent-audit M2) | src/services/latent_audit/transaction.rs | 366 |
| `latent_m9_restore_without_journal_is_rejected` | Rollback without the change journal next to the backup is rejected and changes nothing (latent-audit M9) | src/services/latent_audit/transaction.rs | 556 |
| `latent_l4_restore_detaches_backup_when_update_fails` | A failed rollback leaves no `recalc_backup` attached (resolved by M9: rollback no longer ATTACHes the backup) (latent-audit L4) | src/services/latent_audit/transaction.rs | 805 |
| `latent_m9_back_to_back_recalcs_keep_separate_journals` | Two recalc runs in quick succession get separate backups / journals, so the first stays restorable (latent-audit M9) | src/services/latent_audit/transaction.rs | 525 |
| `latent_l2_save_header_rejects_foreign_shop_id` | Saving a header with another user's SHOP_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs | 585 |
| `latent_l2_update_header_rejects_foreign_shop_id` | Updating a header to another user's SHOP_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs | 604 |
| `latent_l2_add_detail_rejects_foreign_product_id` | Adding a detail with another user's PRODUCT_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs | 627 |
| `latent_l2_update_detail_rejects_foreign_product_id` | Updating a detail to another user's PRODUCT_ID is rejected (latent-audit L2) | src/services/latent_audit/transaction.rs | 656 |
| `latent_l2_header_with_info_does_not_leak_foreign_shop_name` | Header-with-info does not expose another user's shop name (SHOPS JOIN scoped to USER_ID) (latent-audit L2) | src/services/latent_audit/transaction.rs | 705 |
| `latent_l8_save_header_rejects_malformed_datetime` | Saving a header with a malformed / impossible datetime is rejected (latent-audit L8) | src/services/latent_audit/transaction.rs | 839 |
| `latent_l8_update_header_rejects_malformed_datetime` | Updating a header with a malformed / impossible datetime is rejected (latent-audit L8) | src/services/latent_audit/transaction.rs | 853 |
| `latent_l3_failed_detail_update_rolls_back_memo_change` | A detail update that fails rolls back its memo change too (memo handling runs in the same transaction) (latent-audit L3) | src/services/latent_audit/transaction.rs | 747 |
| `latent_l3_in_place_memo_update_is_trimmed` | An in-place memo update stores the trimmed text, matching memo dedup (latent-audit L3) | src/services/latent_audit/transaction.rs | 775 |
| `should_create_a_whole_refund_into_the_paying_account_when_an_expense_is_cancelled` | Cancelling an expense creates an INCOME refund of the same total into the paying account and links the pair | src/services/unit_tests/transaction_cancellation.rs | 63 |
| `should_mark_both_rows_with_their_role_when_the_list_and_the_edit_window_read_a_pair` | The list and the edit window read `cancel_role` (expense / refund) and the partner date | src/services/unit_tests/transaction_cancellation.rs | 81 |
| `should_refuse_to_cancel_when_the_transaction_is_not_an_expense` | An income cannot be cancelled (`CancellationNotAllowed`) | src/services/unit_tests/transaction_cancellation.rs | 111 |
| `should_refuse_to_cancel_when_the_expense_is_scheduled` | A scheduled expense cannot be cancelled | src/services/unit_tests/transaction_cancellation.rs | 126 |
| `should_refuse_to_cancel_again_when_the_expense_or_its_refund_is_already_in_a_pair` | Neither the cancelled expense nor its refund can be cancelled again | src/services/unit_tests/transaction_cancellation.rs | 138 |
| `should_refuse_to_cancel_when_the_refund_date_is_before_the_expense` | A refund date before the expense is refused; the same moment is allowed | src/services/unit_tests/transaction_cancellation.rs | 152 |
| `should_refuse_to_cancel_when_the_refund_date_is_malformed` | A malformed refund date is a validation error and links nothing | src/services/unit_tests/transaction_cancellation.rs | 164 |
| `should_not_cancel_when_the_expense_belongs_to_another_user` | Another user's expense is not found | src/services/unit_tests/transaction_cancellation.rs | 175 |
| `should_refuse_to_change_the_amount_category_or_account_when_the_transaction_is_in_a_pair` | Amount, accounts, scheduled flag and category1 of a pair are locked (`CancellationLocked`) | src/services/unit_tests/transaction_cancellation.rs | 190 |
| `should_allow_a_memo_or_a_date_that_keeps_the_order_when_the_transaction_is_in_a_pair` | Memo and dates that keep the refund after the expense can still be edited | src/services/unit_tests/transaction_cancellation.rs | 219 |
| `should_refuse_a_date_that_puts_the_refund_before_the_expense_when_either_is_edited` | Editing either date so the refund precedes the expense is refused | src/services/unit_tests/transaction_cancellation.rs | 238 |
| `should_refuse_a_new_total_from_the_details_prompt_when_the_transaction_is_in_a_pair` | The header-total overwrite from the details prompt is refused for a pair | src/services/unit_tests/transaction_cancellation.rs | 258 |
| `should_offer_no_recommended_total_when_the_expense_is_in_a_pair` | `compute_recommended_total` returns None for a pair, so no overwrite is offered | src/services/unit_tests/transaction_cancellation.rs | 271 |
| `should_undo_the_cancellation_and_keep_the_expense_when_the_refund_is_deleted` | Deleting the refund undoes the cancellation; the expense stays and is editable again | src/services/unit_tests/transaction_cancellation.rs | 295 |
| `should_delete_the_refund_too_when_the_cancelled_expense_is_deleted` | Deleting a cancelled expense deletes its refund too | src/services/unit_tests/transaction_cancellation.rs | 314 |
| `should_leave_both_totals_when_the_bulk_recalc_reaches_a_cancelled_pair` | The bulk recalc skips both rows of a pair | src/services/unit_tests/transaction_cancellation.rs | 332 |
| `should_return_the_first_detail_name_and_the_count_when_a_transaction_has_details` | The list returns the first detail's item name (DETAIL_ID order) and the detail count | src/services/unit_tests/transaction_list_summary.rs | 26 |
| `should_return_no_item_name_and_zero_when_a_transaction_has_no_details` | A transaction without details has no item name and a count of 0 | src/services/unit_tests/transaction_list_summary.rs | 44 |
| `should_not_take_another_header_detail_when_two_transactions_have_details` | Each row takes the item name of its own details | src/services/unit_tests/transaction_list_summary.rs | 59 |

**Total**: 87 tests

### services/aggregation.rs

Aggregation service tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_detail_query_grosses_up_null_tax_included_row` | NULL AMOUNT_INCLUDING_TAX at TAX_RATE>0 is grossed up, not dropped (Fable-5 #3) | src/services/aggregation.rs | 2752 |
| `test_detail_query_grosses_up_zero_tax_included_row` | AMOUNT_INCLUDING_TAX=0 (frontend empty-input sentinel) is treated as pre-tax (Fable-5 #3) | src/services/aggregation.rs | 2781 |
| `test_detail_query_included_header_derives_null_tax_included_row` | Tax-included header + legacy `AMOUNT_INCLUDING_TAX = NULL` row derives the tax-included price from the tax-excluded AMOUNT (supersedes Fable-5 #3 reading; latent-audit H5) | src/services/aggregation.rs | 2813 |
| `test_detail_query_included_header_derives_zero_tax_included_row` | Same fallback for the `AMOUNT_INCLUDING_TAX = 0` empty-input sentinel under a tax-included header (latent-audit H5) | src/services/aggregation.rs | 2842 |
| `test_detail_query_matches_header_query_for_included_ledger` | Header-dim vs detail-dim aggregation agree on the same tax-included transaction (Fable-5 #4) | src/services/aggregation.rs | 2877 |
| `test_detail_query_avg_matches_total_over_count_with_mixed_rates` | avg × count == total holds for a mixed-rate transaction (Fable-5 #4) | src/services/aggregation.rs | 2925 |
| `test_detail_query_avg_multi_transaction_arithmetic` | avg = total / txn_count over 2 transactions (Fable-5 #4) | src/services/aggregation.rs | 2962 |
| `test_detail_query_binds_category_filter_no_injection` | End-to-end proof that a category filter's value is bound, not inlined: an `EXPENSE' OR '1'='1` payload returns 0 rows (PR5, Fable-5 #25) | src/services/aggregation.rs | 2997 |
| `test_category_filter_category2_targets_detail_column` | Category2 filter now targets the existent `td.CATEGORY2_CODE` (detail scope) instead of the non-existent `th.CATEGORY2_CODE` (PR6, Fable-5 #17) | src/services/aggregation.rs | 3053 |
| `test_category_filter_category3_targets_detail_column` | Category3 filter targets `td.CATEGORY2/3_CODE` (PR6, Fable-5 #17) | src/services/aggregation.rs | 3069 |
| `test_account_query_applies_category_filter_to_all_union_branches` | Account UNION ALL query now applies the category filter to all 4 branches and binds the value 4x — regression pin for the silent drop (PR6, Fable-5 #18) | src/services/aggregation.rs | 3094 |
| `test_build_query_shop_uses_empty_string_fallback_no_hardcoded_ja` | Shop grouping returns `COALESCE(s.SHOP_NAME, '')` sentinel, no hardcoded Japanese `'指定なし'` (Fable-5 #22) | src/services/aggregation.rs | 2093 |
| `test_build_query_product_uses_empty_string_fallback_no_hardcoded_ja` | Product grouping returns `COALESCE(p.PRODUCT_NAME, '')` sentinel, no hardcoded Japanese `'指定なし'` (Fable-5 #22) | src/services/aggregation.rs | 2113 |
| `test_build_query_account_uses_empty_string_for_none_no_hardcoded_ja` | Account grouping maps `account_code = 'NONE'` to empty string and returns `COALESCE(a.ACCOUNT_NAME, '')` for missing rows — no hardcoded Japanese `'指定なし'` (Fable-5 #22) | src/services/aggregation.rs | 2133 |
| `latent_h1_category2_null_code_goes_to_unspecified_group` | Category2 grouping with a NULL CATEGORY2_CODE detail succeeds and lands in the unspecified ('') group (latent-audit H1 regression guard) | src/services/latent_audit/aggregation.rs | 246 |
| `latent_h1_category3_null_code_goes_to_unspecified_group` | Category3 grouping with NULL CATEGORY2/3 codes succeeds and lands in the unspecified group (latent-audit H1 regression guard) | src/services/latent_audit/aggregation.rs | 262 |
| `latent_h1_category3_only_code3_null_does_not_fail` | Category3 grouping with only CATEGORY3_CODE NULL does not fail (latent-audit H1 regression guard) | src/services/latent_audit/aggregation.rs | 277 |
| `latent_h5_included_header_category2_uses_amount_including_tax` | Category2 aggregation of a tax-included header uses AMOUNT_INCLUDING_TAX (latent-audit H5) | src/services/latent_audit/aggregation.rs | 495 |
| `latent_l11_weekly_week1_covers_jan1_and_matches_iso` | Week 1 covers January 1st and every week number matches ISO 8601 (the frontend's getWeekNumber) (latent-audit L11) | src/services/latent_audit/aggregation.rs | 408 |
| `latent_l11_weekly_every_day_of_year_is_covered` | Every day of the year falls in some week 1..=53, for Monday and Sunday starts (latent-audit L11) | src/services/latent_audit/aggregation.rs | 443 |
| `latent_l11_week_53_and_sunday_start_follow_iso_weeks` | Week 53 is rejected in a 52-week year; a Sunday-start week begins the day before the ISO week (latent-audit L11) | src/services/latent_audit/aggregation.rs | 464 |
| `latent_m10_detailless_header_counted_in_detail_groupings` | A header without details is counted in Category2 / Category3 / Product, so each sums to the Category1 total (latent-audit M10) | src/services/latent_audit/aggregation.rs | 300 |
| `latent_m10_detailless_group_key_and_name` | The detail-less group is keyed `<category1>/__NO_DETAILS__` (Product: `__NO_DETAILS__`) and named by `aggregation.no_details` (latent-audit M10) | src/services/latent_audit/aggregation.rs | 330 |
| `latent_l9_category2_rounding_drift_is_bounded` | Accepted spec: Category2 groups of one split transaction may differ from Category1 by up to (groups − 1) yen per tax rate (latent-audit L9) | src/services/latent_audit/aggregation.rs | 374 |
| `latent_scan2_a6_category2_missing_code_keeps_category1_in_key` | Category2 details with no CATEGORY2_CODE keep their category1 in the group key (`EXPENSE/`, `INCOME/`), so expense and income are not netted into one group (latent-audit scan2-A6) | src/services/latent_audit/aggregation.rs | 598 |
| `latent_scan2_a6_category3_missing_code_keeps_category1_in_key` | Same on the Category3 axis: a missing CATEGORY2/3 code keeps the key's category1 prefix (latent-audit scan2-A6) | src/services/latent_audit/aggregation.rs | 615 |
| `latent_scan2_a5_weekly_by_date_edge_dates_return_err_not_panic` | `weekly_aggregation_by_date` returns `Err` instead of panicking when the week runs past chrono's date range (`NaiveDate::MAX` with a Monday start, `NaiveDate::MIN` with a Sunday start; reachable by direct invoke with a signed year such as `+262142-12-31`) (latent-audit scan2-A5) | src/services/latent_audit/aggregation.rs | 634 |
| `should_drop_the_cancelled_expense_from_its_category_with_count_and_amount_together_when_a_pair_exists` | A cancelled expense leaves its Category2 group with count and amount together (avg = total / count), even when refunded in a later month | src/services/unit_tests/aggregation.rs | 1430 |
| `should_leave_out_both_the_expense_and_its_refund_when_header_groups_are_summed` | Header-shape groups sum neither the cancelled expense nor its refund | src/services/unit_tests/aggregation.rs | 1451 |
| `should_keep_the_account_total_and_drop_the_pair_from_the_count_when_grouped_by_account` | Account grouping drops the pair from the count; the paying account's total is unchanged (the pair nets to 0) | src/services/unit_tests/aggregation.rs | 1466 |

**Total**: 30 tests

### services/period.rs

Monthly / yearly period boundary helpers.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `latent_l10_monthly_bounds_rejects_out_of_range_year_without_shift` | Monthly bounds return Err (not a panic) for an out-of-range year without holiday shift (latent-audit L10) | src/services/latent_audit/period.rs | 39 |
| `latent_l10_monthly_bounds_rejects_out_of_range_year_with_shift` | Monthly bounds return Err (not a panic) for an out-of-range year with holiday shift (latent-audit L10) | src/services/latent_audit/period.rs | 55 |
| `latent_l10_period_helpers_return_none_on_out_of_range_year` | The period helpers return None instead of panicking for dates chrono cannot represent (latent-audit L10) | src/services/latent_audit/period.rs | 70 |

**Total**: 3 tests

### services/session.rs

Session management service tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_session_state_initialization` | Session state initialization | src/services/session.rs | 98 |
| `test_set_and_get_user` | Set and get user info | src/services/session.rs | 107 |
| `test_clear_user` | Clear user info | src/services/session.rs | 125 |
| `test_set_and_get_source_screen` | Set and get source screen | src/services/session.rs | 142 |
| `test_clear_source_screen` | Clear source screen | src/services/session.rs | 150 |
| `test_set_and_get_category1_code` | Set and get category1 code | src/services/session.rs | 161 |
| `test_clear_category1_code` | Clear category1 code | src/services/session.rs | 169 |
| `test_clear_all` | Clear all session info | src/services/session.rs | 180 |
| `test_multiple_session_operations` | Multiple session operations | src/services/session.rs | 205 |

**Total**: 9 tests

### services/i18n.rs

Internationalization (i18n) service tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_get_resource` | Test resource retrieval | src/services/i18n.rs | 210 |
| `test_get_with_params` | Retrieve resource with parameters | src/services/i18n.rs | 222 |
| `test_fallback_to_default` | Fallback to default language | src/services/i18n.rs | 231 |
| `test_get_by_category` | Retrieve resource by category | src/services/i18n.rs | 241 |
| `test_error_messages_exist` | Verify error messages exist | src/services/i18n.rs | 251 |
| `test_language_and_font_error_messages_exist` | Verify language/font error messages exist | src/services/i18n.rs | 275 |
| `test_validation_messages_exist` | Verify validation messages exist | src/services/i18n.rs | 297 |
| `test_all_error_messages_have_both_languages` | Verify all error messages exist in both languages | src/services/i18n.rs | 312 |

**Total**: 8 tests

### services/recurring.rs

Recurring transaction rule service tests.

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `test_delete_rule_returns_not_found_for_missing` | Delete of a missing rule returns NotFound instead of empty-commit fake success (Fable-5 #8) | src/services/recurring.rs | 2162 |
| `not_found_maps_to_not_found_code_with_recurring_rule_entity` | RecurringError::NotFound maps to ApiError::not_found("recurring rule") (PR2a) | src/services/recurring.rs | 2192 |
| `validation_preserves_message_and_omits_entity` | RecurringError::Validation maps to ApiError::CODE_VALIDATION with the message preserved (PR2a) | src/services/recurring.rs | 2199 |
| `database_error_maps_to_database_code` | RecurringError::Database maps to ApiError::CODE_DATABASE (PR2a) | src/services/recurring.rs | 2210 |
| `field_needle_message_survives_conversion_for_frontend_routing` | Four field needles (`"Rule name must be"` etc.) survive at the head of the wire message so the frontend `startsWith` routing keeps working (PR2a) | src/services/recurring.rs | 2217 |
| `latent_h2_cascade_delete_keeps_confirmed_headers` | Cascade rule delete removes only still-scheduled occurrences; confirmed (IS_SCHEDULED = 0) headers survive, detached (latent-audit H2) | src/services/latent_audit/recurring.rs | 195 |
| `latent_m16_transfer_same_account_rejected` | Creating a TRANSFER rule with from == to account is rejected (latent-audit M16) | src/services/latent_audit/recurring.rs | 337 |
| `recurring_rule_rejects_missing_account_when_category_needs_it` | Creating a rule whose category needs an account left as NONE (EXPENSE: FROM, INCOME: TO, TRANSFER: both) is refused with `account_required` | src/services/latent_audit/recurring.rs | 361 |
| `latent_m16_tax_rounding_type_out_of_range_rejected` | Out-of-range tax rounding type is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs | 392 |
| `latent_m16_tax_included_type_out_of_range_rejected` | Out-of-range tax included type is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs | 413 |
| `latent_m15_holiday_shift_applies_beyond_seeded_range` | A rule beyond the seeded holiday years is rejected (`PeriodOutOfRange`) instead of silently skipping the holiday shift (latent-audit M15) | src/services/latent_audit/recurring.rs | 251 |
| `latent_m18_huge_generation_rejected` | A daily rule ending 9999-12-31 is rejected (`PeriodOutOfRange`) instead of generating millions of rows (latent-audit M18) | src/services/latent_audit/recurring.rs | 484 |
| `latent_m15_m18_period_limits_are_inclusive` | The first and last allowed day are accepted; one day outside is rejected (latent-audit M15 / M18) | src/services/latent_audit/recurring.rs | 514 |
| `latent_m15_period_limit_follows_seeded_holidays` | With holidays seeded only up to the year before the date-based limit (app left running across New Year), that last year and the last seeded year are rejected, and the year before the last seeded one is allowed (latent-audit M15, scan2-R7) | src/services/latent_audit/recurring.rs | 554 |
| `latent_m15_m18_period_limits_service_clamps_to_seeded_years` | `RecurringService::period_limits` (served to the screen by `get_recurring_period_limits` and enforced on create) is the date-based window clamped to the seeded holiday years, ending one year before the last seeded year (latent-audit M15 / M18, scan2-R7) | src/services/latent_audit/recurring.rs | 607 |
| `latent_m15_m18_period_limits_follow_seeded_years` | The limits are Jan 1 of (year − 5) .. Dec 31 of (year + 10), the holiday seeding window (latent-audit M15 / M18) | src/services/latent_audit/recurring.rs | 634 |
| `latent_m17_total_is_derived_from_the_detail` | A rule's total (and every occurrence's) is derived from its single detail under the header's rounding / tax-included settings (latent-audit M17) | src/services/latent_audit/recurring.rs | 650 |
| `latent_l13_daily_rule_rejects_holiday_shift` | A daily rule with a holiday shift is rejected; daily without shift and monthly with shift are accepted (latent-audit L13) | src/services/latent_audit/recurring.rs | 706 |
| `latent_m16_detail_amount_out_of_range_rejected` | Out-of-range detail amount is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs | 434 |
| `latent_m16_detail_tax_rate_out_of_range_rejected` | Out-of-range detail tax rate is rejected on rule creation (latent-audit M16) | src/services/latent_audit/recurring.rs | 455 |
| `transfer_same_account_maps_to_transfer_same_account_code` | `RecurringError::TransferSameAccount` maps to the `transfer_same_account` wire code (latent-audit M16) | src/services/recurring.rs | 2184 |
| `latent_l2_recurring_rejects_foreign_shop_and_product` | Recurring rule creation accepts own shop / product and rejects another user's (latent-audit L2) | src/services/latent_audit/recurring.rs | 747 |
| `latent_l10_generation_terminates_at_the_end_of_the_date_range` | Monthly / yearly generation near the end of chrono's range terminates instead of looping forever (latent-audit L10) | src/services/latent_audit/recurring.rs | 806 |
| `latent_scan2_r1_shifted_date_inside_period_is_kept` | A calendar date just outside the period whose holiday shift lands inside it is generated, at both ends (latent-audit scan2-R1) | src/services/latent_audit/recurring.rs | 856 |
| `latent_scan2_r2_daily_anchor_is_checked_against_the_period` | A blank daily anchor falls back to the start date; an anchor after the end date is rejected (latent-audit scan2-R2) | src/services/latent_audit/recurring.rs | 900 |
| `latent_scan2_r6_detail_category1_must_match_header` | A recurring rule whose detail category1 differs from the header's (header INCOME, detail EXPENSE) is rejected as a validation error, as for a normal transaction (latent-audit M2) (latent-audit scan2-R6) | src/services/latent_audit/recurring.rs | 938 |
| `latent_scan2_r7_next_shift_past_the_last_seeded_year` | With holidays seeded through 2028 only, a month-end rule ending 2028-12-31 with a "next business day" shift is rejected (`PeriodOutOfRange`) instead of landing on 元日 2029-01-01 (latent-audit scan2-R7) | src/services/latent_audit/recurring.rs | 990 |
| `err_interval_above_max` | An interval above `MAX_PERIOD_INTERVAL` (999, the form's max) is rejected; the limit itself is accepted (CodeRabbit on #171) | src/services/recurring.rs | 2005 |
| `shift_beyond_window_is_refused` | A holiday shift beyond the 14-day window (non-business days through the whole window after the period, for Prev) refuses creation; a 13-day shift is still generated (CodeRabbit on #171) | src/services/recurring.rs | 1832 |

**Total**: 29 tests

### lib.rs

Settings value validation used by the `set_language` / `set_font_size` / `update_user_settings` commands, and who may rename a user without the current password (`update_*_user_info`).

| Test Function | Description | File | Line |
|---------------|-------------|------|------|
| `should_refuse_when_a_user_renames_themselves_without_a_password` | A user renaming their own account through the rename-only command (no password) is refused | src/lib.rs | 2617 |
| `should_refuse_when_an_administrator_renames_themselves_without_a_password` | The administrator renaming their own account without a password is refused too | src/lib.rs | 2622 |
| `should_allow_when_an_administrator_renames_another_user` | The administrator may rename another user without that user's password | src/lib.rs | 2627 |
| `should_refuse_when_a_general_user_renames_another_user` | A general user may not rename another user | src/lib.rs | 2632 |
| `normalize_language_accepts_names_and_codes` | Accept language names and codes (en/English/ja/日本語/Japanese) | src/lib.rs | 2642 |
| `normalize_language_rejects_unknown_values` | Reject unknown language values | src/lib.rs | 2651 |
| `normalize_font_size_accepts_keywords_and_percentages` | Accept size keywords and percentages in 50-200 | src/lib.rs | 2657 |
| `normalize_font_size_rejects_out_of_range_and_garbage` | Reject out-of-range percentages and invalid strings | src/lib.rs | 2666 |
| `monthly_bounds_with_shift_rejects_out_of_range_month` | month=0/13/100 short-circuits to Err before reaching `services::period::end_of_month` — prevents the backend thread crash (PR6, Fable-5 #22) | src/lib.rs | 2680 |
| `monthly_bounds_with_shift_accepts_boundary_months` | month=1/12 boundaries still accepted (PR6, Fable-5 #22) | src/lib.rs | 2707 |
| `should_not_allow_every_inline_script_when_the_csp_is_read` | The CSP `script-src` in tauri.conf.json keeps `'self'` and no longer contains `'unsafe-inline'`; Tauri adds the hash of each inline `<script>` (the importmap) when it embeds the pages (latent-audit L32) | src/lib.rs | 2750 |
| `should_have_no_inline_event_handler_when_the_pages_are_read` | No page in res/*.html has an inline event handler attribute (`onclick=` etc.), which the CSP would block now that `'unsafe-inline'` is gone (latent-audit L32) | src/lib.rs | 2762 |
| `should_find_an_inline_event_handler_when_any_whitespace_comes_before_it` | The page check finds `on<name>=` after a space, a tab or a newline (case-insensitive) and ignores ordinary text such as "Phone on desk" (latent-audit L32) | src/lib.rs | 2800 |
| `should_grant_no_core_permission_when_the_main_window_capability_is_read` | capabilities/default.json grants the main window no core permissions (no `core:default`), so injected script cannot call the window / tray / image / menu / path / event APIs (Devin security review #1) | src/lib.rs | 2857 |
| `should_leave_the_window_alone_when_it_is_maximized_or_fullscreen` | The window fit (run on every page load) does nothing while the window is maximized or fullscreen, so a maximized window no longer drops back to its default size on a screen change | src/lib.rs | 2831 |
| `should_fit_the_window_when_it_is_neither_maximized_nor_fullscreen` | A normal window is still fitted to the monitor | src/lib.rs | 2838 |

**Total**: 16 tests

---

## Test Statistics Summary

| Category | Test Count |
|----------|------------|
| **Common Test Suites** | **23** |
| validation_tests.rs | 10 |
| font_size_tests.rs | 13 |
| **Inline Tests** | **507** |
| validation.rs | 25 |
| security.rs | 14 |
| crypto.rs | 16 |
| db.rs | 23 |
| settings.rs | 18 |
| api_error.rs | 11 |
| sql_queries.rs | 3 |
| services/master_data.rs | 4 |
| services/like_escape.rs | 7 |
| services/auth.rs | 25 |
| services/user_management.rs | 32 |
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
| **Total** | **530** |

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
