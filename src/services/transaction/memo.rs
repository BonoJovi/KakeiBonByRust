use super::*;

impl TransactionService {
    /// Helper function to get or create memo_id for memo text.
    /// Returns memo_id if memo text is provided, None if empty.
    ///
    /// Runs its own single-connection lookup/insert. Callers that need
    /// atomicity with a subsequent row insert (add_transaction_detail,
    /// see Fable-5 #7) should use [`get_or_create_memo_id_in_tx`]
    /// instead so the MEMO row and the referrer row commit together
    /// and a mid-flight failure cannot orphan the MEMO.
    pub(super) async fn get_or_create_memo_id(
        &self,
        user_id: i64,
        memo_text: Option<&str>,
    ) -> Result<Option<i64>, TransactionError> {
        let mut tx = self.pool.begin().await?;
        let memo_id = Self::get_or_create_memo_id_in_tx(&mut tx, user_id, memo_text).await?;
        tx.commit().await?;
        Ok(memo_id)
    }

    /// Same as [`get_or_create_memo_id`] but reuses an existing
    /// transaction so the MEMO lookup / insert commits together with
    /// whatever the caller does next. Fable-5 #7: without this, an
    /// `add_transaction_detail` that inserts the MEMO on the pool then
    /// hits an FK error on `TRANSACTIONS_DETAIL_INSERT_FULL` leaves the
    /// MEMO row behind for good — the two writes need to be one tx.
    pub(super) async fn get_or_create_memo_id_in_tx<'c>(
        tx: &mut sqlx::Transaction<'c, sqlx::Sqlite>,
        user_id: i64,
        memo_text: Option<&str>,
    ) -> Result<Option<i64>, TransactionError> {
        let memo_text = match memo_text {
            Some(text) => text.trim(),
            None => return Ok(None),
        };

        if memo_text.is_empty() {
            // Empty memo - return None (memo_id will be NULL)
            return Ok(None);
        }

        validate_memo_length(memo_text)?;

        // Check if memo with same text already exists.
        let existing_memo = sqlx::query(sql_queries::MEMO_FIND_BY_TEXT)
            .bind(user_id)
            .bind(memo_text)
            .fetch_optional(&mut **tx)
            .await?;

        if let Some(row) = existing_memo {
            Ok(Some(row.get("MEMO_ID")))
        } else {
            // Create new memo inside the caller's tx.
            let result = sqlx::query(sql_queries::MEMO_INSERT)
                .bind(user_id)
                .bind(memo_text)
                .execute(&mut **tx)
                .await?;
            Ok(Some(result.last_insert_rowid()))
        }
    }

    /// Total references to a memo across TRANSACTIONS_HEADER,
    /// TRANSACTIONS_DETAIL, RECURRING_RULES, and RECURRING_RULE_DETAILS.
    /// A memo is considered shared when this exceeds the caller's own
    /// reference (typically shared > 1 for updates, or leftover > 0 after
    /// the caller already released its reference).
    pub(super) async fn memo_usage_count(&self, memo_id: i64) -> Result<i64, TransactionError> {
        Self::memo_usage_count_on(&self.pool, memo_id).await
    }

    /// [`memo_usage_count`] on any executor, so a caller can count inside its
    /// own transaction.
    pub(super) async fn memo_usage_count_on<'e, E>(executor: E, memo_id: i64) -> Result<i64, TransactionError>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        let count: i64 = sqlx::query_scalar(sql_queries::MEMO_COUNT_USAGE)
            .bind(memo_id)
            .bind(memo_id)
            .bind(memo_id)
            .bind(memo_id)
            .fetch_one(executor)
            .await?;
        Ok(count)
    }

    /// Helper function to get memo_id for update (handles shared memo_id case)
    pub(super) async fn get_memo_id_for_update(
        &self,
        user_id: i64,
        memo_text: Option<&str>,
        current_memo_id: Option<i64>,
    ) -> Result<Option<i64>, TransactionError> {
        let memo_text = match memo_text {
            Some(text) => text.trim(),
            None => return Ok(None),
        };

        if memo_text.is_empty() {
            // Empty memo - return None (memo_id will be NULL)
            return Ok(None);
        }

        validate_memo_length(memo_text)?;

        // Check if current memo_id is shared with other transactions
        let is_shared = if let Some(memo_id) = current_memo_id {
            self.memo_usage_count(memo_id).await? > 1
        } else {
            false
        };

        if is_shared {
            // Current memo_id is shared - create new memo_id
            // Check if memo with same text already exists
            let existing_memo = sqlx::query(sql_queries::MEMO_FIND_BY_TEXT)
                .bind(user_id)
                .bind(memo_text)
                .fetch_optional(&self.pool)
                .await?;

            if let Some(row) = existing_memo {
                Ok(Some(row.get("MEMO_ID")))
            } else {
                // Create new memo
                let result = sqlx::query(sql_queries::MEMO_INSERT)
                    .bind(user_id)
                    .bind(memo_text)
                    .execute(&self.pool)
                    .await?;
                Ok(Some(result.last_insert_rowid()))
            }
        } else {
            // Current memo_id is not shared - can reuse or create new
            self.get_or_create_memo_id(user_id, Some(memo_text)).await
        }
    }
}
