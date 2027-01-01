use super::*;

impl TransactionService {
    /// Get transaction details by transaction ID. Category names follow
    /// `lang_code` and renames (latent-scan2 M3).
    pub async fn get_transaction_details(
        &self,
        user_id: i64,
        transaction_id: i64,
        lang_code: &str,
    ) -> Result<Vec<TransactionDetailWithInfo>, TransactionError> {
        let rows = sqlx::query(sql_queries::TRANSACTION_DETAIL_GET_WITH_INFO)
            .bind(lang_code)
            .bind(lang_code)
            .bind(lang_code)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let details = rows
            .iter()
            .map(|row| TransactionDetailWithInfo {
                detail_id: row.get("DETAIL_ID"),
                transaction_id: row.get("TRANSACTION_ID"),
                user_id: row.get("USER_ID"),
                category1_code: row.get("CATEGORY1_CODE"),
                category2_code: row.get("CATEGORY2_CODE"),
                category3_code: row.get("CATEGORY3_CODE"),
                category1_name: row.get("CATEGORY1_NAME"),
                category2_name: row.get("CATEGORY2_NAME"),
                category3_name: row.get("CATEGORY3_NAME"),
                item_name: row.get("ITEM_NAME"),
                amount: row.get("AMOUNT"),
                tax_amount: row.get("TAX_AMOUNT"),
                tax_rate: row.get("TAX_RATE"),
                amount_including_tax: row.get("AMOUNT_INCLUDING_TAX"),
                product_id: row.get("PRODUCT_ID"),
                product_name: row.get("PRODUCT_NAME"),
                manufacturer_name: row.get("MANUFACTURER_NAME"),
                memo_id: row.get("MEMO_ID"),
                memo_text: row.get("MEMO_TEXT"),
                entry_dt: row.get("ENTRY_DT"),
                update_dt: row.get("UPDATE_DT"),
            })
            .collect();

        Ok(details)
    }

