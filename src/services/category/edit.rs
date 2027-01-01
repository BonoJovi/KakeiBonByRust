use super::*;

impl CategoryService {
    /// Re-enable a disabled CATEGORY2 and its child CATEGORY3 entries —
    /// the mirror of `disable_category2`, which hides both. Without the
    /// child step the CATEGORY2 came back with an empty CATEGORY3 dropdown
    /// (latent-audit M8).
    /// Every child comes back, including a CATEGORY3 that was hidden on its
    /// own before the CATEGORY2 was hidden: accepted as the specification
    /// and documented in the user manual (scan2-M6).
    pub async fn enable_category2(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        let mut tx = self.pool.begin().await?;

        // Re-enable the CATEGORY2 itself. The UPDATE only matches a disabled
        // row, so zero rows means it is already enabled or does not exist.
        let result = sqlx::query(sql_queries::CATEGORY2_ENABLE)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            // Already enabled: nothing to do, and the children must stay as
            // they are — a CATEGORY3 hidden on its own would otherwise be
            // shown again by a repeated / stale enable (CodeRabbit on #146).
            let exists = sqlx::query(sql_queries::CATEGORY2_GET_ORDER)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .fetch_optional(&mut *tx)
                .await?
                .is_some();
            return if exists { Ok(()) } else { Err(CategoryError::NotFound) };
        }

        // Hidden → shown: re-enable its child CATEGORY3 entries
        // (may be zero — that is fine)
        sqlx::query(sql_queries::CATEGORY3_ENABLE_BY_CATEGORY2)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Re-enable a disabled CATEGORY3
    pub async fn enable_category3(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        let result = sqlx::query(sql_queries::CATEGORY3_ENABLE)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(category3_code)
            .execute(&self.pool)
            .await?;
        // Must hit exactly one row; zero means the CATEGORY3 does not exist
        // (latent-audit L19).
        if result.rows_affected() == 0 {
            return Err(CategoryError::NotFound);
        }
        Ok(())
    }

