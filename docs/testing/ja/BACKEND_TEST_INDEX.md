# バックエンドテストインデックス

Rust のバックエンドテストのうち、主なものの一覧です。全件ではありません。全件は `cargo test -- --list` で表示できます。

**最終更新**: 2026-12-31 JST

ここに載せたテストが今もあること、ファイルが正しいことは `docs-sync` の確認で検査します。

---

## 目次

- [共通テストスイート](#共通テストスイート)
  - [validation_tests.rs](#validation_testsrs)
  - [test_helpers.rs](#test_helpersrs)
  - [font_size_tests.rs](#font_size_testsrs)
- [インラインテスト](#インラインテスト)
  - [validation.rs](#validationrs)
  - [security.rs](#securityrs)
  - [crypto.rs](#cryptors)
  - [db.rs](#dbrs)
  - [settings.rs](#settingsrs)
  - [database_key.rs](#database_keyrs)
  - [services/key_store.rs](#serviceskey_storers)
  - [user_database.rs](#user_databasers)
  - [legacy_database.rs](#legacy_databasers)
  - [services/auth.rs](#servicesauthrs)
  - [services/user_management.rs](#servicesuser_managementrs)
  - [services/encryption.rs](#servicesencryptionrs)
  - [services/account.rs](#servicesaccountrs)
  - [services/category.rs](#servicescategoryrs)
  - [api_error.rs](#api_errorrs)
  - [sql_queries.rs](#sql_queriesrs)
  - [services/master_data.rs](#servicesmaster_datars)
  - [services/like_escape.rs](#serviceslike_escapers)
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

## 共通テストスイート

### validation_tests.rs

パスワードバリデーションの再利用可能なテストスイート。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_empty_passwords` | 完全に空のパスワードと空白のみのパスワードを拒否 | src/unit_tests/validation_tests.rs |
| `test_whitespace_only_passwords` | スペース、タブ、改行のみのパスワードを拒否 | src/unit_tests/validation_tests.rs |
| `test_short_passwords` | 16文字未満のパスワードを拒否 | src/unit_tests/validation_tests.rs |
| `test_password_length_boundaries` | 15文字（拒否）、16文字（受け入れ）、17文字（受け入れ）の境界値テスト | src/unit_tests/validation_tests.rs |
| `test_valid_password_variations` | 特殊文字、Unicode、スペースを含む有効なパスワードを受け入れ | src/unit_tests/validation_tests.rs |
| `test_password_confirmation_logic` | パスワード確認の一致・不一致・大文字小文字区別のテスト | src/unit_tests/validation_tests.rs |
| `test_full_validation` | パスワードと確認を組み合わせた完全なバリデーション | src/unit_tests/validation_tests.rs |
| `test_validation_error_priority` | 複数のエラーがある場合の優先順位テスト | src/unit_tests/validation_tests.rs |
| `test_passwords_with_spaces` | 先頭・末尾・中間にスペースがあるパスワードの処理 | src/unit_tests/validation_tests.rs |
| `test_boundary_cases` | 非常に長いパスワード、特殊な文字列のテスト | src/unit_tests/validation_tests.rs |

**合計**: 10件

### test_helpers.rs

テストヘルパー関数（テスト関数なし、ユーティリティのみ）

### font_size_tests.rs

フォントサイズ設定機能のテストスイート。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_font_size_default` | デフォルトフォントサイズの確認 | src/unit_tests/font_size_tests.rs |
| `test_set_font_size_small` | 小サイズ（Small）設定テスト | src/unit_tests/font_size_tests.rs |
| `test_set_font_size_medium` | 中サイズ（Medium）設定テスト | src/unit_tests/font_size_tests.rs |
| `test_set_font_size_large` | 大サイズ（Large）設定テスト | src/unit_tests/font_size_tests.rs |
| `test_validate_font_size_preset` | プリセットサイズのバリデーション | src/unit_tests/font_size_tests.rs |
| `test_validate_font_size_custom_percentage` | カスタムパーセンテージのバリデーション | src/unit_tests/font_size_tests.rs |
| `test_invalid_font_size_custom_percentage` | 無効なカスタムパーセンテージの拒否 | src/unit_tests/font_size_tests.rs |
| `test_invalid_font_size_string` | 無効な文字列の拒否 | src/unit_tests/font_size_tests.rs |
| `test_font_size_persistence` | フォントサイズの永続化テスト | src/unit_tests/font_size_tests.rs |
| `test_font_size_custom_percentage_persistence` | カスタムパーセンテージの永続化 | src/unit_tests/font_size_tests.rs |
| `test_font_size_boundary_values` | 境界値（50%, 200%）のテスト | src/unit_tests/font_size_tests.rs |
| `test_font_size_overwrite` | フォントサイズの上書きテスト | src/unit_tests/font_size_tests.rs |
| `test_font_size_constants` | フォントサイズ定数の確認 | src/unit_tests/font_size_tests.rs |

**合計**: 13件

---

## インラインテスト

各機能モジュールに実装された`#[cfg(test)]`ブロックのテスト。

### validation.rs

パスワードバリデーションロジックのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_all_password_validations` | すべてのパスワードバリデーションテストを実行 | src/unit_tests/validation.rs |
| `test_empty_password` | 空パスワードの拒否 | src/unit_tests/validation.rs |
| `test_whitespace_only_password` | 空白のみのパスワードの拒否 | src/unit_tests/validation.rs |
| `test_password_too_short` | 短すぎるパスワード（5文字）の拒否 | src/unit_tests/validation.rs |
| `test_single_character_password` | 1文字パスワードの拒否 | src/unit_tests/validation.rs |
| `test_password_exactly_15_characters` | ちょうど15文字のパスワードの拒否 | src/unit_tests/validation.rs |
| `test_password_exactly_16_characters` | ちょうど16文字のパスワードの受け入れ | src/unit_tests/validation.rs |
| `test_password_more_than_16_characters` | 16文字以上のパスワードの受け入れ | src/unit_tests/validation.rs |
| `test_password_with_spaces` | スペースを含むパスワードの受け入れ | src/unit_tests/validation.rs |
| `test_password_with_special_characters` | 特殊文字を含むパスワードの受け入れ | src/unit_tests/validation.rs |
| `test_password_with_unicode` | Unicode文字を含むパスワードの受け入れ (16 BMP 日本語文字) | src/unit_tests/validation.rs |
| `test_multibyte_password_below_min_length_rejected` | バイト数16以上でも文字数15の日本語パスワードは拒否 (Fable-5 #9 リグレッション) | src/unit_tests/validation.rs |
| `test_multibyte_password_at_min_length_accepted` | 16文字日本語パスワードは Unicode scalar 境界で受け入れ | src/unit_tests/validation.rs |
| `test_very_long_password` | 非常に長いパスワード（128文字）の受け入れ | src/unit_tests/validation.rs |
| `test_password_confirmation_matching` | パスワード確認の一致テスト | src/unit_tests/validation.rs |
| `test_password_confirmation_not_matching` | パスワード確認の不一致テスト | src/unit_tests/validation.rs |
| `test_password_confirmation_case_sensitive` | パスワード確認の大文字小文字区別 | src/unit_tests/validation.rs |
| `test_full_validation_with_valid_passwords` | 完全バリデーション（有効） | src/unit_tests/validation.rs |
| `test_full_validation_with_empty_password` | 完全バリデーション（空パスワード） | src/unit_tests/validation.rs |
| `test_full_validation_with_short_password` | 完全バリデーション（短いパスワード） | src/unit_tests/validation.rs |
| `test_full_validation_with_non_matching_passwords` | 完全バリデーション（不一致） | src/unit_tests/validation.rs |
| `test_full_validation_error_priority` | エラー優先順位テスト | src/unit_tests/validation.rs |
| `test_password_with_leading_trailing_spaces` | 前後にスペースがあるパスワード | src/unit_tests/validation.rs |
| `test_numeric_password` | 数字のみのパスワード | src/unit_tests/validation.rs |
| `test_password_boundary_cases` | 境界値ケース（15, 16, 17文字） | src/unit_tests/validation.rs |

**合計**: 25件

### security.rs

セキュリティ機能（パスワードハッシュ化、暗号化鍵導出）のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_hash_password` | パスワードのハッシュ化テスト | src/unit_tests/security.rs |
| `test_verify_password_success` | パスワード検証成功テスト | src/unit_tests/security.rs |
| `test_verify_password_failure` | パスワード検証失敗テスト | src/unit_tests/security.rs |
| `test_hash_uniqueness` | ハッシュの一意性テスト（同じパスワードで異なるハッシュ） | src/unit_tests/security.rs |
| `test_derive_encryption_key` | 暗号化鍵の導出テスト | src/unit_tests/security.rs |
| `test_derive_encryption_key_deterministic` | 暗号化鍵の決定性テスト（同じ入力で同じ鍵） | src/unit_tests/security.rs |
| `test_derive_encryption_key_different_passwords` | 異なるパスワードで異なる鍵を生成 | src/unit_tests/security.rs |
| `test_derive_encryption_key_different_salts` | 異なるsaltで異なる鍵を生成 | src/unit_tests/security.rs |
| `test_derive_encryption_key_short_salt` | 短いsaltでのエラーハンドリング | src/unit_tests/security.rs |
| `test_empty_password_hash` | 空パスワードのハッシュ化 | src/unit_tests/security.rs |
| `test_long_password` | 長いパスワードのハッシュ化 | src/unit_tests/security.rs |
| `test_unicode_password` | Unicodeパスワードのハッシュ化 | src/unit_tests/security.rs |
| `test_special_characters_password` | 特殊文字パスワードのハッシュ化 | src/unit_tests/security.rs |
| `should_not_equal_the_stored_hash_when_the_key_uses_the_hash_salt` | 保存済みハッシュのソルトで作った鍵が、そのハッシュと一致しない (Devin セキュリティレビュー 3回目) | src/unit_tests/security.rs |

**合計**: 14件

### crypto.rs

AES-256-GCM暗号化・復号化のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_encrypt_decrypt_basic` | 基本的な暗号化・復号化 | src/unit_tests/crypto.rs |
| `test_encrypt_produces_different_outputs` | 同じ平文でも異なる暗号文を生成 | src/unit_tests/crypto.rs |
| `test_empty_string` | 空文字列の暗号化 | src/unit_tests/crypto.rs |
| `test_long_string` | 長い文字列の暗号化 | src/unit_tests/crypto.rs |
| `test_unicode_text` | Unicode文字列の暗号化 | src/unit_tests/crypto.rs |
| `test_special_characters` | 特殊文字の暗号化 | src/unit_tests/crypto.rs |
| `test_newlines_and_whitespace` | 改行・空白を含む文字列の暗号化 | src/unit_tests/crypto.rs |
| `test_different_keys_produce_different_results` | 異なる鍵で異なる暗号文を生成 | src/unit_tests/crypto.rs |
| `test_wrong_key_fails_decryption` | 間違った鍵での復号化失敗 | src/unit_tests/crypto.rs |
| `test_corrupted_ciphertext` | 破損した暗号文の復号化失敗 | src/unit_tests/crypto.rs |
| `test_invalid_base64` | 無効なBase64の復号化失敗 | src/unit_tests/crypto.rs |
| `test_too_short_ciphertext` | 短すぎる暗号文の復号化失敗 | src/unit_tests/crypto.rs |
| `test_numeric_strings` | 数値文字列の暗号化 | src/unit_tests/crypto.rs |
| `test_json_like_string` | JSON形式文字列の暗号化 | src/unit_tests/crypto.rs |
| `test_sql_like_string` | SQL形式文字列の暗号化 | src/unit_tests/crypto.rs |
| `should_fail_to_decrypt_when_the_associated_data_differs` | 関連データが違うと復号に失敗する (Devin セキュリティレビュー 3回目) | src/unit_tests/crypto.rs |

**合計**: 16件

### db.rs

データベース初期化・マイグレーションのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_wal_mode_enabled` | WALモード有効化の確認 | src/unit_tests/db.rs |
| `test_transactions_detail_migration` | transactions_detailテーブルのマイグレーション | src/unit_tests/db.rs |
| `test_migrate_survives_orphaned_memo_reference` | 旧DBの孤児MEMO_ID参照でも migration が成功 (Fable-5 #11) | src/unit_tests/db.rs |
| `test_migrate_leaves_foreign_keys_on` | migration 後に PRAGMA foreign_keys が ON に復元されている (Fable-5 #11) | src/unit_tests/db.rs |
| `migrate_shops_unique_dedupes_and_repoints_references` | SHOPS の重複行を smallest SHOP_ID に集約、TRANSACTIONS_HEADER + RECURRING_RULES の参照も repoint、unique index 作成、追加 INSERT が拒否されることを end-to-end で確認 (PR15, Fable-5 #20) | src/unit_tests/db.rs |
| `migrate_shops_unique_is_idempotent` | 一度成功した migration の 2 回目実行が no-op で行数を変えない (PR15, Fable-5 #20) | src/unit_tests/db.rs |
| `migrate_shops_unique_scopes_per_user` | user A と user B が同じ SHOP_NAME を持つケースは重複扱いしない (constraint は per-user scope) (PR15, Fable-5 #20) | src/unit_tests/db.rs |
| `migrate_shops_unique_keeps_active_row_over_soft_deleted_older_id` | 論理削除された古い店舗 (小さい SHOP_ID) と再作成された有効な同名店舗 (大きい SHOP_ID) が並存するとき、有効な行が survivor に選ばれ、旧 transaction 参照も active row に repoint される (PR15, Devin #118 review) | src/unit_tests/db.rs |
| `pool_connections_all_enforce_foreign_keys` | プールが返すすべての接続で `PRAGMA foreign_keys = ON` が有効。修正前は起動時に 1 回だけ実行された接続のみ FK が有効で、それ以外の借り手が取った接続では SHOPS user-cascade マイグレーションが無効化されていた (#128 CodeRabbit 外側指摘) | src/unit_tests/db.rs |
| `migrate_shops_user_id_cascade_adds_cascade_fk_and_preserves_rows` | テーブルを再作成して SHOPS.USER_ID FK に `ON DELETE CASCADE` を追加、SHOP_ID と各列の値はそのまま保持されること (Fable-5 #11) | src/unit_tests/db.rs |
| `migrate_shops_user_id_cascade_is_idempotent` | SHOPS CASCADE マイグレーションの 2 回目は既に CASCADE FK があるため早期に戻る。マイグレーション済み DB では DROP/RENAME は走らない (Fable-5 #11) | src/unit_tests/db.rs |
| `user_delete_cascades_to_shops_after_migration` | CASCADE マイグレーション後、SHOPS 行を持つユーザーの削除が成功し、SHOPS 行も同時に削除される。修正前は `FOREIGN KEY constraint failed` でロールバックしていた (Fable-5 #11) | src/unit_tests/db.rs |
| `should_migrate_shops_when_an_unrelated_table_already_has_a_dangling_reference` | 別のテーブルに以前からある外部キー違反 (ヘッダーが消えた明細など) では SHOPS CASCADE マイグレーションが失敗せず、アプリの起動も止まらない。失敗するのは再作成で増えた違反だけ | src/unit_tests/db.rs |
| `should_report_only_new_violations_when_some_were_already_there` | `PRAGMA foreign_key_check` の前後比較は、再作成の後に増えた違反だけを返し、前後が同じなら何も返さない。同じ違反が後で 2 件になれば、前からあった 1 件分だけを打ち消す | src/unit_tests/db.rs |
| `should_update_the_wording_when_the_database_has_an_older_seeded_text` | dbaccess.sql で直した i18n の文言が、古い文言のままの既存 DB にも起動時に反映され、UPDATE_DT も記録される。以前は INSERT OR IGNORE のため古い文言が残っていた (潜在監査 L33) | src/unit_tests/db.rs |
| `should_update_the_wording_when_the_key_is_stored_under_another_resource_id` | 既存の行が同じキー・言語で別の RESOURCE_ID を持っていても、文言は最新になる (潜在監査 L33) | src/unit_tests/db.rs |
| `should_keep_the_other_row_when_only_the_resource_id_is_taken` | 投入する RESOURCE_ID が別のキーの行で使われていても起動は失敗せず、その行はそのまま残る (潜在監査 L33) | src/unit_tests/db.rs |
| `should_seed_each_resource_id_and_key_once_when_dbaccess_sql_is_read` | dbaccess.sql の RESOURCE_ID と RESOURCE_KEY + LANG_CODE はどれも 1 回だけ投入される。2 行目が黙って捨てられることも、1 行目を上書きすることもない (潜在監査 L33) | src/unit_tests/db.rs |
| `latent_h5_migration_backfills_null_amount_including_tax` | 起動時マイグレーションが NULL の AMOUNT_INCLUDING_TAX を AMOUNT + TAX_AMOUNT で補完 (潜在監査 H5) | src/latent_audit/db.rs |
| `latent_m3_startup_removes_orphan_user_categories` | 起動時の掃除で削除済みユーザーの費目を消し、存在するユーザーの費目は残す (潜在監査 M3) | src/latent_audit/db.rs |
| `latent_m2_startup_repairs_header_category1_mismatch` | 明細と大分類が食い違うヘッダーを起動時に明細側の大分類へ戻し、口座も対応する側へ移す。明細が混在するヘッダーと整合しているヘッダーは変えない (潜在監査 M2) | src/latent_audit/db.rs |
| `latent_m2_accounts_follow_category1_side` | 口座は新しい大分類が使う側へ移る (支出: FROM、収入: TO) (潜在監査 M2) | src/latent_audit/db.rs |
| `latent_scan2_r3_2021_holidays_are_correct_and_repaired` | 新しい DB に 2021 年の正しい祝日 (07-22、07-23、08-08、08-09。07-19・08-11・10-11 ではない) が入り、古い版が誤った行を入れた DB も起動時の登録で直る (潜在スキャン scan2-R3) | src/latent_audit/db.rs |

**合計**: 23件

### settings.rs

設定管理機能のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_settings_manager_creation` | SettingsManager作成テスト | src/unit_tests/settings.rs |
| `test_get_and_set_string` | 文字列の取得・設定 | src/unit_tests/settings.rs |
| `test_get_and_set_int` | 整数の取得・設定 | src/unit_tests/settings.rs |
| `test_get_and_set_bool` | 真偽値の取得・設定 | src/unit_tests/settings.rs |
| `test_save_and_reload` | 設定の保存・再読み込み | src/unit_tests/settings.rs |
| `test_remove_entry` | エントリの削除 | src/unit_tests/settings.rs |
| `test_entry_not_found` | 存在しないエントリのエラーハンドリング | src/unit_tests/settings.rs |
| `test_complex_type` | 複雑な型（JSON）の保存・取得 | src/unit_tests/settings.rs |
| `test_keys_list` | キー一覧の取得 | src/unit_tests/settings.rs |
| `test_save_leaves_no_temporary_sibling_and_target_is_parseable` | save 成功後に tmp ファイルが残らず、target は読み込み可能 (Fable-5 #10) | src/unit_tests/settings.rs |
| `test_repeated_saves_do_not_accumulate_temporary_files` | 繰り返しの save で tmp ファイルが累積しない (Fable-5 #10) | src/unit_tests/settings.rs |
| `test_stale_temporary_file_is_not_loaded` | クラッシュ由来の tmp が残っていても real target を優先ロード (Fable-5 #10) | src/unit_tests/settings.rs |
| `latent_l28_null_settings_file_falls_back_to_defaults` | `null` の設定ファイルは起動失敗ではなく既定値にフォールバック (潜在監査 L28) | src/latent_audit/settings.rs |
| `latent_l28_array_settings_file_falls_back_to_defaults` | `[]` の設定ファイルは既定値にフォールバック (潜在監査 L28) | src/latent_audit/settings.rs |
| `latent_l28_truncated_settings_file_falls_back_to_defaults` | 途中で切れた JSON の設定ファイルは既定値にフォールバック (潜在監査 L28) | src/latent_audit/settings.rs |
| `latent_l28_corrupt_settings_file_is_backed_up_and_replaced_on_save` | 読めないファイルは `<name>.corrupt` として残し、次の保存で正しいファイルを書く (潜在監査 L28) | src/latent_audit/settings.rs |
| `latent_l28_existing_backup_is_kept_and_unbackupable_file_is_not_replaced` | 既存の `.corrupt` は上書きせず空いている名前に控える。控えを作れなければ読み込みを失敗させ元ファイルを守る (潜在監査 L28) | src/latent_audit/settings.rs |
| `latent_l28_backup_holds_the_content_that_failed_to_parse` | `.corrupt` の控えは、読み込み後にファイルが変わっても解析に失敗した中身そのものを保持する (潜在監査 L28) | src/latent_audit/settings.rs |

**合計**: 18件

### api_error.rs

`ApiError` — Tauri master-CRUD コマンドラッパーが `{ code, message, entity? }` として JSON シリアライズする構造化エラー型。Fable-5 レビュー #23/#D4 で導入し、フロントエンド分類器 (`res/js/master-crud.js`) が英語 message の substring 一致ではなく `err.code` で分岐できるようにした。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `duplicate_name_carries_lowercased_entity_and_stable_code` | `ApiError::duplicate_name("Shop")` で `code="duplicate_name"`、`entity="shop"` | src/unit_tests/api_error.rs |
| `not_found_carries_lowercased_entity_and_stable_code` | `ApiError::not_found("Manufacturer")` で `code="not_found"`、`entity="manufacturer"` | src/unit_tests/api_error.rs |
| `duplicate_code_carries_lowercased_entity_and_distinct_code` | `ApiError::duplicate_code("Account")` で `code="duplicate_code"` (`duplicate_name` とは区別) | src/unit_tests/api_error.rs |
| `admin_protected_carries_lowercased_entity_and_stable_code` | `ApiError::admin_protected("User")` で `code="admin_protected"` (user-management delete 保護用) | src/unit_tests/api_error.rs |
| `manufacturer_not_found_has_its_own_code` | `manufacturer_not_found` は汎用 `not_found` とは区別された専用 code | src/unit_tests/api_error.rs |
| `validation_carries_message_through_and_omits_entity` | `ApiError::validation(msg)` で `code="validation"`、message 貫通、entity=None | src/unit_tests/api_error.rs |
| `database_from_sqlx_row_not_found` | `sqlx::Error` → `ApiError::database` の `From` 変換 | src/unit_tests/api_error.rs |
| `serialises_with_snake_case_code_and_optional_entity` | serialize 出力に snake_case `code` と entity フィールドが含まれる | src/unit_tests/api_error.rs |
| `serialises_without_entity_key_when_none` | entity=None のときは JSON 出力から `entity` キー自体を省略 (`skip_serializing_if`) | src/unit_tests/api_error.rs |
| `in_use_carries_lowercased_entity_and_stable_code` | `ApiError::in_use("Shop")` → `code="in_use"`, `entity="shop"`（マスタ削除ロックガード） | src/unit_tests/api_error.rs |
| `last_general_user_has_its_own_code_and_no_entity` | `UserManagementError::LastGeneralUser` → `code="last_general_user"`、entity なし (潜在スキャン scan2-C5) | src/unit_tests/api_error.rs |

**合計**: 11件

### sql_queries.rs

SQL 文の定義。登録日時・更新日時 (`ENTRY_DT` / `UPDATE_DT`) はすべて UTC で保存する (`datetime('now')`、Rust 側は `chrono::Utc::now()`)。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_sql_queries_store_timestamps_in_utc` | `sql_queries.rs` のどの SQL もローカル時刻を書き込まない (以前はメモ・繰り返し予定から作る入出金・テーブルの初期値がローカル時刻だった) | src/unit_tests/sql_queries.rs |
| `test_init_sql_stores_timestamps_in_utc` | `dbaccess.sql` の日時の初期値はローカル時刻ではなく UTC | src/unit_tests/sql_queries.rs |
| `test_recurring_rules_insert_sets_entry_dt_explicitly` | 既存 DB には列の初期値 (ローカル時刻) が残るため、`RECURRING_RULES_INSERT` は `ENTRY_DT` を自分で指定する | src/unit_tests/sql_queries.rs |

**合計**: 3件

### services/master_data.rs

マスタ CRUD の共通ヘルパー (`MasterCrudSpec` + `ensure_update_affected_one` + `run_delete_expect_one`) のピュア Rust テスト (PR3, Fable-5 #26)。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `ensure_update_affected_one_maps_zero_to_not_found` | `rows_affected == 0` の UPDATE を spec の entity 付き `ApiError::not_found` にマップ | src/services/unit_tests/master_data.rs |
| `ensure_update_affected_one_passes_positive_count` | 正の rows_affected は Ok を返す (境界: 1 / 42) | src/services/unit_tests/master_data.rs |
| `reject_if_in_use_maps_positive_flag_to_in_use` | in-use フラグが正なら `ApiError::in_use(entity)` に変換（マスタ削除ロックガード） | src/services/unit_tests/master_data.rs |
| `reject_if_in_use_passes_when_flag_is_zero` | in-use フラグが 0 なら Ok を返す（マスタ削除ロックガード） | src/services/unit_tests/master_data.rs |

**合計**: 4件

### services/like_escape.rs

共有 `escape_like_pattern` — `LIKE ? ESCAPE '\'` を使う全ての検索経路が利用する LIKE メタ文字エスケーパの pure-function テスト (Fable-5 レビュー #23 で `transaction.rs` の private helper から抽出、`product::search_products_by_name` と契約を共有)。

| Test Function | Description | File |
|---------------|-------------|------|
| `plain_text_passes_through_unchanged` | 通常 ASCII テキストはそのまま返す | src/services/unit_tests/like_escape.rs |
| `percent_is_escaped` | `%` → `\%` | src/services/unit_tests/like_escape.rs |
| `underscore_is_escaped` | `_` → `\_` | src/services/unit_tests/like_escape.rs |
| `backslash_is_escaped_first_then_metacharacters` | `\` を先にエスケープしてから `%` / `_` を処理（自己エスケープ回避） | src/services/unit_tests/like_escape.rs |
| `multiple_metacharacters_all_escaped` | `50%_off` → `50\%\_off` | src/services/unit_tests/like_escape.rs |
| `empty_input_yields_empty_output` | 空入力は空出力 | src/services/unit_tests/like_escape.rs |
| `japanese_text_with_percent_escapes_only_the_metacharacter` | 果汁100%ジュース → 果汁100\%ジュース (Fable-5 #23 の pin シナリオ) | src/services/unit_tests/like_escape.rs |

**合計**: 7件

### database_key.rs

ユーザーごとのデータベースの鍵の部品（乱数の鍵、パスワードで包む、管理者の公開鍵で封をする、復旧コード）のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `should_give_different_keys_when_generated_twice` | 作るたびに別の鍵になる | src/unit_tests/database_key.rs |
| `should_return_the_same_key_when_unwrapped_with_the_same_password` | 同じパスワードで開くと元の鍵に戻る | src/unit_tests/database_key.rs |
| `should_refuse_when_password_is_wrong` | パスワードが違うと開けない | src/unit_tests/database_key.rs |
| `should_refuse_when_wrap_is_copied_to_another_user` | ほかのユーザーの行に写した包みは開けない | src/unit_tests/database_key.rs |
| `should_refuse_when_wrap_is_used_for_another_purpose` | 別の用途の包みとしては開けない | src/unit_tests/database_key.rs |
| `should_use_a_new_salt_and_nonce_when_the_same_key_is_wrapped_again` | 同じ鍵を包み直すたびにソルトとノンスが変わる | src/unit_tests/database_key.rs |
| `should_report_malformed_when_stored_value_is_not_base64` | 保存値が Base64 でないと Malformed | src/unit_tests/database_key.rs |
| `should_open_sealed_key_when_admin_secret_key_matches` | 管理者の秘密鍵が合えば封をした鍵を開ける | src/unit_tests/database_key.rs |
| `should_refuse_sealed_key_when_admin_secret_key_is_another` | 別の秘密鍵では封をした鍵を開けない | src/unit_tests/database_key.rs |
| `should_keep_public_key_when_encoded_and_decoded` | 公開鍵は保存形式にして戻しても同じ | src/unit_tests/database_key.rs |
| `should_open_admin_secret_key_when_recovery_code_is_typed_in_lower_case` | 復旧コードを小文字で入れても管理者の秘密鍵を開ける | src/unit_tests/database_key.rs |
| `should_have_six_groups_of_four_letters_when_recovery_code_is_generated` | 復旧コードは4文字×6組 | src/unit_tests/database_key.rs |
| `should_read_look_alike_letters_as_digits_when_recovery_code_is_normalized` | 復旧コードの紛らわしい文字（O・I・L）を数字として読む | src/unit_tests/database_key.rs |

**合計**: 13件

### services/key_store.rs

共通ファイルの鍵の表（USER_DATABASE_KEYS / ADMIN_KEYS / PASSWORD_RESET_LOG）のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `should_read_back_user_database_key_when_added` | 登録したユーザーの鍵を読み戻せる | src/services/unit_tests/key_store.rs |
| `should_return_none_when_user_has_no_database_key` | 鍵のないユーザーは None | src/services/unit_tests/key_store.rs |
| `should_keep_reset_time_until_user_sets_own_password` | 管理者の再設定時刻は本人がパスワードを設定するまで残る | src/services/unit_tests/key_store.rs |
| `should_delete_database_key_when_user_is_deleted` | ユーザーを削除すると鍵も消える | src/services/unit_tests/key_store.rs |
| `should_read_back_admin_keys_when_added` | 管理者の鍵を読み戻せる | src/services/unit_tests/key_store.rs |
| `should_refuse_second_admin_key_pair` | 管理者の鍵の組は1つだけ | src/services/unit_tests/key_store.rs |
| `should_list_newest_first_when_resets_are_recorded` | 再設定の記録は新しい順 | src/services/unit_tests/key_store.rs |
| `should_refuse_to_change_or_delete_reset_record` | 再設定の記録は変更も削除もできない | src/services/unit_tests/key_store.rs |

**合計**: 8件

### user_database.rs

ユーザーごとの暗号化したデータベース（作成・ログインで開く・パスワード変更・削除）のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `should_open_own_database_when_password_is_right` | 正しいパスワードで本人のデータベースを開ける | src/unit_tests/user_database.rs |
| `should_refuse_to_open_when_password_is_wrong` | パスワードが違うと開けない | src/unit_tests/user_database.rs |
| `should_keep_household_data_out_of_common_database_when_user_is_registered` | 登録したユーザーの家計簿のデータは共通ファイルに入らない | src/unit_tests/user_database.rs |
| `should_refuse_general_user_when_administrator_keys_are_missing` | 管理者の鍵がないと一般ユーザーは作れない | src/unit_tests/user_database.rs |
| `should_give_recovery_code_and_own_database_when_admin_registers` | 管理者の登録で復旧コードと本人のデータベースができる | src/unit_tests/user_database.rs |
| `should_remove_side_files_and_ignore_missing_ones` | -wal / -shm も消し、ないファイルは無視する | src/unit_tests/user_database.rs |
| `should_open_with_new_password_only_when_password_is_changed` | パスワード変更後は新しいパスワードでだけ開ける | src/unit_tests/user_database.rs |
| `should_keep_sealed_keys_openable_when_admin_changes_password` | 管理者がパスワードを変えても封をした鍵を開ける | src/unit_tests/user_database.rs |
| `should_remove_database_file_when_user_is_deleted` | ユーザーを削除するとファイルも消える | src/unit_tests/user_database.rs |
| `should_keep_an_existing_file_when_a_new_user_would_get_its_id` | 既存のファイルの番号は新しいユーザーに使わない | src/unit_tests/user_database.rs |
| `should_refuse_to_open_when_the_database_file_is_missing` | ファイルがないときは作らずにエラー | src/unit_tests/user_database.rs |
| `should_find_only_user_database_files_when_the_folder_is_checked` | フォルダの中からユーザーのデータファイル (`<番号>.sqlite3` と移行中の `.moving`) だけを見つける | src/unit_tests/user_database.rs |
| `should_find_no_user_database_files_when_the_folder_does_not_exist` | フォルダがなければデータファイルはないと答える | src/unit_tests/user_database.rs |

**合計**: 13件

### legacy_database.rs

旧版の1つのデータベース（KakeiBonDB.sqlite3）からユーザーごとのファイルへの移行のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `should_copy_the_users_when_the_common_database_is_empty_and_an_older_one_exists` | 共通ファイルが空で旧ファイルがあれば、ユーザーを写す | src/unit_tests/legacy_database.rs |
| `should_not_copy_when_the_common_database_already_has_users` | 共通ファイルにユーザーがいれば写さない | src/unit_tests/legacy_database.rs |
| `should_do_nothing_when_there_is_no_older_database` | 旧ファイルがなければ何もしない | src/unit_tests/legacy_database.rs |
| `should_move_only_the_users_own_rows_when_they_log_in_the_first_time` | 初回ログインで本人の行だけを移す | src/unit_tests/legacy_database.rs |
| `should_refuse_a_general_user_when_the_administrator_has_not_logged_in` | 管理者がまだログインしていなければ一般ユーザーは断る | src/unit_tests/legacy_database.rs |
| `should_delete_the_older_database_only_when_every_user_has_moved` | 全員が移ったときだけ旧ファイルを消す | src/unit_tests/legacy_database.rs |
| `should_delete_the_older_unencrypted_backups_with_the_older_database` | 旧版の暗号化されていないバックアップも一緒に消す | src/unit_tests/legacy_database.rs |
| `should_do_nothing_when_the_user_has_already_moved` | 移行済みのユーザーには何もしない | src/unit_tests/legacy_database.rs |
| `should_leave_no_key_and_no_file_when_the_move_fails` | 移行に失敗したら鍵もファイルも残さない | src/unit_tests/legacy_database.rs |
| `should_move_the_users_rows_when_the_administrator_resets_their_password` | 管理者による再設定でも移す | src/unit_tests/legacy_database.rs |
| `should_leave_a_moved_users_file_alone_when_the_common_database_was_lost` | 共通ファイルを失っても移行済みのファイルは消さない | src/unit_tests/legacy_database.rs |
| `should_keep_an_older_database_put_back_after_every_user_has_moved` | 全員の移行後に戻された旧ファイルは消さない | src/unit_tests/legacy_database.rs |
| `should_drop_the_rows_of_a_user_deleted_before_moving` | 移行前に削除したユーザーの行は旧ファイルからも消す | src/unit_tests/legacy_database.rs |
| `should_accept_the_recovery_code_when_the_older_admin_name_has_surrounding_spaces` | 旧版の管理者名の前後に空白があっても復旧コードが使える | src/unit_tests/legacy_database.rs |
| `should_leave_no_file_when_a_reset_that_moves_the_user_fails_afterwards` | 移行を伴う再設定が後で失敗したらファイルを残さない | src/unit_tests/legacy_database.rs |
| `should_finish_the_rename_at_login_when_the_app_stopped_after_the_commit` | 確定後に止まった名前の変更は次のログインで終える | src/unit_tests/legacy_database.rs |
| `should_not_touch_the_moving_file_when_another_run_already_committed_the_key` | ほかの実行が鍵を確定済みなら作成中のファイルに触れない | src/unit_tests/legacy_database.rs |

**合計**: 17件

### services/auth.rs

認証サービス（ユーザー登録・ログイン）のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_register_admin_user` | 管理者ユーザー登録テスト | src/services/unit_tests/auth.rs |
| `test_authenticate_user_success` | 認証成功テスト | src/services/unit_tests/auth.rs |
| `test_authenticate_user_wrong_password` | 間違ったパスワードでの認証失敗 | src/services/unit_tests/auth.rs |
| `test_authenticate_user_nonexistent` | 存在しないユーザーでの認証失敗 | src/services/unit_tests/auth.rs |
| `test_has_users_empty` | 空DBでのユーザー存在確認 | src/services/unit_tests/auth.rs |
| `test_has_users_with_user` | ユーザー存在時の確認 | src/services/unit_tests/auth.rs |
| `test_password_is_hashed` | パスワードがハッシュ化されていることを確認 | src/services/unit_tests/auth.rs |
| `test_admin_role_assigned` | 管理者ロールの割り当て確認 | src/services/unit_tests/auth.rs |
| `test_multiple_authentication_attempts` | 複数回の認証試行 | src/services/unit_tests/auth.rs |
| `test_special_characters_in_credentials` | 認証情報の特殊文字テスト | src/services/unit_tests/auth.rs |
| `test_unicode_credentials` | 認証情報のUnicodeテスト | src/services/unit_tests/auth.rs |
| `test_role_constants_values` | ロール定数の値確認 | src/services/unit_tests/auth.rs |
| `test_role_constants_uniqueness` | ロール定数の一意性確認 | src/services/unit_tests/auth.rs |
| `invalid_credentials_maps_to_auth_invalid_credentials_code` | `AuthError::InvalidCredentials` → `ApiError { code: "auth_invalid_credentials" }` (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs |
| `database_error_maps_to_database_code` | `AuthError::DatabaseError` → `ApiError { code: "database" }` (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs |
| `security_error_maps_to_validation_code_with_message` | `AuthError::SecurityError` → `ApiError { code: "validation" }` で message 保持 (PR14, Fable-5 #21) | src/services/unit_tests/auth.rs |
| `latent_l25_register_rejects_blank_username` | 初回登録で空・空白のみのユーザー名を拒否 (潜在監査 L25) | src/services/latent_audit/auth.rs |
| `latent_l25_register_rejects_overlong_username` | 初回登録で長すぎるユーザー名を拒否 (潜在監査 L25) | src/services/latent_audit/auth.rs |
| `latent_l25_register_duplicate_name_maps_to_duplicate_code` | 初回登録のユーザー名重複は生の UNIQUE エラーではなく `duplicate_name` (潜在監査 L25) | src/services/latent_audit/auth.rs |
| `latent_l26_admin_category_seed_failure_rolls_back_user` | 管理者登録で費目投入に失敗したら管理者を削除し、再セットアップ可能にする (潜在監査 L26) | src/services/latent_audit/auth.rs |
| `latent_l26_admin_none_account_failure_rolls_back_user_and_categories` | 指定なし口座の作成失敗で管理者と作成済みの費目を削除 (潜在監査 L26) | src/services/latent_audit/auth.rs |
| `latent_l26_register_user_seed_failure_rolls_back_user` | 一般ユーザー登録で投入に失敗したらユーザーを削除 (潜在監査 L26) | src/services/latent_audit/auth.rs |
| `latent_scan2_c1_register_does_not_keep_surrounding_whitespace` | セットアップで前後に空白のあるユーザー名を保存せず、見た目どおりの名前でログインできる (潜在スキャン scan2-C1) | src/services/latent_audit/auth.rs |
| `latent_scan2_c1_register_rejects_surrounding_whitespace` | `register_admin_user` / `register_user` は前後に空白のあるユーザー名を拒否 (潜在スキャン scan2-C1) | src/services/latent_audit/auth.rs |
| `latent_scan2_c1_login_falls_back_to_trimmed_name` | 前後に空白を付けてログインしても空白を除いた名前で認証でき、旧版で空白付きで保存された名前も完全一致でログインできる (潜在スキャン scan2-C1) | src/services/latent_audit/auth.rs |
| `should_report_the_common_database_missing_when_user_files_exist_without_users` | ユーザーがいないのにデータファイルがあると、共通ファイルがないと判定する | src/services/unit_tests/auth.rs |
| `should_not_report_the_common_database_missing_when_users_exist` | ユーザーがいれば、共通ファイルがないとは判定しない | src/services/unit_tests/auth.rs |
| `should_refuse_admin_registration_when_the_common_database_is_missing` | 共通ファイルがないときは管理者の登録を断る | src/services/unit_tests/auth.rs |

**合計**: 28件

### services/user_management.rs

ユーザー管理サービス（CRUD操作）のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_register_general_user` | 一般ユーザー登録テスト | src/services/unit_tests/user_management.rs |
| `test_update_general_user` | 一般ユーザー更新テスト | src/services/unit_tests/user_management.rs |
| `test_update_general_user_username_only` | ユーザー名のみ更新 | src/services/unit_tests/user_management.rs |
| `test_update_general_user_password_only` | `_with_password` 経由でパスワードのみ更新 (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_username_and_password` | `_with_password` 経由でユーザー名とパスワードを 1 tx で更新 (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_admin_user` | 管理者ユーザー更新テスト | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_username_only` | 管理者のユーザー名のみ更新 | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_password_only` | `_with_password` 経由で管理者のパスワードのみ更新 (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_username_and_password` | 管理者のユーザー名とパスワードを 1 tx で更新 (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_delete_general_user` | 一般ユーザー削除テスト | src/services/unit_tests/user_management.rs |
| `test_cannot_delete_admin_user` | 管理者ユーザー削除の防止 | src/services/unit_tests/user_management.rs |
| `test_duplicate_username` | 重複ユーザー名のエラー | src/services/unit_tests/user_management.rs |
| `test_list_users` | ユーザー一覧取得テスト | src/services/unit_tests/user_management.rs |
| `test_register_general_user_accepts_max_chars_of_multibyte_name` | USERS.NAME 長制約は文字数 (byte 数ではない) — MAX_NAME_LEN 分の多バイト文字を受理 (issue #37) | src/services/unit_tests/user_management.rs |
| `test_register_general_user_rejects_over_max_chars_of_multibyte_name` | 登録時に MAX_NAME_LEN+1 の多バイト文字を拒否 (issue #37) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_with_password_rejects_wrong_old_password` | 現在パスワード誤り → `OldPasswordIncorrect`。ハッシュ・ユーザー名とも未変更 (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_with_password_rename_only_rejects_wrong_old_password` | 改名専用分岐でも `OldPasswordIncorrect` に統一 (CodeRabbit on #123) | src/services/unit_tests/user_management.rs |
| `test_update_admin_user_with_password_rejects_wrong_old_password` | 管理者版: 現在パスワード誤り → `OldPasswordIncorrect`。ハッシュ未変更 (Fable-5 #1/#5) | src/services/unit_tests/user_management.rs |
| `test_update_general_user_rejects_over_max_chars_of_multibyte_name` | 改名時に MAX_NAME_LEN+1 の多バイト文字を拒否 (issue #37) | src/services/unit_tests/user_management.rs |
| `should_set_the_new_password_when_an_administrator_resets_a_general_user` | 管理者が一般ユーザーの現在のパスワードなしで新しいパスワードを設定できる。古いパスワードは使えなくなり、UPDATE_DT も記録される (潜在監査 L23) | src/services/unit_tests/user_management.rs |
| `should_rename_and_set_the_password_together_when_a_new_username_is_given` | 再設定と一緒に渡した新しいユーザー名は同じトランザクションで保存される (潜在監査 L23) | src/services/unit_tests/user_management.rs |
| `should_keep_the_old_password_when_the_new_username_is_taken` | 使用中のユーザー名 → `DuplicateUsername`。パスワードも変わらない (潜在監査 L23) | src/services/unit_tests/user_management.rs |
| `should_refuse_when_the_target_is_the_administrator` | 再設定は一般ユーザーだけ。管理者 → `InvalidRole`、パスワードは変わらない (潜在監査 L23) | src/services/unit_tests/user_management.rs |
| `should_record_the_reset_and_keep_the_data_openable_when_an_administrator_resets` | 管理者の再設定は、管理者に封をした写しから鍵を開けて新しいパスワードで包み直す。新しいパスワードで本人の金庫が開き、本人への通知日時と記録(誰が・誰の)が残る。暗号化済みの値があっても止めない | src/services/unit_tests/user_management.rs |
| `should_set_admin_password_when_recovery_code_is_right` | 管理者の復旧コードで新しいパスワードを設定できる。違うコードや管理者でない名前は `RecoveryCodeIncorrect`。小文字や前後の空白も受け付け、管理者の金庫と秘密の鍵が新しいパスワードで開き、記録が残る | src/services/unit_tests/user_management.rs |
| `should_reset_when_an_encrypted_column_exists_but_the_user_has_no_value_in_it` | 暗号化項目にあるのが本人の NULL や他のユーザーの値だけなら、再設定は止めない (潜在監査 L23) | src/services/unit_tests/user_management.rs |
| `should_map_encrypted_data_present_to_its_own_api_code_when_converted` | `EncryptedDataPresent` は ApiError の `password_reset_encrypted_data` コードになる (潜在監査 L23) | src/services/unit_tests/user_management.rs |
| `latent_m3_delete_user_removes_categories` | 一般ユーザー削除で CATEGORY1/2/3 と *_I18N も削除される (潜在監査 M3) | src/services/latent_audit/user_management.rs |
| `latent_m3_reused_user_id_gets_default_categories` | 削除済み USER_ID を再利用した新ユーザーは既定の費目を持ち、旧ユーザーの費目を引き継がない (潜在監査 M3) | src/services/latent_audit/user_management.rs |
| `latent_m13_create_rejects_blank_username` | 空 / 空白のみの名前でのユーザー作成を拒否 (潜在監査 M13) | src/services/latent_audit/user_management.rs |
| `latent_m13_update_rejects_blank_username` | 一般 / 管理者ユーザーの空白名への変更を拒否 (潜在監査 M13) | src/services/latent_audit/user_management.rs |
| `latent_scan2_c1_user_management_rejects_surrounding_whitespace` | 一般ユーザーの登録・改名で前後に空白のある名前を拒否 (潜在スキャン scan2-C1) | src/services/latent_audit/user_management.rs |
| `latent_scan2_c5_delete_last_general_user_is_refused` | 一般ユーザー 2 人のうち 1 人は削除できる。最後の 1 人の削除は `LastGeneralUser` で拒否され、行は残る (潜在スキャン scan2-C5) | src/services/latent_audit/user_management.rs |
| `should_record_the_current_admin_name_when_the_admin_renamed_after_login` | 記録の管理者名は、ログイン後に名前を変えても今の名前 | src/services/unit_tests/user_management.rs |
| `should_keep_the_reset_notice_when_the_user_saves_the_same_password` | 同じパスワードを保存しても再設定のお知らせは消えない | src/services/unit_tests/user_management.rs |

**合計**: 34件

### services/encryption.rs

暗号化サービス（フィールド暗号化・再暗号化）のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_register_encrypted_field` | 暗号化フィールド登録テスト | src/services/unit_tests/encryption.rs |
| `test_encrypt_decrypt_field` | フィールドの暗号化・復号化テスト | src/services/unit_tests/encryption.rs |
| `test_re_encrypt_user_data` | ユーザーデータの再暗号化テスト | src/services/unit_tests/encryption.rs |
| `test_decrypt_with_wrong_password_fails` | 間違ったパスワードでの復号化失敗 | src/services/unit_tests/encryption.rs |
| `test_re_encrypt_user_data_preserves_per_row_plaintext` | 複数行の再暗号化で各行の平文が保持される (Fable-5 #14) | src/services/unit_tests/encryption.rs |
| `test_encrypt_uses_per_user_salt_not_user_id` | 同じ password/plaintext でもユーザーごとに ciphertext が異なる (Fable-5 #15) | src/services/unit_tests/encryption.rs |
| `test_encrypt_decrypt_salt_survives_service_reconstruction` | salt を DB から再取得するため、新しい service インスタンスで round-trip が成立 (Fable-5 #15) | src/services/unit_tests/encryption.rs |
| `test_encrypt_errors_when_user_missing` | USERS 行が無い場合は user_id 由来 salt に fallback せずエラー (Fable-5 #15) | src/services/unit_tests/encryption.rs |
| `test_register_encrypted_field_rejects_ineligible_fields` | USERS・ユーザー別でないテーブル・TEXT 以外/存在しないカラム・ビュー・WITHOUT ROWID テーブル・ROWID 列を宣言したテーブル・平文が既に入っているカラムの登録を拒否。カラム名は大文字小文字を区別しない (潜在監査 L27) | src/services/unit_tests/encryption.rs |
| `latent_l27_password_change_survives_plaintext_column_registration` | USERS.NAME の登録を試みた後もパスワード変更が成功する (潜在監査 L27) | src/services/latent_audit/encryption.rs |
| `latent_l27_password_change_survives_non_text_column_registration` | INTEGER カラムの登録を試みた後もパスワード変更が成功する (潜在監査 L27) | src/services/latent_audit/encryption.rs |
| `should_fail_to_decrypt_when_a_value_is_copied_to_another_row` | 別の行に写した暗号文は復号に失敗する (Devin セキュリティレビュー 3回目) | src/services/unit_tests/encryption.rs |
| `should_fail_to_decrypt_when_a_value_is_copied_to_another_column` | 別の列に写した暗号文は復号に失敗する (Devin セキュリティレビュー 3回目) | src/services/unit_tests/encryption.rs |
| `should_decrypt_when_table_and_column_names_differ_only_in_case` | テーブル名・列名の大文字小文字の違いは関連データに影響しない | src/services/unit_tests/encryption.rs |

**合計**: 14件

### services/account.rs

口座管理サービスのテスト。empty-name/duplicate-code 系の assertion は `ApiError { code: "validation" | "duplicate_code" }` に移行 (Fable-5 #23); 挙動は不変。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_add_account_rejects_empty_name` | 口座名が空のとき `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/unit_tests/account.rs |
| `test_add_account_rejects_whitespace_only_name` | 空白のみの口座名は `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/unit_tests/account.rs |
| `test_update_account_rejects_empty_name` | 更新で口座名が空のとき `ApiError { code: "validation" }` (Fable-5 #16, #23) | src/services/unit_tests/account.rs |
| `test_update_account_not_found_has_stable_code_and_entity` | 存在しない口座の更新は `ApiError { code: "not_found", entity: "account" }` (Fable-5 #23) | src/services/unit_tests/account.rs |
| `test_delete_account_not_found_has_stable_code_and_entity` | 存在しない口座の削除は `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/unit_tests/account.rs |
| `test_delete_account_rejected_when_referenced_as_from_account` | TRANSACTIONS_HEADER が FROM 側で参照中なら `ApiError { code: "in_use" }` で削除拒否（マスタ削除ロック） | src/services/unit_tests/account.rs |
| `test_delete_account_rejected_when_referenced_as_to_account` | TRANSACTIONS_HEADER が TO 側で参照中なら `ApiError { code: "in_use" }` で削除拒否（マスタ削除ロック） | src/services/unit_tests/account.rs |
| `test_delete_account_rejected_when_referenced_by_recurring_rule` | RECURRING_RULES が参照中なら `ApiError { code: "in_use" }` で削除拒否（マスタ削除ロック） | src/services/unit_tests/account.rs |
| `test_delete_account_ignores_other_users_references` | 他ユーザーの同一 ACCOUNT_CODE 参照は削除をブロックしない（コードはユーザースコープ、マスタ削除ロック） | src/services/unit_tests/account.rs |
| `test_delete_account_normalizes_input_before_in_use_check` | `"  cash  "` 入力は正規化されてから CHECK_IN_USE に流れ、ガードが発火する（マスタ削除ロック） | src/services/unit_tests/account.rs |
| `test_get_account_balances_as_of_self_transfer_nets_to_zero` | FROM == TO の残存 TRANSFER 行はダッシュボード残高で相殺され、残高が水増しされないこと (Fable-5 #20) | src/services/unit_tests/account.rs |
| `test_get_accounts_lists_only_own_accounts` | 管理者を含め、各ユーザーは自分の口座だけを一覧する (潜在監査 M4) | src/services/unit_tests/account.rs |
| `test_get_accounts_include_disabled` | 無効な口座は `include_disabled` 指定時だけ一覧に出る (潜在監査 M7) | src/services/unit_tests/account.rs |
| `test_delete_disabled_account_removes_row` | 未使用の無効口座も削除でき、行が消える (潜在監査 M7) | src/services/unit_tests/account.rs |
| `test_disable_account_allowed_while_referenced` | 取引が使用中の口座は削除できないが無効化・再有効化はできる (潜在監査 M7) | src/services/unit_tests/account.rs |
| `test_account_is_disabled_must_be_zero_or_one` | 無効フラグは追加・更新とも 0 / 1 のみ受け付ける (潜在監査 M7) | src/services/unit_tests/account.rs |
| `test_none_account_cannot_be_changed` | NONE (未指定) 口座は追加・編集・無効化・削除できない (潜在監査 M7) | src/services/unit_tests/account.rs |
| `test_get_account_balances_as_of_keeps_disabled_accounts_with_balance` | 残高が残っている無効口座はダッシュボードに `is_disabled` 付きで残る (潜在監査 M7) | src/services/unit_tests/account.rs |
| `latent_m4_admin_account_list_excludes_other_users_and_deleted` | 管理者に返す口座一覧は管理者自身の有効な口座だけ (潜在監査 M4) | src/services/latent_audit/account.rs |
| `test_add_account_accepts_max_chars_code` | 50 文字 (`MAX_ACCOUNT_CODE_LEN`) の口座コードは受け付けて保存される | src/services/unit_tests/account.rs |
| `test_add_account_rejects_over_max_chars_code` | 51 文字の口座コードは上限を示す `ApiError { code: "validation" }` で拒否され、保存されない | src/services/unit_tests/account.rs |
| `test_add_account_code_limit_counts_chars_not_bytes` | コードの上限はバイトではなく文字数で数える: 日本語 50 文字は通り、51 文字は拒否される | src/services/unit_tests/account.rs |
| `test_add_account_code_limit_applies_after_trim` | 前後の空白を取り除いてから文字数を数える | src/services/unit_tests/account.rs |
| `test_update_account_keeps_existing_over_limit_code` | 上限導入前に保存された 50 文字超の既存コードも `update_account` で編集できる | src/services/unit_tests/account.rs |

**合計**: 24件

### services/category.rs

カテゴリ管理サービス（3階層カテゴリのCRUD）のテスト。Tauri wrapper 境界で内部の `CategoryError` を `From<CategoryError>` により `ApiError { code, message, entity? }` へマッピング (Fable-5 #23)。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_populate_default_categories` | デフォルトカテゴリの登録 | src/services/unit_tests/category.rs |
| `test_get_category1_list` | 大カテゴリ一覧取得 | src/services/unit_tests/category.rs |
| `test_add_category2` | 中カテゴリ追加 | src/services/unit_tests/category.rs |
| `test_add_category2_duplicate_name` | 中カテゴリの重複名エラー | src/services/unit_tests/category.rs |
| `test_add_category3` | 小カテゴリ追加 | src/services/unit_tests/category.rs |
| `test_add_category3_duplicate_name` | 小カテゴリの重複名エラー | src/services/unit_tests/category.rs |
| `test_move_category2_order` | 中カテゴリの表示順変更 | src/services/unit_tests/category.rs |
| `test_move_category3_order` | 小カテゴリの表示順変更 | src/services/unit_tests/category.rs |
| `test_update_category2` | 中カテゴリ更新 | src/services/unit_tests/category.rs |
| `test_update_category3` | 小カテゴリ更新 | src/services/unit_tests/category.rs |
| `test_update_category2_duplicate_name` | 中カテゴリの重複名更新エラー | src/services/unit_tests/category.rs |
| `test_move_category2_boundary` | 中カテゴリの境界値移動テスト | src/services/unit_tests/category.rs |
| `test_get_category_for_edit` | 編集用カテゴリ情報取得 | src/services/unit_tests/category.rs |
| `test_get_category2_for_edit_returns_not_found_for_missing` | 消失した中カテゴリ編集取得は NotFound を返す (Fable-5 #6) | src/services/unit_tests/category.rs |
| `test_get_category3_for_edit_returns_not_found_for_missing` | 消失した小カテゴリ編集取得は NotFound を返す (Fable-5 #6) | src/services/unit_tests/category.rs |
| `test_disable_category2_returns_not_found_for_missing` | 消失した中カテゴリ論理削除は NotFound を返す (Fable-5 #7) | src/services/unit_tests/category.rs |
| `test_disable_category3_returns_not_found_for_missing` | 消失した小カテゴリ論理削除は NotFound を返す (Fable-5 #7) | src/services/unit_tests/category.rs |
| `test_disable_category2_succeeds_with_no_children` | 子カテゴリなしの中カテゴリ論理削除は成功する（子スイープは0件許容） | src/services/unit_tests/category.rs |
| `not_found_maps_to_not_found_code_with_category_entity` | `CategoryError::NotFound` → `ApiError { code: "not_found", entity: "category" }` (Fable-5 #23) | src/services/unit_tests/category.rs |
| `duplicate_name_maps_to_duplicate_name_code_with_category_entity` | `CategoryError::DuplicateName(_)` → `ApiError { code: "duplicate_name", entity: "category" }` (Fable-5 #23) | src/services/unit_tests/category.rs |
| `validation_preserves_message_and_omits_entity` | `CategoryError::Validation(msg)` → `ApiError { code: "validation" }` で message を保持 (Fable-5 #23) | src/services/unit_tests/category.rs |
| `database_error_maps_to_database_code` | `CategoryError::DatabaseError(_)` → `ApiError { code: "database" }` (Fable-5 #23) | src/services/unit_tests/auth.rs |
| `test_get_category_tree_groups_children_under_parent` | 3-flat-queries + HashMap grouping で cat1→cat2→cat3 の親子関係が正しく組み上がる regression pin (PR11, Fable-5 #31) | src/services/unit_tests/category.rs |
| `test_get_category_tree_preserves_display_order` | move_category2_up で並び替えた cat2 の DISPLAY_ORDER が flat-query grouping 後も維持されること (PR11, Fable-5 #31) | src/services/unit_tests/category.rs |
| `test_get_category_tree_all_includes_disabled_flags` | `get_category_tree_all` は disabled 行を含め `is_disabled` フィールド付きで返す (PR11, Fable-5 #31)。反面 `get_category_tree` は disabled 行を除外する対比も同時にチェック | src/services/unit_tests/category.rs |
| `latent_m8_enable_category2_restores_cascaded_category3` | 非表示にした中分類を表示に戻すと、一緒に非表示になった小分類も戻る (潜在監査 M8) | src/services/latent_audit/category.rs |
| `latent_l19_enable_missing_category2_returns_not_found` | 存在しない中分類の表示復帰は not_found (潜在監査 L19、中分類の表示復帰のみ) | src/services/latent_audit/category.rs |
| `latent_m8_enable_already_enabled_category2_keeps_hidden_children` | 表示中の中分類への表示復帰は何もせず、個別に非表示にした小分類は非表示のまま (潜在監査 M8) | src/services/latent_audit/category.rs |
| `latent_scan2_m6_enable_category2_restores_individually_hidden_category3` | 仕様として受容: 中分類を非表示にする前に個別に非表示にしていた小分類も、中分類を再表示すると表示に戻る。ユーザーマニュアルに記載 (潜在スキャン scan2-M6) | src/services/latent_audit/category.rs |
| `latent_l18_update_missing_category2_returns_not_found` | 存在しない中分類の名前変更は成功扱いにせず not_found (潜在監査 L18) | src/services/latent_audit/category.rs |
| `latent_l18_update_missing_category3_returns_not_found` | 存在しない小分類の名前変更は not_found (潜在監査 L18) | src/services/latent_audit/category.rs |
| `latent_l18_add_category2_is_atomic_on_i18n_failure` | i18n の追加失敗で中途半端な中分類が残らない (追加を単一トランザクションで実行、潜在監査 L18) | src/services/latent_audit/category.rs |
| `latent_l19_move_missing_category2_returns_not_found` | 存在しない中分類の移動は生の RowNotFound ではなく not_found (潜在監査 L19) | src/services/latent_audit/category.rs |
| `latent_l19_move_missing_category3_returns_not_found` | 存在しない小分類の移動は not_found (潜在監査 L19) | src/services/latent_audit/category.rs |
| `latent_l19_enable_missing_category3_returns_not_found` | 存在しない小分類の再表示は not_found (潜在監査 L19) | src/services/latent_audit/category.rs |
| `latent_l20_category3_code_unique_across_category2_parents` | C2_E_1 と C2_E_11 の配下で小分類コードが衝突しない (親コード全体から生成しユーザー内で一意、潜在監査 L20) | src/services/latent_audit/category.rs |
| `latent_l20_add_category2_empty_category1_code_does_not_panic` | 空の費目1コードはパニックせず拒否 (潜在監査 L20) | src/services/latent_audit/category.rs |
| `latent_l20_add_category2_multibyte_category1_code_does_not_panic` | 存在しないマルチバイトの費目1コードはパニックせず拒否 (潜在監査 L20) | src/services/latent_audit/category.rs |
| `latent_l20_add_category3_multibyte_category1_code_does_not_panic` | 存在しないマルチバイトの費目1配下への小分類追加はパニックせず拒否 (潜在監査 L20) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_move_up_skips_hidden_sibling` | A・非表示の B・C の並びで、C の「↑」1 回で非表示の B を飛ばして A の上に移る (潜在スキャン scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_move_down_skips_hidden_sibling` | A・非表示の B・C の並びで、A の「↓」1 回で非表示の B を飛ばして C の下に移る (潜在スキャン scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_move_down_past_only_hidden_siblings_is_noop` | 表示中で最後の中分類 (後ろは非表示だけ) の「↓」では何も変わらず、順番の数字も変わらない (潜在スキャン scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m5_category3_moves_skip_hidden_sibling` | 小分類の「↑」「↓」も同じく非表示の兄弟を飛ばす (潜在スキャン scan2-M5) | src/services/latent_audit/category.rs |
| `latent_scan2_m3_detail_list_shows_renamed_category_names` | 入出金の明細一覧に、大分類の名前と、変更後の中分類・小分類の名前が表示言語 (日本語・英語) で出る。言語別の名前が無い言語では基本名になる (潜在スキャン scan2-M3) | src/services/latent_audit/category.rs |
| `latent_scan2_m8_transaction_list_category1_follows_language` | 入出金一覧の大分類が表示言語の名前 (支出 / Expense) になり、その言語の行が無いときは基本名になる (潜在スキャン scan2-M8) | src/services/latent_audit/category.rs |

**合計**: 45件

### services/manufacturer.rs

メーカー管理サービスのテスト。empty/duplicate 系のテスト名は `ApiError` 移行 (Fable-5 #23) に合わせ `_returns_validation_code` / `_returns_duplicate_name_code` にリネーム — 挙動は変わらず assertion の対象のみ変更。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_add_manufacturer` | メーカー追加テスト | src/services/unit_tests/manufacturer.rs |
| `test_update_manufacturer` | メーカー更新テスト | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer` | 未使用のメーカーは非表示ではなく行ごと削除される (潜在監査 M7) | src/services/unit_tests/manufacturer.rs |
| `test_delete_disabled_manufacturer_removes_row` | 未使用の無効メーカーも削除でき、行が消える (潜在監査 M7) | src/services/unit_tests/manufacturer.rs |
| `test_disable_manufacturer_allowed_while_referenced` | 商品が使用中のメーカーは削除できないが無効化はでき、商品側にメーカー名は残る (潜在監査 M7) | src/services/unit_tests/manufacturer.rs |
| `test_empty_manufacturer_name_returns_validation_code` | 空メーカー名は `ApiError { code: "validation" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_add_duplicate_manufacturer_returns_duplicate_name_code` | 重複は `ApiError { code: "duplicate_name", entity: "manufacturer" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_update_to_duplicate_manufacturer_name_returns_duplicate_name_code` | 重複への更新は `ApiError { code: "duplicate_name" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_update_missing_manufacturer_returns_not_found_code` | 存在しないメーカーの更新は `ApiError { code: "not_found", entity: "manufacturer" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_delete_missing_manufacturer_returns_not_found_code` | 存在しないメーカーの削除は `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/unit_tests/manufacturer.rs |
| `test_update_same_manufacturer_name` | 同じ名前への更新（許可） | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer_rejected_when_referenced_by_product` | PRODUCTS がメーカーを参照中なら `ApiError { code: "in_use", entity: "manufacturer" }` で削除拒否（マスタ削除ロック） | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer_rejected_when_only_disabled_products_reference` | IS_DISABLED=1 の商品でも参照とみなす（FK は残り、「無効表示」でも一覧に出るため、マスタ削除ロック） | src/services/unit_tests/manufacturer.rs |
| `test_delete_manufacturer_ignores_other_users_references` | 他ユーザーの同一 MANUFACTURER_ID 参照は削除をブロックしない（USER_ID スコープ、マスタ削除ロック） | src/services/unit_tests/manufacturer.rs |
| `latent_m6_readd_deleted_manufacturer_name_is_not_database_error` | 削除済みメーカーと同名の再登録で汎用 database エラーにならない (潜在監査 M6) | src/services/latent_audit/manufacturer.rs |
| `latent_m6_readd_disabled_manufacturer_name_revives_original_row` | 無効メーカーと同名の追加は元の行を有効化して再利用 (潜在監査 M6) | src/services/latent_audit/manufacturer.rs |
| `latent_m6_rename_onto_disabled_manufacturer_name_is_duplicate_name` | 無効メーカーの名前への変更は duplicate_name で拒否 (潜在監査 M6) | src/services/latent_audit/manufacturer.rs |

**合計**: 17件

### services/product.rs

商品管理サービスのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_add_product_without_manufacturer` | メーカーなしの商品追加 | src/services/unit_tests/product.rs |
| `test_add_product_with_manufacturer` | メーカーありの商品追加 | src/services/unit_tests/product.rs |
| `test_update_product` | 商品更新テスト | src/services/unit_tests/product.rs |
| `test_delete_product` | 未使用の商品は非表示ではなく行ごと削除される (潜在監査 M7) | src/services/unit_tests/product.rs |
| `test_delete_disabled_product_removes_row` | 未使用の無効商品も削除でき、行が消える (潜在監査 M7) | src/services/unit_tests/product.rs |
| `test_disable_product_allowed_while_referenced` | 明細が使用中の商品は削除できないが無効化はできる (潜在監査 M7) | src/services/unit_tests/product.rs |
| `test_empty_product_name` | 空商品名のエラー | src/services/unit_tests/product.rs |
| `test_manufacturer_deletion_rejected_while_product_references_it` | 商品が参照中はメーカー削除が `ApiError { code: "in_use", entity: "manufacturer" }` で拒否される — マスタ削除ロック導入で `test_manufacturer_deletion_sets_product_manufacturer_to_null` からリネーム（旧: 論理削除→CASCADE NULL の fallback） | src/services/unit_tests/product.rs |
| `test_add_product_rejects_foreign_manufacturer_id` | 他ユーザーの manufacturer_id で add は "Manufacturer not found" (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_add_product_rejects_nonexistent_manufacturer_id` | 存在しない manufacturer_id で add は "Manufacturer not found" (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_update_product_rejects_foreign_manufacturer_id` | 他ユーザーの manufacturer_id で update は "Manufacturer not found" (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_product_join_scopes_manufacturer_by_user_id` | PRODUCT_GET_* JOIN は他ユーザーの manufacturer 名を漏らさない (Fable-5 #13) | src/services/unit_tests/product.rs |
| `test_delete_product_rejected_when_referenced_by_transaction_detail` | TRANSACTIONS_DETAIL が商品を参照中なら `ApiError { code: "in_use", entity: "product" }` で削除拒否（TRANSACTIONS_HEADER.USER_ID 経由でスコープ、マスタ削除ロック） | src/services/unit_tests/product.rs |
| `test_delete_product_ignores_other_users_transaction_details` | 他ユーザーの明細参照は削除をブロックしない（TRANSACTIONS_HEADER.USER_ID でスコープ、マスタ削除ロック） | src/services/unit_tests/product.rs |
| `test_search_products_escapes_percent_metacharacter` | オートコンプリート検索で `"100%ジ"` が「果汁100%ジュース」だけにマッチし「果汁100リンゴジュース」にマッチしないこと — `%` をエスケープし `LIKE ? ESCAPE '\'` を併用 (Fable-5 #23) | src/services/unit_tests/product.rs |
| `test_search_products_escapes_underscore_metacharacter` | オートコンプリート検索で `"A_1"` が literal "A_1" だけにマッチし "AB1" にマッチしないこと — `_` をエスケープ (Fable-5 #23) | src/services/unit_tests/product.rs |
| `latent_m6_readd_deleted_product_name_is_not_database_error` | 削除済み商品と同名の再登録で汎用 database エラーにならない (潜在監査 M6) | src/services/latent_audit/product.rs |
| `latent_m6_readd_disabled_product_name_revives_original_row` | 無効商品と同名の追加は元の行 (同じ PRODUCT_ID) を有効化して再利用 (潜在監査 M6) | src/services/latent_audit/product.rs |
| `latent_m6_rename_onto_disabled_product_name_is_duplicate_name` | 無効商品の名前への変更は duplicate_name で拒否 (潜在監査 M6) | src/services/latent_audit/product.rs |
| `test_search_products_empty_query_lists_products` | 検索語が空 (空白のみを含む) でも商品を返し、品名欄にカーソルが入った時点で候補を出せる (旧仕様「空なら何も返さない」を置き換え) | src/services/unit_tests/product.rs |
| `test_suggest_products_ranks_selected_category_then_used_then_unused` | 候補の並び: 選んだ分類の明細で使った商品、それ以外で使った商品 (いずれも最近使った順)、一度も使っていない商品 (商品名順) | src/services/unit_tests/product.rs |
| `test_suggest_products_without_category_ranks_by_recent_use` | 分類の指定がなければ、使った商品を最近使った順、続いて未使用の商品を商品名順に並べる | src/services/unit_tests/product.rs |
| `test_suggest_products_category3_must_match_when_given` | 小分類を選んでいれば小分類も一致した使用だけが 1 段目、中分類だけなら中分類が一致した使用が 1 段目 | src/services/unit_tests/product.rs |
| `test_suggest_products_uses_the_latest_use_of_each_product` | 何度も使った商品は最後に使った日で並べる | src/services/unit_tests/product.rs |
| `test_suggest_products_query_filters_and_keeps_the_ranking` | 入力した文字で候補を絞り込み、並びは同じルールのまま | src/services/unit_tests/product.rs |
| `test_suggest_products_counts_typed_details_with_the_same_name` | 商品と紐づかない手入力の明細も、品名が商品名と完全一致すればその商品の使用として数える (部分一致は数えない) | src/services/unit_tests/product.rs |
| `test_suggest_products_typed_detail_linked_elsewhere_is_not_counted_twice` | ある商品に紐づいた明細は、品名が同じ別の商品の使用としては数えない | src/services/unit_tests/product.rs |
| `test_suggest_products_returns_at_most_20` | 候補は最大 20 件 | src/services/unit_tests/product.rs |

**合計**: 28件

### services/shop.rs

店舗管理サービスのテスト。empty/duplicate 系のテスト名は `ApiError` 移行 (Fable-5 #23) に合わせ `_returns_validation_code` / `_returns_duplicate_name_code` にリネーム — 挙動は変わらず assertion の対象のみ変更。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_add_shop` | 店舗追加テスト | src/services/unit_tests/shop.rs |
| `test_update_shop` | 店舗更新テスト | src/services/unit_tests/shop.rs |
| `test_delete_shop` | 未使用の店舗は非表示ではなく行ごと削除される (潜在監査 M7) | src/services/unit_tests/shop.rs |
| `test_delete_disabled_shop_removes_row` | 未使用の無効店舗も削除でき、行が消える (潜在監査 M7) | src/services/unit_tests/shop.rs |
| `test_shop_is_disabled_must_be_zero_or_one` | 無効フラグは追加・更新とも 0 / 1 のみ受け付ける (それ以外は validation エラー) (潜在監査 M7) | src/services/unit_tests/shop.rs |
| `test_disable_shop_allowed_while_referenced` | 取引が使用中の店舗は削除できないが無効化・再有効化はできる (潜在監査 M7) | src/services/unit_tests/shop.rs |
| `test_empty_shop_name_returns_validation_code` | 空店舗名は `ApiError { code: "validation" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_add_duplicate_shop_returns_duplicate_name_code` | 重複は `ApiError { code: "duplicate_name", entity: "shop" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_update_to_duplicate_shop_name_returns_duplicate_name_code` | 重複への更新は `ApiError { code: "duplicate_name" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_update_missing_shop_returns_not_found_code` | 存在しない店舗の更新は `ApiError { code: "not_found", entity: "shop" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_delete_missing_shop_returns_not_found_code` | 存在しない店舗の削除は `ApiError { code: "not_found" }` (Fable-5 #23) | src/services/unit_tests/shop.rs |
| `test_update_same_shop_name` | 同じ名前への更新（許可） | src/services/unit_tests/shop.rs |
| `test_delete_shop_rejected_when_referenced_by_transaction` | TRANSACTIONS_HEADER が店舗を参照中なら `ApiError { code: "in_use", entity: "shop" }` で削除拒否（マスタ削除ロック） | src/services/unit_tests/shop.rs |
| `test_delete_shop_rejected_when_referenced_by_recurring_rule` | RECURRING_RULES が店舗を参照中なら `ApiError { code: "in_use" }` で削除拒否（マスタ削除ロック） | src/services/unit_tests/shop.rs |
| `test_delete_shop_ignores_other_users_references` | 他ユーザーの同一 SHOP_ID 参照は削除をブロックしない（USER_ID スコープ、マスタ削除ロック） | src/services/unit_tests/shop.rs |
| `latent_h6_readd_deleted_shop_name_is_not_database_error` | 削除済み店舗と同名の再登録で汎用 database エラーにならない (潜在監査 H6) | src/services/latent_audit/shop.rs |
| `latent_h6_readd_disabled_shop_name_revives_original_row` | 無効店舗と同名の再登録は元の行を復活させる (同じ SHOP_ID、メモは新しい値) (潜在監査 H6) | src/services/latent_audit/shop.rs |
| `latent_h6_rename_onto_disabled_shop_name_is_duplicate_name` | 無効店舗の名前への変更は duplicate_name で拒否 (潜在監査 H6) | src/services/latent_audit/shop.rs |
| `latent_h6_insert_unique_violation_maps_to_duplicate_name` | 重複チェックをすり抜けた add_shop の INSERT が UNIQUE 違反になった場合 duplicate_name を返す (潜在監査 H6) | src/services/latent_audit/shop.rs |

**合計**: 19件

### services/transaction.rs

取引管理サービスのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_save_transaction_header_with_tax_excluded` | 税抜取引ヘッダー保存 | src/services/unit_tests/transaction.rs |
| `test_save_transaction_header_with_tax_included` | 税込取引ヘッダー保存 | src/services/unit_tests/transaction.rs |
| `test_update_transaction_header_tax_type` | 取引ヘッダーの税種別更新 | src/services/unit_tests/transaction.rs |
| `test_default_tax_type_is_excluded` | デフォルト税種別が税抜であることを確認 | src/services/unit_tests/transaction.rs |
| `test_tax_type_validation_values` | 税種別の有効値確認 | src/services/unit_tests/transaction.rs |
| `test_get_transactions_end_date_includes_boundary_day` | 終了日フィルタが同日タイムスタンプを含むこと (bare 'YYYY-MM-DD' を 23:59:59 に正規化) | src/services/unit_tests/transaction.rs |
| `test_get_transactions_keyword_matches_header_and_detail_memo` | キーワードがヘッダー/明細のメモテキストで部分一致すること | src/services/unit_tests/transaction.rs |
| `test_update_detail_memo_does_not_corrupt_shared_header_memo` | 明細メモ編集が MEMO_ID を共有するヘッダーメモを破壊しないこと | src/services/unit_tests/transaction.rs |
| `test_delete_detail_preserves_memo_still_referenced_by_header` | ヘッダーが参照中の memo は明細削除で残ること | src/services/unit_tests/transaction.rs |
| `test_update_detail_memo_updates_in_place_when_not_shared` | 単独参照メモは in-place update のままであること | src/services/unit_tests/transaction.rs |
| `test_delete_detail_removes_orphaned_memo` | 単独参照メモは明細削除で MEMOS 行も削除されること | src/services/unit_tests/transaction.rs |
| `test_clear_detail_memo_does_not_delete_memo_still_used_by_header` | 共有中の明細メモをクリアしてもヘッダー側の memo 行が残ること | src/services/unit_tests/transaction.rs |
| `test_update_detail_memo_does_not_corrupt_recurring_rule_memo` | 明細メモ編集が繰り返しルールと共有するメモを破壊しないこと | src/services/unit_tests/transaction.rs |
| `test_delete_detail_preserves_memo_still_referenced_by_recurring_rule` | 繰り返しルールが参照中の memo は明細削除で残ること | src/services/unit_tests/transaction.rs |
| `test_clear_detail_memo_succeeds_under_foreign_keys_on` | 明細メモのクリアが MEMOS 外部キーに違反しないこと | src/services/unit_tests/transaction.rs |
| `test_add_detail_rejects_foreign_transaction_id` | 他ユーザーの transaction_id で明細追加は NotFound を返す (Fable-5 #12) | src/services/unit_tests/transaction.rs |
| `test_add_detail_rejects_nonexistent_transaction_id` | 存在しない transaction_id で明細追加は NotFound を返す (Fable-5 #12) | src/services/unit_tests/transaction.rs |
| `not_found_maps_to_not_found_code_with_transaction_entity` | TransactionError::NotFound が ApiError::not_found("transaction") にマッピングされること (PR2b) | src/services/unit_tests/transaction.rs |
| `validation_preserves_message_and_omits_entity` | TransactionError::ValidationError が ApiError::CODE_VALIDATION に変換され、メッセージが保持されること (PR2b) | src/services/unit_tests/category.rs |
| `database_error_maps_to_database_code` | TransactionError::DatabaseError が ApiError::CODE_DATABASE に変換されること (PR2b) | src/services/unit_tests/auth.rs |
| `field_needle_message_survives_conversion_for_frontend_routing` | 2 つのフィールド needle (`"Item name must be"` / `"Memo must be"`) が変換後もそのまま先頭に残り、フロントの `startsWith` ルーティングを維持できること (PR2b) | src/services/unit_tests/recurring.rs |
| `test_find_matching_pattern_preserves_user_half_up_when_settings_match` | 端数なしの伝票 (500円 × 10% = 550円) で `HALF_UP + EXCLUDED` を保存している場合、一括再計算で FLOOR に無言で書き換えられないこと (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_find_matching_pattern_preserves_user_ceil_when_settings_match` | `UP + EXCLUDED` にも同じ保証 (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_find_matching_pattern_falls_back_to_priority_when_preferred_mismatches` | 現在設定で `target_total` を再現できない場合、優先順 PATTERNS 探索へフォールバック (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_find_matching_pattern_returns_none_when_no_pattern_fits` | どの組み合わせも `target_total` を再現できない場合は `None`、呼び出し側は設定列でなく TOTAL_AMOUNT を上書き (Fable-5 #2) | src/services/unit_tests/transaction.rs |
| `test_save_header_rejects_invalid_tax_included_type` | `save_transaction_header` が `{TAX_INCLUDED, TAX_EXCLUDED}` 以外の `tax_included_type` を拒否し、無効値が `find_matching_pattern` の「優先設定を先に確認する判定」に流れて残らないこと (#125 の CodeRabbit 指摘) | src/services/unit_tests/transaction.rs |
| `test_update_header_rejects_invalid_tax_included_type` | 更新入口にも同じガード (#125 の CodeRabbit 指摘) | src/services/unit_tests/transaction.rs |
| `test_save_header_rejects_transfer_from_equals_to` | `save_transaction_header` が FROM == TO の TRANSFER を拒否し、ダッシュボード残高の水増しを防ぐ (Fable-5 #20) | src/services/unit_tests/transaction.rs |
| `test_update_header_rejects_transfer_from_equals_to` | 更新入口にも同じガード (Fable-5 #20) | src/services/unit_tests/transaction.rs |
| `test_save_header_rejects_missing_account_when_category_needs_it` | `save_transaction_header` は、出金元のない支出・入金先のない収入・どちらかが欠けた振替を `account_required` で拒否し、隠れた NONE 口座に金額が計上されないようにする | src/services/unit_tests/transaction.rs |
| `test_update_header_rejects_missing_account_when_category_needs_it` | 更新入口にも同じ `account_required` の確認 | src/services/unit_tests/transaction.rs |
| `test_update_header_accepts_income_when_only_to_account_is_given` | 入金先があり出金元が NONE の収入は保存できる (必須なのは大分類が使う側だけ) | src/services/unit_tests/transaction.rs |
| `test_confirm_scheduled_rejects_missing_account_when_category_needs_it` | 大分類が使う口座のない予定ヘッダー (口座の必須チェックより前に保存されたもの) の確定を `account_required` で拒否し、予定のまま残す | src/services/unit_tests/transaction.rs |
| `test_save_header_failure_rolls_back_memo_insert_in_same_tx` | tx 内 HEADER insert 失敗 (ローカル `RAISE(FAIL)` トリガー) で MEMO insert も同 tx でロールバック、MEMOS 空を確認 (Fable-5 #6) | src/services/unit_tests/transaction.rs |
| `test_save_header_dedupes_memo_text_across_multiple_saves` | 同じ memo 本文で 2 回 save → MEMOS 1 行のみ、MEMO_ID 共有 (tx-based helper 再利用の dedup 副次効果、Fable-5 #6) | src/services/unit_tests/transaction.rs |
| `test_add_detail_dedupes_memo_text_across_multiple_adds` | `add_transaction_detail` が同一ユーザーの同一メモ本文で既存 MEMOS 行を再利用。重複行なし、両明細で MEMO_ID 共有 (Fable-5 #7) | src/services/unit_tests/transaction.rs |
| `test_add_detail_reuses_memo_shared_with_header` | 親ヘッダーの MEMO_ID と同じ本文で detail 追加すると同じ MEMO_ID を再利用。update の「共有メモ」経路が add 側からも到達可能に (Fable-5 #7) | src/services/unit_tests/transaction.rs |
| `test_add_detail_failure_rolls_back_memo_insert_in_same_tx` | DETAIL_INSERT 内の FK 失敗 (`(USER_ID, CATEGORY1_CODE) → CATEGORY1` が未 seed) で MEMO insert も同 tx でロールバック、MEMOS 空を確認 (Fable-5 #7) | src/services/unit_tests/transaction.rs |
| `transfer_same_account_maps_to_stable_wire_code_and_omits_entity` | `TransactionError::TransferSameAccount` が `ApiError { code: "transfer_same_account", entity: None }` に変換される wire contract を固定。将来のリファクタで generic な `validation` フォールバックへ無言で退化させないための pin (#127 の CodeRabbit 指摘) | src/services/unit_tests/transaction.rs |
| `latent_h5_included_header_total_sums_amount_including_tax` | 税込ヘッダーの合計 = SUM(AMOUNT_INCLUDING_TAX) (潜在監査 H5) | src/services/latent_audit/transaction.rs |
| `latent_h5_compute_recommended_total_honours_included_header` | `compute_recommended_total` がヘッダーの TAX_INCLUDED_TYPE を考慮する (潜在監査 H5) | src/services/latent_audit/transaction.rs |
| `latent_h5_bulk_recalc_keeps_consistent_included_header` | 整合した税込ヘッダーを一括再計算が書き換えない (潜在監査 H5) | src/services/latent_audit/transaction.rs |
| `latent_l1_small_detail_with_zero_tax_is_still_grossed_up` | 税額が丸めで 0 円になる少額明細も税率単位で gross-up される (潜在監査 L1) | src/services/latent_audit/transaction.rs |
| `test_calculate_recommended_total_uses_amount_not_amount_including_tax` | 外税の合計は AMOUNT_INCLUDING_TAX に関係なく AMOUNT を gross-up (AMOUNT は常に税抜) | src/services/unit_tests/transaction.rs |
| `test_calculate_recommended_total_with_settings_included_derives_missing_rows` | 税込の合計で NULL / 0 の行を AMOUNT + TAX_RATE から導出 | src/services/unit_tests/transaction.rs |
| `latent_h4_bulk_recalc_keeps_total_without_details` | 明細なしヘッダーは一括再計算で TOTAL_AMOUNT を変更しない (潜在監査 H4) | src/services/latent_audit/transaction.rs |
| `latent_h4_compute_recommended_total_is_none_without_details` | 明細なしヘッダーの `compute_recommended_total` は None を返す (潜在監査 H4) | src/services/latent_audit/transaction.rs |
| `latent_m1_update_header_persists_is_scheduled` | ヘッダー更新で予定チェック (IS_SCHEDULED) が保存される (潜在監査 M1) | src/services/latent_audit/transaction.rs |
| `latent_m1_update_header_without_flag_keeps_is_scheduled` | `is_scheduled: None` のヘッダー更新は既存の値を保つ (潜在監査 M1) | src/services/latent_audit/transaction.rs |
| `latent_m1_invalid_is_scheduled_is_rejected` | 保存・更新で 0/1 以外の IS_SCHEDULED を拒否する (潜在監査 M1) | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_reverts_tax_settings_changed_by_recalc` | ロールバックで再計算が変えた税設定も元に戻る (潜在監査 M9) | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_keeps_edits_made_after_recalc` | 再計算が変えなかったヘッダーへの再計算後の編集はロールバックで上書きされない (潜在監査 M9) | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_keeps_edit_on_a_header_the_recalc_changed` | 再計算が変えた後にユーザーが編集したヘッダーは編集が残る (潜在監査 M9) | src/services/latent_audit/transaction.rs |
| `latent_m2_header_category1_change_keeps_details_consistent` | 明細があるヘッダーの大分類変更は拒否され (`Category1HasDetails`)、ヘッダーと明細は一致したまま (潜在監査 M2) | src/services/latent_audit/transaction.rs |
| `latent_m2_header_without_details_can_change_category1` | 明細のないヘッダーは大分類を変更できる (潜在監査 M2) | src/services/latent_audit/transaction.rs |
| `latent_m2_detail_category1_must_match_header` | ヘッダーと異なる大分類の明細は追加・編集できない (潜在監査 M2) | src/services/latent_audit/transaction.rs |
| `should_keep_the_change_journal_out_of_plain_files_when_totals_are_recalculated` | 再計算の変更記録はデータベースの中に保存し（バックアップ横に `.json` を作らない）、ロールバックもできる | src/services/latent_audit/transaction.rs |
| `latent_m9_restore_without_journal_is_rejected` | 変更記録の無いバックアップのロールバックは拒否され何も変更しない (潜在監査 M9) | src/services/latent_audit/transaction.rs |
| `latent_l4_restore_detaches_backup_when_update_fails` | 失敗したロールバック後に `recalc_backup` が ATTACH されたまま残らない (M9 でロールバックが ATTACH しなくなり解消、潜在監査 L4) | src/services/latent_audit/transaction.rs |
| `latent_m9_back_to_back_recalcs_keep_separate_journals` | 連続した一括再計算は別々のバックアップ・変更記録を使い、1 回目も取り消せる (潜在監査 M9) | src/services/latent_audit/transaction.rs |
| `latent_l2_save_header_rejects_foreign_shop_id` | 他ユーザーの SHOP_ID でのヘッダー保存を拒否 (潜在監査 L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_update_header_rejects_foreign_shop_id` | 他ユーザーの SHOP_ID へのヘッダー更新を拒否 (潜在監査 L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_add_detail_rejects_foreign_product_id` | 他ユーザーの PRODUCT_ID での明細追加を拒否 (潜在監査 L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_update_detail_rejects_foreign_product_id` | 他ユーザーの PRODUCT_ID への明細更新を拒否 (潜在監査 L2) | src/services/latent_audit/transaction.rs |
| `latent_l2_header_with_info_does_not_leak_foreign_shop_name` | ヘッダー詳細取得で他ユーザーの店舗名が出ない (SHOPS 結合を USER_ID で限定、潜在監査 L2) | src/services/latent_audit/transaction.rs |
| `latent_l8_save_header_rejects_malformed_datetime` | 不正・実在しない日時でのヘッダー保存を拒否 (潜在監査 L8) | src/services/latent_audit/transaction.rs |
| `latent_l8_update_header_rejects_malformed_datetime` | 不正・実在しない日時でのヘッダー更新を拒否 (潜在監査 L8) | src/services/latent_audit/transaction.rs |
| `latent_l3_failed_detail_update_rolls_back_memo_change` | 明細更新が失敗したらメモの変更も戻る (メモ処理を同じトランザクションで実行、潜在監査 L3) | src/services/latent_audit/transaction.rs |
| `latent_l3_in_place_memo_update_is_trimmed` | メモの上書き更新は前後の空白を除いた内容で保存し、重複排除と一致させる (潜在監査 L3) | src/services/latent_audit/transaction.rs |
| `should_create_a_whole_refund_into_the_paying_account_when_an_expense_is_cancelled` | 支出をキャンセルすると、同額の入金（返金）を支払元の口座に作り、組として紐づける | src/services/unit_tests/transaction_cancellation.rs |
| `should_mark_both_rows_with_their_role_when_the_list_and_the_edit_window_read_a_pair` | 一覧と編集ウィンドウが `cancel_role`（expense / refund）と相手の日時を受け取る | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_transaction_is_not_an_expense` | 入金はキャンセルできない（`CancellationNotAllowed`） | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_expense_is_scheduled` | 予定の支出はキャンセルできない | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_again_when_the_expense_or_its_refund_is_already_in_a_pair` | キャンセル済みの支出もその返金も、再度キャンセルできない | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_refund_date_is_before_the_expense` | 支出より前の返金日時は拒否、同時刻は可 | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_cancel_when_the_refund_date_is_malformed` | 形式不正の返金日時は検証エラーで、何も紐づけない | src/services/unit_tests/transaction_cancellation.rs |
| `should_not_cancel_when_the_expense_belongs_to_another_user` | 他ユーザーの支出は見つからない扱い | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_to_change_the_amount_category_or_account_when_the_transaction_is_in_a_pair` | 組の金額・口座・予定フラグ・大分類は変更不可（`CancellationLocked`） | src/services/unit_tests/transaction_cancellation.rs |
| `should_allow_a_memo_or_a_date_that_keeps_the_order_when_the_transaction_is_in_a_pair` | メモと、返金が支出の後のままになる日時は編集できる | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_a_date_that_puts_the_refund_before_the_expense_when_either_is_edited` | 返金が支出より前になる日時変更は、どちら側からでも拒否 | src/services/unit_tests/transaction_cancellation.rs |
| `should_refuse_a_new_total_from_the_details_prompt_when_the_transaction_is_in_a_pair` | 明細の合計上書きプロンプトからの合計変更も組では拒否 | src/services/unit_tests/transaction_cancellation.rs |
| `should_offer_no_recommended_total_when_the_expense_is_in_a_pair` | 組では `compute_recommended_total` が None を返し、上書きを提案しない | src/services/unit_tests/transaction_cancellation.rs |
| `should_undo_the_cancellation_and_keep_the_expense_when_the_refund_is_deleted` | 返金を削除するとキャンセルが取り消され、支出は残り再び編集できる | src/services/unit_tests/transaction_cancellation.rs |
| `should_delete_the_refund_too_when_the_cancelled_expense_is_deleted` | キャンセル済みの支出を削除すると返金も削除される | src/services/unit_tests/transaction_cancellation.rs |
| `should_leave_both_totals_when_the_bulk_recalculation_reaches_a_cancelled_pair` | 一括再計算は組の2件を飛ばす | src/services/unit_tests/transaction_cancellation.rs |
| `should_return_the_first_detail_name_and_the_count_when_a_transaction_has_details` | 一覧が先頭明細（DETAIL_ID 順）の品名と明細件数を返す | src/services/unit_tests/transaction_list_summary.rs |
| `should_return_no_item_name_and_zero_when_a_transaction_has_no_details` | 明細のない取引は品名なし・件数 0 | src/services/unit_tests/transaction_list_summary.rs |
| `should_not_take_another_header_detail_when_two_transactions_have_details` | 各行は自分の明細の品名を取る | src/services/unit_tests/transaction_list_summary.rs |

**合計**: 87件

### services/aggregation.rs

集計サービスのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_detail_query_grosses_up_null_tax_included_row` | TAX_RATE>0 で AMOUNT_INCLUDING_TAX が NULL の明細も税抜として割増 (Fable-5 #3) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_grosses_up_zero_tax_included_row` | AMOUNT_INCLUDING_TAX=0 (フロント空欄) も税抜扱い (Fable-5 #3) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_included_header_derives_null_tax_included_row` | 税込ヘッダー + レガシー `AMOUNT_INCLUDING_TAX = NULL` 明細は税抜 AMOUNT から税込額を導出する (Fable-5 #3 の解釈を置換、潜在監査 H5) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_included_header_derives_zero_tax_included_row` | 税込ヘッダー配下の `AMOUNT_INCLUDING_TAX = 0` (フロント空欄) も同じく税抜 AMOUNT から導出 (潜在監査 H5) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_matches_header_query_for_included_ledger` | 税込ヘッダーの同一伝票でヘッダー集計と明細集計の値が一致する (Fable-5 #4) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_avg_matches_total_over_count_with_mixed_rates` | 混在税率取引で avg × count == total を保持 (Fable-5 #4) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_avg_multi_transaction_arithmetic` | 2 取引の avg = total / txn_count 検証 (Fable-5 #4) | src/services/unit_tests/aggregation.rs |
| `test_detail_query_binds_category_filter_no_injection` | カテゴリフィルタの値が bind されている (SQL 直埋めではない) ことを End-to-End で確認。`EXPENSE' OR '1'='1` payload は 0 rows を返す (PR5, Fable-5 #25) | src/services/unit_tests/aggregation.rs |
| `test_category_filter_category2_targets_detail_column` | Category2 フィルタが `td.CATEGORY2_CODE` (detail-scope、実在する列) を参照し、`th.CATEGORY2_CODE` (存在しない列) を参照しないこと (PR6, Fable-5 #17) | src/services/unit_tests/aggregation.rs |
| `test_category_filter_category3_targets_detail_column` | Category3 フィルタが `td.CATEGORY2/3_CODE` を参照すること (PR6, Fable-5 #17) | src/services/unit_tests/aggregation.rs |
| `test_account_query_applies_category_filter_to_all_union_branches` | 口座別集計の 4-branch UNION ALL 全てにカテゴリフィルタが適用され、bind vec に 4 回登場することを確認 (PR6, Fable-5 #18: silent drop の regression pin) | src/services/unit_tests/aggregation.rs |
| `test_build_query_shop_uses_empty_string_fallback_no_hardcoded_ja` | Shop 集計が `COALESCE(s.SHOP_NAME, '')` 空文字 sentinel を返し、日本語ハードコード `'指定なし'` を含まないこと (Fable-5 #22) | src/services/unit_tests/aggregation.rs |
| `test_build_query_product_uses_empty_string_fallback_no_hardcoded_ja` | Product 集計が `COALESCE(p.PRODUCT_NAME, '')` 空文字 sentinel を返し、日本語ハードコード `'指定なし'` を含まないこと (Fable-5 #22) | src/services/unit_tests/aggregation.rs |
| `test_build_query_account_uses_empty_string_for_none_no_hardcoded_ja` | Account 集計が `account_code = 'NONE'` を空文字にマップし、欠損行では `COALESCE(a.ACCOUNT_NAME, '')` を返し、日本語ハードコード `'指定なし'` を含まないこと (Fable-5 #22) | src/services/unit_tests/aggregation.rs |
| `latent_h1_category2_null_code_goes_to_unspecified_group` | CATEGORY2_CODE が NULL の明細があっても費目2集計が成功し「指定なし」('') グループに入る（潜在監査 H1 の回帰防止） | src/services/latent_audit/aggregation.rs |
| `latent_h1_category3_null_code_goes_to_unspecified_group` | CATEGORY2/3 が NULL でも費目3集計が成功し「指定なし」グループに入る（潜在監査 H1 の回帰防止） | src/services/latent_audit/aggregation.rs |
| `latent_h1_category3_only_code3_null_does_not_fail` | CATEGORY3_CODE のみ NULL でも費目3集計が失敗しない（潜在監査 H1 の回帰防止） | src/services/latent_audit/aggregation.rs |
| `latent_h5_included_header_category2_uses_amount_including_tax` | 税込ヘッダーの費目2集計が AMOUNT_INCLUDING_TAX を使う (潜在監査 H5) | src/services/latent_audit/aggregation.rs |
| `latent_l11_weekly_week1_covers_jan1_and_matches_iso` | 1週目が1月1日を含み、週番号が ISO 8601 (フロントの getWeekNumber) と一致 (潜在監査 L11) | src/services/latent_audit/aggregation.rs |
| `latent_l11_weekly_every_day_of_year_is_covered` | 月曜・日曜始まりとも、年内の全日がいずれかの週 (1..=53) に入る (潜在監査 L11) | src/services/latent_audit/aggregation.rs |
| `latent_l11_week_53_and_sunday_start_follow_iso_weeks` | 52 週の年の 53 週目は拒否、日曜始まりの週は ISO 週の前日から始まる (潜在監査 L11) | src/services/latent_audit/aggregation.rs |
| `latent_m10_detailless_header_counted_in_detail_groupings` | 明細のないヘッダーも中分類・小分類・商品別に集計され、それぞれ大分類の合計と一致する (潜在監査 M10) | src/services/latent_audit/aggregation.rs |
| `latent_m10_detailless_group_key_and_name` | 明細なしグループのキーは `<大分類>/__NO_DETAILS__` (商品別は `__NO_DETAILS__`)、名前は `aggregation.no_details` (潜在監査 M10) | src/services/latent_audit/aggregation.rs |
| `latent_l9_category2_rounding_drift_is_bounded` | 仕様として受容: 1 取引を複数の中分類に分けると、大分類との差は税率ごとに (グループ数 − 1) 円以内 (潜在監査 L9) | src/services/latent_audit/aggregation.rs |
| `latent_scan2_a6_category2_missing_code_keeps_category1_in_key` | 中分類コードのない明細も集計キーに大分類 (`EXPENSE/` / `INCOME/`) を残し、支出と収入が 1 行に相殺されない (潜在スキャン scan2-A6) | src/services/latent_audit/aggregation.rs |
| `latent_scan2_a6_category3_missing_code_keeps_category1_in_key` | 小分類軸でも同様に、中分類・小分類コードがなくてもキーの大分類を残す (潜在スキャン scan2-A6) | src/services/latent_audit/aggregation.rs |
| `latent_scan2_a5_weekly_by_date_edge_dates_return_err_not_panic` | 週が chrono の日付範囲を超える場合 (`NaiveDate::MAX` で月曜始まり、`NaiveDate::MIN` で日曜始まり。`+262142-12-31` のような符号付きの年を直接 invoke で渡すと起きる)、`weekly_aggregation_by_date` はパニックせず `Err` を返す (潜在スキャン scan2-A5) | src/services/latent_audit/aggregation.rs |
| `should_drop_the_cancelled_expense_from_its_category_with_count_and_amount_together_when_a_pair_exists` | キャンセル済みの支出は、翌月返金でも中分類の件数と金額から一緒に外れる（平均 = 合計 / 件数） | src/services/unit_tests/aggregation.rs |
| `should_leave_out_both_the_expense_and_its_refund_when_header_groups_are_summed` | ヘッダー単位の集計は、キャンセル済みの支出も返金も合算しない | src/services/unit_tests/aggregation.rs |
| `should_keep_the_account_total_and_drop_the_pair_from_the_count_when_grouped_by_account` | 口座別集計では組を件数から外し、支払元口座の合計は変わらない（組は相殺で 0） | src/services/unit_tests/aggregation.rs |

**合計**: 30件

### services/period.rs

月次・年次の期間境界の計算。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `latent_l10_monthly_bounds_rejects_out_of_range_year_without_shift` | 休日シフトなしの月次境界は範囲外の年でパニックせず Err (潜在監査 L10) | src/services/latent_audit/period.rs |
| `latent_l10_monthly_bounds_rejects_out_of_range_year_with_shift` | 休日シフトありの月次境界も範囲外の年でパニックせず Err (潜在監査 L10) | src/services/latent_audit/period.rs |
| `latent_l10_period_helpers_return_none_on_out_of_range_year` | 期間計算の関数は表現できない日付でパニックせず None を返す (潜在監査 L10) | src/services/latent_audit/period.rs |

**合計**: 3件

### services/session.rs

セッション管理サービスのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_session_state_initialization` | セッション状態の初期化 | src/services/unit_tests/session.rs |
| `test_set_and_get_user` | ユーザー情報の設定・取得 | src/services/unit_tests/session.rs |
| `test_clear_user` | ユーザー情報のクリア | src/services/unit_tests/session.rs |
| `test_set_and_get_source_screen` | ソース画面の設定・取得 | src/services/unit_tests/session.rs |
| `test_clear_source_screen` | ソース画面のクリア | src/services/unit_tests/session.rs |
| `test_set_and_get_category1_code` | カテゴリ1コードの設定・取得 | src/services/unit_tests/session.rs |
| `test_clear_category1_code` | カテゴリ1コードのクリア | src/services/unit_tests/session.rs |
| `test_clear_all` | すべてのセッション情報のクリア | src/services/unit_tests/session.rs |
| `test_multiple_session_operations` | 複数のセッション操作 | src/services/unit_tests/session.rs |

**合計**: 9件

### services/i18n.rs

国際化（i18n）サービスのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_get_resource` | リソース取得テスト | src/services/unit_tests/i18n.rs |
| `test_get_with_params` | パラメータ付きリソース取得 | src/services/unit_tests/i18n.rs |
| `test_fallback_to_default` | デフォルト言語へのフォールバック | src/services/unit_tests/i18n.rs |
| `test_get_by_category` | カテゴリ別リソース取得 | src/services/unit_tests/i18n.rs |
| `test_error_messages_exist` | エラーメッセージの存在確認 | src/services/unit_tests/i18n.rs |
| `test_language_and_font_error_messages_exist` | 言語・フォント関連エラーメッセージの存在確認 | src/services/unit_tests/i18n.rs |
| `test_validation_messages_exist` | バリデーションメッセージの存在確認 | src/services/unit_tests/i18n.rs |
| `test_all_error_messages_have_both_languages` | すべてのエラーメッセージが日英両方存在することを確認 | src/services/unit_tests/i18n.rs |

**合計**: 8件

### services/recurring.rs

繰り返し予定入出金ルールサービスのテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `test_delete_rule_returns_not_found_for_missing` | 消失したルールの削除は空コミット偽成功でなく NotFound を返す (Fable-5 #8) | src/services/unit_tests/recurring.rs |
| `not_found_maps_to_not_found_code_with_recurring_rule_entity` | RecurringError::NotFound が ApiError::not_found("recurring rule") にマッピングされること (PR2a) | src/services/unit_tests/recurring.rs |
| `validation_preserves_message_and_omits_entity` | RecurringError::Validation が ApiError::CODE_VALIDATION に変換され、メッセージが保持されること (PR2a) | src/services/unit_tests/category.rs |
| `database_error_maps_to_database_code` | RecurringError::Database が ApiError::CODE_DATABASE に変換されること (PR2a) | src/services/unit_tests/auth.rs |
| `field_needle_message_survives_conversion_for_frontend_routing` | 4 つのフィールド needle (`"Rule name must be"` 等) が変換後もそのまま先頭に残り、フロントの `startsWith` ルーティングを維持できること (PR2a) | src/services/unit_tests/recurring.rs |
| `latent_h2_cascade_delete_keeps_confirmed_headers` | ルールのカスケード削除は未確定の予定取引だけを消し、確定済み (IS_SCHEDULED = 0) は残して紐付けを外す (潜在監査 H2) | src/services/latent_audit/recurring.rs |
| `latent_m16_transfer_same_account_rejected` | 出金元と入金先が同じ振替ルールの作成を拒否 (潜在監査 M16) | src/services/latent_audit/recurring.rs |
| `recurring_rule_rejects_missing_account_when_category_needs_it` | 大分類が使う口座を NONE のままにしたルール (支出: 出金元、収入: 入金先、振替: 両方) の作成を `account_required` で拒否 | src/services/latent_audit/recurring.rs |
| `latent_m16_tax_rounding_type_out_of_range_rejected` | 範囲外の端数処理種別でのルール作成を拒否 (潜在監査 M16) | src/services/latent_audit/recurring.rs |
| `latent_m16_tax_included_type_out_of_range_rejected` | 範囲外の内税/外税種別でのルール作成を拒否 (潜在監査 M16) | src/services/latent_audit/recurring.rs |
| `latent_m15_holiday_shift_applies_beyond_seeded_range` | 祝日データの範囲外の年にかかるルールは、休日シフトを黙って飛ばさずに拒否される (`PeriodOutOfRange`) (潜在監査 M15) | src/services/latent_audit/recurring.rs |
| `latent_m18_huge_generation_rejected` | 9999-12-31 までの毎日ルールは数百万件を生成せずに拒否される (`PeriodOutOfRange`) (潜在監査 M18) | src/services/latent_audit/recurring.rs |
| `latent_m15_m18_period_limits_are_inclusive` | 許可範囲の初日・最終日は受け付け、1 日外れると拒否 (潜在監査 M15 / M18) | src/services/latent_audit/recurring.rs |
| `latent_m15_period_limit_follows_seeded_holidays` | 祝日が日付基準の上限の前年までしか入っていない場合 (起動したまま年をまたいだ場合)、その最後の 1 年と、祝日が入っている最後の年は拒否され、その前年は許可される (潜在監査 M15、潜在スキャン scan2-R7) | src/services/latent_audit/recurring.rs |
| `latent_m15_m18_period_limits_service_clamps_to_seeded_years` | `RecurringService::period_limits` (`get_recurring_period_limits` で画面に渡し、作成時にも適用) は日付基準の範囲を祝日シード済みの年で絞ったもので、祝日が入っている最後の年の前年末で終わる (潜在監査 M15 / M18、潜在スキャン scan2-R7) | src/services/latent_audit/recurring.rs |
| `latent_m15_m18_period_limits_follow_seeded_years` | 上下限は (今年 − 5) 年 1/1 〜 (今年 + 10) 年 12/31 で、祝日シードの範囲と一致 (潜在監査 M15 / M18) | src/services/latent_audit/recurring.rs |
| `latent_m17_total_is_derived_from_the_detail` | ルールと各予定の合計は、1 件の明細からヘッダーの丸め・内税/外税設定で計算される (潜在監査 M17) | src/services/latent_audit/recurring.rs |
| `latent_l13_daily_rule_rejects_holiday_shift` | 毎日のルールに祝日シフトは指定できない。シフトなしの毎日・シフトありの毎月は受け付ける (潜在監査 L13) | src/services/latent_audit/recurring.rs |
| `latent_m16_detail_amount_out_of_range_rejected` | 範囲外の明細金額でのルール作成を拒否 (潜在監査 M16) | src/services/latent_audit/recurring.rs |
| `latent_m16_detail_tax_rate_out_of_range_rejected` | 範囲外の税率でのルール作成を拒否 (潜在監査 M16) | src/services/latent_audit/recurring.rs |
| `transfer_same_account_maps_to_transfer_same_account_code` | `RecurringError::TransferSameAccount` が `transfer_same_account` コードに変換される (潜在監査 M16) | src/services/unit_tests/recurring.rs |
| `latent_l2_recurring_rejects_foreign_shop_and_product` | 繰り返しルール作成で自分の店舗・商品は受理し、他ユーザーのものは拒否 (潜在監査 L2) | src/services/latent_audit/recurring.rs |
| `latent_l10_generation_terminates_at_the_end_of_the_date_range` | chrono の表現範囲の終わり付近でも月次・年次の日付生成が無限ループせず終了する (潜在監査 L10) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r1_shifted_date_inside_period_is_kept` | 暦日は期間のすぐ外でも、休日シフト後に期間内に入る発生日を生成する (開始側・終了側とも) (潜在スキャン scan2-R1) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r2_daily_anchor_is_checked_against_the_period` | 毎日の予定の起点日が空なら開始日として扱い、終了日より後なら拒否する (潜在スキャン scan2-R2) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r6_detail_category1_must_match_header` | 明細の大分類がヘッダーと異なる繰り返しルール (ヘッダー収入・明細支出) は、通常の入出金 (潜在監査 M2) と同じく検証エラーで拒否される (潜在スキャン scan2-R6) | src/services/latent_audit/recurring.rs |
| `latent_scan2_r7_next_shift_past_the_last_seeded_year` | 祝日が 2028 年までしか入っていないとき、2028-12-31 で終わる月末・「翌営業日」の予定は元日 2029-01-01 に置かれず `PeriodOutOfRange` で拒否される (潜在スキャン scan2-R7) | src/services/latent_audit/recurring.rs |
| `err_interval_above_max` | `MAX_PERIOD_INTERVAL` (999、画面の上限) を超える間隔を拒否し、上限ちょうどは受理 (#171 の CodeRabbit 指摘) | src/services/unit_tests/recurring.rs |
| `shift_beyond_window_is_refused` | 休日シフトが 14 日の範囲を超える場合 (Prev で期間後の 14 日がすべて休日) は作成を拒否し、13 日のシフトは生成する (#171 の CodeRabbit 指摘) | src/services/unit_tests/recurring.rs |

**合計**: 29件

### lib.rs

`set_language` / `set_font_size` / `update_user_settings` コマンドが使う設定値バリデーションと、現在のパスワードなしで名前を変えてよい場合 (`update_*_user_info`) のテスト。

| テスト関数 | 説明 | ファイル |
|-----------|------|---------|
| `should_refuse_when_a_user_renames_themselves_without_a_password` | パスワードなしの名前変更コマンドで自分の名前を変えようとすると断る | src/commands/unit_tests/user.rs |
| `should_refuse_when_an_administrator_renames_themselves_without_a_password` | 管理者が自分の名前をパスワードなしで変えようとしても断る | src/commands/unit_tests/user.rs |
| `should_allow_when_an_administrator_renames_another_user` | 管理者は他のユーザーの名前を、そのユーザーのパスワードなしで変えられる | src/commands/unit_tests/user.rs |
| `should_refuse_when_a_general_user_renames_another_user` | 一般ユーザーは他のユーザーの名前を変えられない | src/commands/unit_tests/user.rs |
| `normalize_language_accepts_names_and_codes` | 言語名・言語コード（en/English/ja/日本語/Japanese）を受理 | src/commands/unit_tests/settings.rs |
| `normalize_language_rejects_unknown_values` | 未知の言語値を拒否 | src/commands/unit_tests/settings.rs |
| `normalize_font_size_accepts_keywords_and_percentages` | サイズキーワードと50〜200%の指定を受理 | src/commands/unit_tests/settings.rs |
| `normalize_font_size_rejects_out_of_range_and_garbage` | 範囲外の割合と不正文字列を拒否 | src/commands/unit_tests/settings.rs |
| `monthly_bounds_with_shift_rejects_out_of_range_month` | month=0/13/100 で `services::period::end_of_month` に到達する前に early-Err を返し、バックエンドスレッド crash を防ぐ (PR6, Fable-5 #22) | src/commands/unit_tests/period.rs |
| `monthly_bounds_with_shift_accepts_boundary_months` | month=1/12 の境界は引き続き受理されることを確認 (PR6, Fable-5 #22) | src/commands/unit_tests/period.rs |
| `should_not_allow_every_inline_script_when_the_csp_is_read` | tauri.conf.json の CSP `script-src` は `'self'` を残し、`'unsafe-inline'` を含まない。インラインの `<script>` (importmap) は Tauri がページ埋め込み時にハッシュを追加する (潜在監査 L32) | src/unit_tests/lib.rs |
| `should_have_no_inline_event_handler_when_the_pages_are_read` | res/*.html のどのページにもインラインのイベントハンドラ属性 (`onclick=` など) がない。`'unsafe-inline'` を外した CSP ではブロックされるため (潜在監査 L32) | src/unit_tests/lib.rs |
| `should_find_an_inline_event_handler_when_any_whitespace_comes_before_it` | ページの検査は空白・タブ・改行の後の `on<name>=` を (大文字小文字を問わず) 見つけ、"Phone on desk" のような普通の文字は拾わない (潜在監査 L32) | src/unit_tests/lib.rs |
| `should_grant_no_core_permission_when_the_main_window_capability_is_read` | capabilities/default.json はメインウィンドウにコア権限を与えない（`core:default` なし）。埋め込まれたスクリプトがウィンドウ・トレイ・画像・メニュー・パス・イベントの API を呼べない（Devin セキュリティレビュー #1） | src/unit_tests/lib.rs |
| `should_leave_the_window_alone_when_it_is_maximized_or_fullscreen` | ページを開くたびに走るウィンドウのサイズ合わせは、最大化・全画面のときは何もしない。最大化したまま画面を移っても元のサイズに戻らない | src/commands/unit_tests/window.rs |
| `should_fit_the_window_when_it_is_neither_maximized_nor_fullscreen` | 通常のウィンドウは今までどおり画面に合わせる | src/commands/unit_tests/window.rs |

**合計**: 16件

---

## テスト統計サマリー

| カテゴリ | テスト数 |
|---------|---------|
| **共通テストスイート** | **23件** |
| validation_tests.rs | 10 |
| font_size_tests.rs | 13 |
| **インラインテスト** | **563件** |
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
| **総計** | **586件** |

---

## テストの実行方法

### すべてのテストを実行

```bash
cargo test
```

### 特定のモジュールのみ実行

```bash
# 共通テストスイート
cargo test validation_tests::
cargo test font_size_tests::

# インラインテスト
cargo test validation::
cargo test security::
cargo test services::auth::
cargo test services::user_management::
```

### 特定のテスト関数のみ実行

```bash
cargo test test_empty_passwords
cargo test test_register_admin_user
```

### 出力付きで実行

```bash
cargo test -- --nocapture
```

### カバレッジレポート生成

```bash
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

---

## 関連ドキュメント

- [フロントエンドテストインデックス](FRONTEND_TEST_INDEX.md) - JavaScriptテストの完全一覧
- [テスト概要](TEST_OVERVIEW.md) - テスト戦略と実行ガイド
- [テスト設計](TEST_DESIGN.md) - テストアーキテクチャと設計思想
- [テスト結果](TEST_RESULTS.md) - 最新のテスト実行結果