    /// Add a new transaction detail
    pub async fn add_transaction_detail(
        &self,
        user_id: i64,
        transaction_id: i64,
        request: SaveTransactionDetailRequest,
    ) -> Result<i64, TransactionError> {
        // Validate item name
        if request.item_name.trim().is_empty() {
            return Err(TransactionError::ValidationError(
                "Item name is required".to_string(),
            ));
        }

        validate_item_name_length(&request.item_name)?;

        // Validate amount
        if request.amount < 0 || request.amount > consts::MAX_AMOUNT {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rate
        if request.tax_rate < 0 || request.tax_rate > 100 {
            return Err(TransactionError::ValidationError(
                "Tax rate must be between 0 and 100".to_string(),
            ));
        }

        // Validate tax amount
        if request.tax_amount < 0 {
            return Err(TransactionError::ValidationError(
                "Tax amount cannot be negative".to_string(),
            ));
        }

        // The linked product must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::PRODUCT_EXISTS_FOR_USER, user_id, request.product_id).await? {
            return Err(TransactionError::ValidationError("Product not found".to_string()));
        }

        // Verify the parent header exists AND belongs to this user. The FK
        // on TRANSACTIONS_DETAIL.TRANSACTION_ID only checks that some header
        // row exists — it does not enforce ownership. Without this guard, a
        // request coming through direct `invoke` (bypassing the frontend
        // form) with another user's transaction_id would attach the new
        // detail to that other user's header. `update_transaction_detail` /
        // `delete_transaction_detail` already do the equivalent check via
        // `fetch_optional` on the existing detail row (see below); this
        // brings `add` to the same standard so the three CRUD paths are
        // symmetric. Runs before MEMO_INSERT so a rejected add cannot leave
        // an orphaned MEMOS row behind. Read on the pool rather than inside
        // the tx below: a read before the tx's first write would make that
        // write fail with SQLITE_BUSY_SNAPSHOT if another write landed in
        // between.
        let header_category1: String =
            sqlx::query_scalar(sql_queries::TRANSACTION_HEADER_CATEGORY1_FOR_USER)
                .bind(transaction_id)
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?
                .ok_or(TransactionError::NotFound)?;
        ensure_detail_category1_matches(&request.category1_code, &header_category1)?;

        // Fable-5 review #7 — the two writes below (MEMO insert +
        // TRANSACTIONS_DETAIL insert) used to run on separate pool
        // connections. Two things went wrong:
        //   1. Every add unconditionally inserted a fresh MEMOS row
        //      even when the user typed the same text as before, so
        //      the "shared memo" update path in
        //      `update_transaction_detail` never fired for
        //      newly-added rows.
        //   2. If the DETAIL_INSERT failed (FK, disk, cancel), the
        //      MEMO row was already committed and orphaned forever
        //      — no cleanup path.
        // Wrapping both writes in a single tx fixes both by (a) going
        // through `get_or_create_memo_id_in_tx` which dedups against
        // an existing row with the same text, and (b) guaranteeing
        // the MEMO insert only becomes visible when the DETAIL insert
        // also succeeds.
        let mut tx = self.pool.begin().await?;

        let memo_id = Self::get_or_create_memo_id_in_tx(
            &mut tx,
            user_id,
            request.memo.as_deref(),
        )
        .await?;

        let result = sqlx::query(sql_queries::TRANSACTION_DETAIL_INSERT_FULL)
            .bind(transaction_id)
            .bind(user_id)
            .bind(&request.category1_code)
            .bind(&request.category2_code)
            .bind(&request.category3_code)
            .bind(&request.item_name)
            .bind(request.amount)
            .bind(request.tax_amount)
            .bind(request.tax_rate)
            .bind(request.amount_including_tax)
            .bind(request.product_id)
            .bind(memo_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(result.last_insert_rowid())
    }

    /// Update a transaction detail
    pub async fn update_transaction_detail(
        &self,
        user_id: i64,
        detail_id: i64,
        request: SaveTransactionDetailRequest,
    ) -> Result<(), TransactionError> {
        // Validate item name
        if request.item_name.trim().is_empty() {
            return Err(TransactionError::ValidationError(
                "Item name is required".to_string(),
            ));
        }

        validate_item_name_length(&request.item_name)?;

        // Validate amount
        if request.amount < 0 || request.amount > consts::MAX_AMOUNT {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rate
        if request.tax_rate < 0 || request.tax_rate > 100 {
            return Err(TransactionError::ValidationError(
                "Tax rate must be between 0 and 100".to_string(),
            ));
        }

        // Validate tax amount
        if request.tax_amount < 0 {
            return Err(TransactionError::ValidationError(
                "Tax amount cannot be negative".to_string(),
            ));
        }

        // The linked product must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::PRODUCT_EXISTS_FOR_USER, user_id, request.product_id).await? {
            return Err(TransactionError::ValidationError("Product not found".to_string()));
        }

        // Everything below — the memo resolution / in-place update, the
        // detail update and the old memo's cleanup — runs in one transaction.
        // The memo used to be updated on the pool first, so a detail update
        // that then failed (FK error, concurrent delete) left the memo text
        // changed anyway (latent-audit L3).
        let mut tx = self.pool.begin().await?;

        // Get existing detail to check memo_id
        let existing: Option<TransactionDetail> = sqlx::query_as(
            sql_queries::TRANSACTION_DETAIL_GET_BY_ID
        )
        .bind(detail_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;

        let existing_detail = existing.ok_or(TransactionError::NotFound)?;

        let header_category1: String =
            sqlx::query_scalar(sql_queries::TRANSACTION_HEADER_CATEGORY1_FOR_USER)
                .bind(existing_detail.transaction_id)
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await?
                .ok_or(TransactionError::NotFound)?;
        ensure_detail_category1_matches(&request.category1_code, &header_category1)?;

        let (memo_id, deferred_memo_delete) =
            Self::resolve_detail_memo_in_tx(&mut tx, user_id, request.memo.as_deref(), existing_detail.memo_id)
                .await?;

        // Update detail
        let result = sqlx::query(sql_queries::TRANSACTION_DETAIL_UPDATE_FULL)
            .bind(&request.category1_code)
            .bind(&request.category2_code)
            .bind(&request.category3_code)
            .bind(&request.item_name)
            .bind(request.amount)
            .bind(request.tax_amount)
            .bind(request.tax_rate)
            .bind(request.amount_including_tax)
            .bind(request.product_id)
            .bind(memo_id)
            .bind(detail_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        // Now that the detail's MEMO_ID has been released (or overwritten),
        // clean up the old memo row if the user cleared the memo text and
        // nothing else still points at it.
        if let Some(old_memo_id) = deferred_memo_delete {
            if Self::memo_usage_count_on(&mut *tx, old_memo_id).await? == 0 {
                sqlx::query(sql_queries::MEMO_DELETE)
                    .bind(old_memo_id)
                    .execute(&mut *tx)
                    .await?;
            }
        }

        tx.commit().await?;

        Ok(())
    }

    /// The detail's new MEMO_ID, and the old MEMO_ID to delete once the
    /// detail no longer refers to it.
    ///
    /// Handle memo update. The old code mutated / deleted the referenced
    /// memo row directly, which corrupts any header or sibling detail that
    /// shared the same MEMO_ID via MEMO_FIND_BY_TEXT reuse. Gate every
    /// destructive step on a share check.
    ///
    /// Note: `deferred_memo_delete` carries the old MEMO_ID out to *after*
    /// the DETAIL update. Deleting a memo row while the detail still
    /// references it violates the MEMOS FK under production settings
    /// (PRAGMA foreign_keys = ON), so the delete must run only once the
    /// reference has been released.
    async fn resolve_detail_memo_in_tx(
        tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
        user_id: i64,
        memo: Option<&str>,
        old_memo_id_of_detail: Option<i64>,
    ) -> Result<(Option<i64>, Option<i64>), TransactionError> {
        let resolved_pair = if let Some(text) = memo {
            // Stored trimmed, like every other memo write: MEMO_FIND_BY_TEXT
            // dedups on the trimmed text, so an untrimmed in-place update
            // could create duplicate memo rows (latent-audit L3).
            let text = text.trim();
            if !text.is_empty() {
                validate_memo_length(text)?;

                let resolved = if let Some(old_memo_id) = old_memo_id_of_detail {
                    let shared = Self::memo_usage_count_on(&mut **tx, old_memo_id).await? > 1;
                    if shared {
                        // Old memo has other references — must not mutate it.
                        // Point this detail at a fresh/reused memo instead.
                        Self::get_or_create_memo_id_in_tx(tx, user_id, Some(text)).await?
                    } else {
                        // Only this detail uses the old memo — safe in place.
                        sqlx::query(sql_queries::MEMO_UPDATE)
                            .bind(text)
                            .bind(old_memo_id)
                            .execute(&mut **tx)
                            .await?;
                        Some(old_memo_id)
                    }
                } else {
                    // No prior memo — find-or-create to avoid duplicate rows
                    // when the same text already lives in MEMOS.
                    Self::get_or_create_memo_id_in_tx(tx, user_id, Some(text)).await?
                };
                (resolved, None)
            } else {
                // Text cleared — defer the old memo's cleanup until after
                // the DETAIL update has released its reference.
                (None, old_memo_id_of_detail)
            }
        } else {
            (old_memo_id_of_detail, None)
        };
        Ok(resolved_pair)
    }

    /// Delete a transaction detail
    pub async fn delete_transaction_detail(
        &self,
        user_id: i64,
        detail_id: i64,
    ) -> Result<(), TransactionError> {
        // Get detail to check if it exists and get memo_id
        let detail: Option<TransactionDetail> = sqlx::query_as(
            sql_queries::TRANSACTION_DETAIL_GET_BY_ID
        )
        .bind(detail_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        let detail = detail.ok_or(TransactionError::NotFound)?;

        // Save memo_id for later deletion
        let memo_id = detail.memo_id;

        // Delete detail first (to release foreign key constraint)
        let result = sqlx::query(sql_queries::TRANSACTION_DETAIL_DELETE_BY_ID)
            .bind(detail_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        // Delete memo only when the detail we just removed held the last
        // reference. Header rows and sibling details can also point at this
        // MEMO_ID (via MEMO_FIND_BY_TEXT reuse); dropping it unconditionally
        // would leave those references dangling.
        if let Some(memo_id) = memo_id {
            if self.memo_usage_count(memo_id).await? == 0 {
                sqlx::query(sql_queries::MEMO_DELETE)
                    .bind(memo_id)
                    .execute(&self.pool)
                    .await?;
            }
        }

        Ok(())
    }
}