    /// Add a new category2 (middle category)
    pub async fn add_category2(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_name_ja: &str,
        category2_name_en: &str,
    ) -> Result<String, CategoryError> {
        validate_i18n_name_length(category2_name_ja, "Japanese name")?;
        validate_i18n_name_length(category2_name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — 16 blocks collapsed to 1 call.
        self.check_category2_bilingual_duplicate(
            user_id,
            category1_code,
            None,
            category2_name_ja,
            category2_name_en,
        )
        .await?;

        // Everything below runs in one transaction, so a failure (e.g. on
        // an i18n insert) leaves no half-created CATEGORY2 behind
        // (latent-audit L18).
        let mut tx = self.pool.begin().await?;

        // The parent must exist. This also rejects an empty or unknown
        // code before it is used to build the new code (latent-audit L20).
        let category1_exists = sqlx::query(sql_queries::CATEGORY1_EXISTS)
            .bind(user_id)
            .bind(category1_code)
            .fetch_optional(&mut *tx)
            .await?
            .is_some();
        if !category1_exists {
            return Err(CategoryError::NotFound);
        }
        let initial = category1_initial(category1_code)?;

        // Generate new category2_code: count + 1, skipping any code already
        // taken under this CATEGORY1 (e.g. after rows were added out of
        // sequence).
        let count: i64 = sqlx::query_scalar(sql_queries::CATEGORY2_COUNT_BY_USER_AND_CATEGORY1)
            .bind(user_id)
            .bind(category1_code)
            .fetch_one(&mut *tx)
            .await?;
        let mut n = count + 1;
        let category2_code = loop {
            let candidate = format!("C2_{}_{}", initial, n);
            let taken: Option<i64> = sqlx::query_scalar(sql_queries::CATEGORY2_GET_ORDER)
                .bind(user_id)
                .bind(category1_code)
                .bind(&candidate)
                .fetch_optional(&mut *tx)
                .await?;
            if taken.is_none() {
                break candidate;
            }
            n += 1;
        };
        
        // Get max display_order
        let max_order_row = sqlx::query(sql_queries::CATEGORY2_GET_MAX_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .fetch_one(&mut *tx)
            .await?;
        let max_order: i64 = max_order_row.get("max_order");
        let new_order = max_order + 1;
        
        // Insert category2
        sqlx::query(sql_queries::CATEGORY2_INSERT)
            .bind(user_id)
            .bind(category1_code)
            .bind(&category2_code)
            .bind(new_order)
            .bind(category2_name_en) // Default name (English)
            .execute(&mut *tx)
            .await?;
        
        // Insert i18n records
        for (lang, name) in [("ja", category2_name_ja), ("en", category2_name_en)] {
            sqlx::query(sql_queries::CATEGORY2_I18N_INSERT)
                .bind(user_id)
                .bind(category1_code)
                .bind(&category2_code)
                .bind(lang)
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        
        Ok(category2_code)
    }

    
    /// Add a new category3 (minor category)
    pub async fn add_category3(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_name_ja: &str,
        category3_name_en: &str,
    ) -> Result<String, CategoryError> {
        validate_i18n_name_length(category3_name_ja, "Japanese name")?;
        validate_i18n_name_length(category3_name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — see the CATEGORY2 add
        // caller above; identical 4-check contract via the shared helper.
        self.check_category3_bilingual_duplicate(
            user_id,
            category1_code,
            category2_code,
            None,
            category3_name_ja,
            category3_name_en,
        )
        .await?;

        // One transaction for the whole insert (latent-audit L18).
        let mut tx = self.pool.begin().await?;

        // The parent CATEGORY2 (and so its CATEGORY1) must exist; this also
        // rejects an empty or unknown code before any code is built from it
        // (latent-audit L20).
        let parent_exists: Option<i64> = sqlx::query_scalar(sql_queries::CATEGORY2_GET_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_optional(&mut *tx)
            .await?;
        if parent_exists.is_none() {
            return Err(CategoryError::NotFound);
        }

        // Generate new category3_code from the parent's full code: C2_E_11
        // → C3_E_11_<n>, matching the seed data (C3_E_1_1 under C2_E_1).
        // The old code used only the parent code's last character, so
        // C2_E_1 and C2_E_11 both produced C3_E_1_<n>. The transaction
        // search filters on the CATEGORY3 code alone, so such a collision
        // matched the wrong transactions (latent-audit L20). The number
        // starts at count + 1 and skips any code used anywhere in the
        // user's tree.
        let parent_part = category2_code.strip_prefix("C2_").unwrap_or(category2_code);
        let count: i64 = sqlx::query_scalar(sql_queries::CATEGORY3_COUNT_BY_USER_AND_CATEGORY2)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_one(&mut *tx)
            .await?;
        let mut n = count + 1;
        let category3_code = loop {
            let candidate = format!("C3_{}_{}", parent_part, n);
            let taken = sqlx::query(sql_queries::CATEGORY3_CODE_EXISTS_FOR_USER)
                .bind(user_id)
                .bind(&candidate)
                .fetch_optional(&mut *tx)
                .await?
                .is_some();
            if !taken {
                break candidate;
            }
            n += 1;
        };
        
        // Get max display_order
        let max_order_row = sqlx::query(sql_queries::CATEGORY3_GET_MAX_ORDER)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .fetch_one(&mut *tx)
            .await?;
        let max_order: i64 = max_order_row.get("max_order");
        let new_order = max_order + 1;
        
        // Insert category3
        sqlx::query(sql_queries::CATEGORY3_INSERT)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(&category3_code)
            .bind(new_order)
            .bind(category3_name_en) // Default name (English)
            .execute(&mut *tx)
            .await?;
        
        // Insert i18n records
        for (lang, name) in [("ja", category3_name_ja), ("en", category3_name_en)] {
            sqlx::query(sql_queries::CATEGORY3_I18N_INSERT)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(&category3_code)
                .bind(lang)
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        
        Ok(category3_code)
    }

    
    /// Update category2 i18n names
    pub async fn update_category2_i18n(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        validate_i18n_name_length(name_ja, "Japanese name")?;
        validate_i18n_name_length(name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — 16 blocks collapsed
        // to 1 call. `Some(category2_code)` excludes the row being
        // edited.
        self.check_category2_bilingual_duplicate(
            user_id,
            category1_code,
            Some(category2_code),
            name_ja,
            name_en,
        )
        .await?;

        // Both names in one transaction, and each must hit its row: a missing
        // CATEGORY2 is `not_found` instead of a silent success, and a
        // failure leaves neither name changed (latent-audit L18).
        let mut tx = self.pool.begin().await?;
        for (name, lang) in [(name_ja, "ja"), (name_en, "en")] {
            let result = sqlx::query(sql_queries::CATEGORY2_I18N_UPDATE)
                .bind(name)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(lang)
                .execute(&mut *tx)
                .await?;
            if result.rows_affected() == 0 {
                return Err(CategoryError::NotFound);
            }
        }
        tx.commit().await?;

        Ok(())
    }

    
    /// Update category3 i18n names
    pub async fn update_category3_i18n(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        validate_i18n_name_length(name_ja, "Japanese name")?;
        validate_i18n_name_length(name_en, "English name")?;

        // Bilingual dedup (PR9, Fable-5 #28) — see update_category2_i18n
        // above; identical contract.
        self.check_category3_bilingual_duplicate(
            user_id,
            category1_code,
            category2_code,
            Some(category3_code),
            name_ja,
            name_en,
        )
        .await?;

        // Both names in one transaction, and each must hit its row: a missing
        // CATEGORY3 is `not_found` instead of a silent success, and a
        // failure leaves neither name changed (latent-audit L18).
        let mut tx = self.pool.begin().await?;
        for (name, lang) in [(name_ja, "ja"), (name_en, "en")] {
            let result = sqlx::query(sql_queries::CATEGORY3_I18N_UPDATE)
                .bind(name)
                .bind(user_id)
                .bind(category1_code)
                .bind(category2_code)
                .bind(category3_code)
                .bind(lang)
                .execute(&mut *tx)
                .await?;
            if result.rows_affected() == 0 {
                return Err(CategoryError::NotFound);
            }
        }
        tx.commit().await?;

        Ok(())
    }

    /// Disable (hide) a CATEGORY2 and its child CATEGORY3 entries
    ///
    /// The CATEGORY3 disable can legitimately touch zero rows (a leaf
    /// category), so its `rows_affected` is not checked. The CATEGORY2
    /// disable itself must hit exactly one row — zero means the target was
    /// removed by another window and we return `NotFound` (matches
    /// Shop/Product/Manufacturer master-audit contract, PR #75/#76/#77).
    pub async fn disable_category2(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
    ) -> Result<(), CategoryError> {
        let mut tx = self.pool.begin().await?;

        // Disable all child CATEGORY3 entries (may be zero — that is fine)
        sqlx::query(sql_queries::CATEGORY3_DISABLE_BY_CATEGORY2)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        // Disable the CATEGORY2 itself — must hit exactly one row
        let result = sqlx::query(sql_queries::CATEGORY2_DELETE_LOGICAL)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(CategoryError::NotFound);
        }

        tx.commit().await?;
        Ok(())
    }

    /// Disable (hide) a CATEGORY3
    ///
    /// Returns `NotFound` when the target row is already gone (concurrent
    /// removal from another window), so the frontend can show the dedicated
    /// `not_found` toast and reload the tree.
    pub async fn disable_category3(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        category3_code: &str,
    ) -> Result<(), CategoryError> {
        let result = sqlx::query(sql_queries::CATEGORY3_DELETE_LOGICAL)
            .bind(user_id)
            .bind(category1_code)
            .bind(category2_code)
            .bind(category3_code)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(CategoryError::NotFound);
        }

        Ok(())
    }

    // -----------------------------------------------------------------
    // PR9 (Fable-5 #28): shared bilingual-duplicate checkers
    //
    // Both add and update paths for CATEGORY2 / CATEGORY3 need the same
    // 4-way check against CATEGORY{2,3}_I18N: the incoming JA / EN
    // names must not already exist in either lang column, in either
    // direction (`ja in ja`, `en in en`, `ja in en`, `en in ja`). The
    // original code duplicated that block 16 times (4 checks × 4
    // callers) with subtly different bind orders between the ADD and
    // EXCLUDING SQL constants — a bug waiting to happen the next time
    // one of the four SQL clauses was extended.
    //
    // The helpers below take `exclude_code: Option<&str>` and dispatch
    // to the matching SQL: `None` → ADD variant (add flow), `Some(code)`
    // → EXCLUDING variant (update flow, exclude the row being edited).
    // Bind order per SQL is encoded once inside the helper so the
    // callers can never get it wrong.

    /// Return `Err(DuplicateName(name))` if either of the two incoming
    /// CATEGORY2 names collides with any existing CATEGORY2_I18N row
    /// in the (user, category1) scope, across either lang. Pass
    /// `exclude_code = Some(category2)` from the update path.
    pub(super) async fn check_category2_bilingual_duplicate(
        &self,
        user_id: i64,
        category1_code: &str,
        exclude_code: Option<&str>,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        for (name, lang) in [
            (name_ja, "ja"),
            (name_en, "en"),
            (name_ja, "en"),
            (name_en, "ja"),
        ] {
            let count: i64 = match exclude_code {
                None => sqlx::query_scalar(sql_queries::CATEGORY2_CHECK_DUPLICATE_NAME)
                    .bind(user_id)
                    .bind(category1_code)
                    .bind(name)
                    .bind(lang)
                    .fetch_one(&self.pool)
                    .await?,
                Some(code) => {
                    // CATEGORY2_CHECK_DUPLICATE_NAME_EXCLUDING binds
                    // `(user_id, category1, exclude_code, lang, name)` — the
                    // LANG / NAME columns are ordered differently to
                    // the ADD constant, so keep the bind order fenced
                    // in here rather than at each call site.
                    sqlx::query_scalar(sql_queries::CATEGORY2_CHECK_DUPLICATE_NAME_EXCLUDING)
                        .bind(user_id)
                        .bind(category1_code)
                        .bind(code)
                        .bind(lang)
                        .bind(name)
                        .fetch_one(&self.pool)
                        .await?
                }
            };
            if count > 0 {
                return Err(CategoryError::DuplicateName(name.to_string()));
            }
        }
        Ok(())
    }

    /// Same shape as [`check_category2_bilingual_duplicate`] for the
    /// CATEGORY3 level. The extra `category2_code` bind lives in both
    /// SQL constants so it's threaded through explicitly.
    pub(super) async fn check_category3_bilingual_duplicate(
        &self,
        user_id: i64,
        category1_code: &str,
        category2_code: &str,
        exclude_code: Option<&str>,
        name_ja: &str,
        name_en: &str,
    ) -> Result<(), CategoryError> {
        for (name, lang) in [
            (name_ja, "ja"),
            (name_en, "en"),
            (name_ja, "en"),
            (name_en, "ja"),
        ] {
            let count: i64 = match exclude_code {
                None => sqlx::query_scalar(sql_queries::CATEGORY3_CHECK_DUPLICATE_NAME)
                    .bind(user_id)
                    .bind(category1_code)
                    .bind(category2_code)
                    .bind(name)
                    .bind(lang)
                    .fetch_one(&self.pool)
                    .await?,
                Some(code) => sqlx::query_scalar(sql_queries::CATEGORY3_CHECK_DUPLICATE_NAME_EXCLUDING)
                    .bind(user_id)
                    .bind(category1_code)
                    .bind(category2_code)
                    .bind(code)
                    .bind(lang)
                    .bind(name)
                    .fetch_one(&self.pool)
                    .await?,
            };
            if count > 0 {
                return Err(CategoryError::DuplicateName(name.to_string()));
            }
        }
        Ok(())
    }
}
