use super::*;

impl TransactionService {
    /// Add a new transaction header with save request
    pub async fn save_transaction_header(
        &self,
        user_id: i64,
        request: SaveTransactionRequest,
    ) -> Result<i64, TransactionError> {
        // Validate datetime format (YYYY-MM-DD HH:MM:SS)
        validate_transaction_datetime(&request.transaction_date)?;

        // The shop must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::SHOP_EXISTS_FOR_USER, user_id, request.shop_id).await? {
            return Err(TransactionError::ValidationError("Shop not found".to_string()));
        }

        // Validate amount (0 is allowed)
        if request.total_amount < 0 || request.total_amount > consts::MAX_AMOUNT {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rounding type using constants
        if request.tax_rounding_type != consts::TAX_ROUND_DOWN
            && request.tax_rounding_type != consts::TAX_ROUND_HALF_UP
            && request.tax_rounding_type != consts::TAX_ROUND_UP
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax rounding type".to_string(),
            ));
        }

        // Validate tax included type using constants. CodeRabbit on #125
        // — without this guard, an unknown value (e.g. 99) can be
        // written to `TAX_INCLUDED_TYPE` and later handed to
        // `find_matching_pattern` as `preferred`; the preferred-first
        // check would then preserve the bogus value across bulk recalculation
        // instead of correcting it.
        if request.tax_included_type != consts::TAX_INCLUDED
            && request.tax_included_type != consts::TAX_EXCLUDED
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax included type".to_string(),
            ));
        }

        // IS_SCHEDULED is a 0/1 flag. CodeRabbit on #144 — any other value
        // (e.g. 2) would be stored verbatim, and since the regular list only
        // shows IS_SCHEDULED = 0 rows, the transaction would vanish from it.
        if !matches!(request.is_scheduled, None | Some(0) | Some(1)) {
            return Err(TransactionError::ValidationError(
                "Invalid scheduled flag".to_string(),
            ));
        }

        // Fable-5 review #20 — TRANSFER with the same FROM and TO
        // account is meaningless (net movement is zero) and used to
        // sneak through both entry points. The dashboard-side
        // `ACCOUNT_BALANCES_AS_OF` CASE evaluates the +TO arm before
        // the -FROM arm and stops at first match, so the row was
        // silently counted as a one-sided credit and inflated the
        // account balance by the transfer amount. Reject the write
        // outright; the CASE was made symmetric in the same PR as a
        // second line of defence for legacy rows.
        if missing_required_account(
            &request.category1_code,
            &request.from_account_code,
            &request.to_account_code,
        ) {
            return Err(TransactionError::AccountRequired);
        }
        if request.category1_code == "TRANSFER"
            && request.from_account_code == request.to_account_code
        {
            return Err(TransactionError::TransferSameAccount);
        }

        // Fable-5 review #6 — the two writes below (MEMO insert +
        // TRANSACTION_HEADER_INSERT) used to run on separate pool
        // connections. If the HEADER_INSERT tripped a FK
        // (`SHOP_ID`, `FROM_ACCOUNT_CODE`, `TO_ACCOUNT_CODE`) after
        // the MEMO had already committed, the MEMO row was orphaned
        // forever with no cleanup path — every retry against the
        // same broken input inflated the MEMOS table by one more
        // dead row. Wrapping both writes in a single tx (and
        // routing through `get_or_create_memo_id_in_tx` so the memo
        // text is deduped against any existing row) fixes both: the
        // MEMO insert only becomes visible when the HEADER insert
        // also succeeds, and duplicate memo bodies collapse onto one
        // MEMOS row the way `add_transaction_detail` already does
        // (Fable-5 #7, PR #130).
        let mut tx = self.pool.begin().await?;

        let memo_id = Self::get_or_create_memo_id_in_tx(
            &mut tx,
            user_id,
            request.memo.as_deref(),
        )
        .await?;

        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_INSERT)
            .bind(user_id)
            .bind(request.shop_id)
            .bind(&request.transaction_date)
            .bind(&request.category1_code)
            .bind(&request.from_account_code)
            .bind(&request.to_account_code)
            .bind(request.total_amount)
            .bind(request.tax_rounding_type)
            .bind(request.tax_included_type)
            .bind(memo_id)
            .bind(request.is_scheduled.unwrap_or(0))
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(result.last_insert_rowid())
    }

    /// Get transaction header by ID
    pub async fn get_transaction_header(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<TransactionHeader, TransactionError> {
        let header = sqlx::query_as::<_, TransactionHeader>(sql_queries::TRANSACTION_HEADER_GET_BY_ID)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        header.ok_or(TransactionError::NotFound)
    }

    /// Get transaction header by ID with memo text
    pub async fn get_transaction_header_with_memo(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<(TransactionHeader, Option<String>), TransactionError> {
        let row = sqlx::query(sql_queries::TRANSACTION_HEADER_GET_BY_ID_WITH_MEMO)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        if let Some(row) = row {
            let header = TransactionHeader {
                transaction_id: row.get("TRANSACTION_ID"),
                user_id: row.get("USER_ID"),
                shop_id: row.get("SHOP_ID"),
                transaction_date: row.get("TRANSACTION_DATE"),
                category1_code: row.get("CATEGORY1_CODE"),
                from_account_code: row.get("FROM_ACCOUNT_CODE"),
                to_account_code: row.get("TO_ACCOUNT_CODE"),
                total_amount: row.get("TOTAL_AMOUNT"),
                tax_rounding_type: row.get("TAX_ROUNDING_TYPE"),
                tax_included_type: row.get("TAX_INCLUDED_TYPE"),
                memo_id: row.get("MEMO_ID"),
                is_disabled: row.get("IS_DISABLED"),
                is_scheduled: row.get("IS_SCHEDULED"),
                entry_dt: row.get("ENTRY_DT"),
                update_dt: row.get("UPDATE_DT"),
            };
            let memo_text: Option<String> = row.get("MEMO_TEXT");
            Ok((header, memo_text))
        } else {
            Err(TransactionError::NotFound)
        }
    }

    /// Delete a transaction.
    ///
    /// In a cancelled pair: deleting the refund undoes the cancellation (the
    /// pair row goes with it, by FK cascade, and the expense counts again).
    /// Deleting the expense also deletes its refund, which the app created
    /// for it and which would otherwise stay behind as a plain income.
    pub async fn delete_transaction(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<(), TransactionError> {
        let mut tx = self.pool.begin().await?;

        let pair = sqlx::query(sql_queries::TRANSACTION_CANCELLATION_FIND_BY_TRANSACTION)
            .bind(user_id)
            .bind(transaction_id)
            .bind(transaction_id)
            .fetch_optional(&mut *tx)
            .await?;
        let refund_to_delete = pair.and_then(|row| {
            let expense_id: i64 = row.get("EXPENSE_TRANSACTION_ID");
            let refund_id: i64 = row.get("REFUND_TRANSACTION_ID");
            (expense_id == transaction_id).then_some(refund_id)
        });

        let result = sqlx::query(sql_queries::TRANSACTION_DELETE)
            .bind(user_id)
            .bind(transaction_id)
            .execute(&mut *tx)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        if let Some(refund_id) = refund_to_delete {
            sqlx::query(sql_queries::TRANSACTION_DELETE)
                .bind(user_id)
                .bind(refund_id)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    /// The cancelled pair `transaction_id` belongs to, as
    /// `(expense id, refund id)`, if any.
    pub(super) async fn find_cancellation(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<Option<(i64, i64)>, TransactionError> {
        let row = sqlx::query(sql_queries::TRANSACTION_CANCELLATION_FIND_BY_TRANSACTION)
            .bind(user_id)
            .bind(transaction_id)
            .bind(transaction_id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| (r.get("EXPENSE_TRANSACTION_ID"), r.get("REFUND_TRANSACTION_ID"))))
    }

    /// Cancel an actual expense as a whole: create the refund (an INCOME of
    /// the same total, into the account the expense was paid from, on
    /// `refund_date`) and record the pair. Both rows then drop out of every
    /// aggregation; account balances keep them, where they net to 0.
    /// Partial refunds are not supported. Returns the refund's transaction id.
    pub async fn cancel_transaction(
        &self,
        user_id: i64,
        expense_transaction_id: i64,
        refund_date: &str,
    ) -> Result<i64, TransactionError> {
        validate_transaction_datetime(refund_date)?;

        let mut tx = self.pool.begin().await?;

        let expense = sqlx::query_as::<_, TransactionHeader>(sql_queries::TRANSACTION_HEADER_GET_BY_ID)
            .bind(expense_transaction_id)
            .bind(user_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(TransactionError::NotFound)?;

        if expense.category1_code != "EXPENSE"
            || expense.is_scheduled != 0
            || expense.from_account_code == consts::NONE_ACCOUNT_CODE
        {
            return Err(TransactionError::CancellationNotAllowed);
        }
        let in_pair = sqlx::query(sql_queries::TRANSACTION_CANCELLATION_FIND_BY_TRANSACTION)
            .bind(user_id)
            .bind(expense_transaction_id)
            .bind(expense_transaction_id)
            .fetch_optional(&mut *tx)
            .await?
            .is_some();
        if in_pair {
            return Err(TransactionError::CancellationNotAllowed);
        }
        // Both are "YYYY-MM-DD HH:MM:SS", so the text order is the time order.
        if refund_date < expense.transaction_date.as_str() {
            return Err(TransactionError::CancellationDateBeforeExpense);
        }

        let refund = sqlx::query(sql_queries::TRANSACTION_HEADER_INSERT)
            .bind(user_id)
            .bind(expense.shop_id)
            .bind(refund_date)
            .bind("INCOME")
            .bind(consts::NONE_ACCOUNT_CODE)
            .bind(&expense.from_account_code)
            .bind(expense.total_amount)
            .bind(expense.tax_rounding_type)
            .bind(expense.tax_included_type)
            .bind(None::<i64>)
            .bind(0_i64)
            .execute(&mut *tx)
            .await?;
        let refund_id = refund.last_insert_rowid();

        sqlx::query(sql_queries::TRANSACTION_CANCELLATION_INSERT)
            .bind(user_id)
            .bind(expense_transaction_id)
            .bind(refund_id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(refund_id)
    }

    /// Confirm a scheduled transaction (set IS_SCHEDULED from 1 to 0)
    pub async fn confirm_scheduled_transaction(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<(), TransactionError> {
        // A scheduled header saved before the account check can lack the
        // account its category needs; confirming it would make an actual
        // transaction that moves no account balance. The user chooses the
        // account with Edit first.
        let header = self.get_transaction_header(user_id, transaction_id).await?;
        if missing_required_account(
            &header.category1_code,
            &header.from_account_code,
            &header.to_account_code,
        ) {
            return Err(TransactionError::AccountRequired);
        }

        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_CONFIRM_SCHEDULED)
            .bind(transaction_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        Ok(())
    }

    /// Update a single transaction header
    pub async fn update_transaction_header(
        &self,
        user_id: i64,
        transaction_id: i64,
        request: SaveTransactionRequest,
    ) -> Result<(), TransactionError> {
        // Validate datetime format (YYYY-MM-DD HH:MM:SS)
        validate_transaction_datetime(&request.transaction_date)?;

        // The shop must belong to this user (latent-audit L2).
        if !owned_by_user(&self.pool, sql_queries::SHOP_EXISTS_FOR_USER, user_id, request.shop_id).await? {
            return Err(TransactionError::ValidationError("Shop not found".to_string()));
        }

        // Validate amount (0 is allowed)
        if request.total_amount < 0 || request.total_amount > consts::MAX_AMOUNT {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // Validate tax rounding type using constants
        if request.tax_rounding_type != consts::TAX_ROUND_DOWN
            && request.tax_rounding_type != consts::TAX_ROUND_HALF_UP
            && request.tax_rounding_type != consts::TAX_ROUND_UP
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax rounding type".to_string(),
            ));
        }

        // Validate tax included type using constants. CodeRabbit on #125
        // — without this guard, an unknown value (e.g. 99) can be
        // written to `TAX_INCLUDED_TYPE` and later handed to
        // `find_matching_pattern` as `preferred`; the preferred-first
        // check would then preserve the bogus value across bulk recalculation
        // instead of correcting it.
        if request.tax_included_type != consts::TAX_INCLUDED
            && request.tax_included_type != consts::TAX_EXCLUDED
        {
            return Err(TransactionError::ValidationError(
                "Invalid tax included type".to_string(),
            ));
        }

        // IS_SCHEDULED is a 0/1 flag. CodeRabbit on #144 — any other value
        // (e.g. 2) would be stored verbatim, and since the regular list only
        // shows IS_SCHEDULED = 0 rows, the transaction would vanish from it.
        if !matches!(request.is_scheduled, None | Some(0) | Some(1)) {
            return Err(TransactionError::ValidationError(
                "Invalid scheduled flag".to_string(),
            ));
        }

        // Fable-5 review #20 — TRANSFER with the same FROM and TO
        // account is meaningless (net movement is zero) and used to
        // sneak through both entry points. The dashboard-side
        // `ACCOUNT_BALANCES_AS_OF` CASE evaluates the +TO arm before
        // the -FROM arm and stops at first match, so the row was
        // silently counted as a one-sided credit and inflated the
        // account balance by the transfer amount. Reject the write
        // outright; the CASE was made symmetric in the same PR as a
        // second line of defence for legacy rows.
        if missing_required_account(
            &request.category1_code,
            &request.from_account_code,
            &request.to_account_code,
        ) {
            return Err(TransactionError::AccountRequired);
        }
        if request.category1_code == "TRANSFER"
            && request.from_account_code == request.to_account_code
        {
            return Err(TransactionError::TransferSameAccount);
        }

        // Get current transaction header to check current memo_id
        let current_header = self.get_transaction_header(user_id, transaction_id).await?;

        self.validate_cancellation_unchanged(user_id, transaction_id, &request, &current_header)
            .await?;

        // The details' category2/3 belong to the header's category1, so it
        // cannot change while there are details (latent-audit M2). Checked
        // before the memo is written, so a refused update leaves no memo row.
        if request.category1_code != current_header.category1_code {
            let has_details: bool =
                sqlx::query_scalar(sql_queries::TRANSACTION_HAS_DETAILS)
                    .bind(transaction_id)
                    .fetch_one(&self.pool)
                    .await?;
            if has_details {
                return Err(TransactionError::Category1HasDetails);
            }
        }

        // Get or create memo_id (handles shared memo_id case)
        let memo_id = self
            .get_memo_id_for_update(user_id, request.memo.as_deref(), current_header.memo_id)
            .await?;

        // Update transaction header
        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE)
            .bind(request.shop_id)
            .bind(&request.transaction_date)
            .bind(&request.category1_code)
            .bind(&request.from_account_code)
            .bind(&request.to_account_code)
            .bind(request.total_amount)
            .bind(request.tax_rounding_type)
            .bind(request.tax_included_type)
            .bind(memo_id)
            .bind(request.is_scheduled)
            .bind(transaction_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        Ok(())
    }

    /// Refuse an update that would break a cancelled pair.
    async fn validate_cancellation_unchanged(
        &self,
        user_id: i64,
        transaction_id: i64,
        request: &SaveTransactionRequest,
        current_header: &TransactionHeader,
    ) -> Result<(), TransactionError> {
        // A transaction in a cancelled pair keeps what makes it a whole
        // refund of the other: the same total, its category, the account
        // the money left and came back to, actual (not scheduled), and the
        // refund not before the expense. Memo, shop, tax settings and a date
        // that keeps that order can still change.
        if let Some((expense_id, refund_id)) =
            self.find_cancellation(user_id, transaction_id).await?
        {
            let locked_field_changed = request.total_amount != current_header.total_amount
                || request.category1_code != current_header.category1_code
                || request.from_account_code != current_header.from_account_code
                || request.to_account_code != current_header.to_account_code
                || request.is_scheduled.unwrap_or(current_header.is_scheduled)
                    != current_header.is_scheduled;
            if locked_field_changed {
                return Err(TransactionError::CancellationLocked);
            }
            let partner_id = if transaction_id == expense_id { refund_id } else { expense_id };
            let partner = self.get_transaction_header(user_id, partner_id).await?;
            let (expense_date, refund_date) = if transaction_id == expense_id {
                (request.transaction_date.as_str(), partner.transaction_date.as_str())
            } else {
                (partner.transaction_date.as_str(), request.transaction_date.as_str())
            };
            if refund_date < expense_date {
                return Err(TransactionError::CancellationLocked);
            }
        }
        Ok(())
    }

    /// Update multiple transaction headers
    pub async fn update_transaction_headers(
        &self,
        user_id: i64,
        transactions: Vec<(i64, SaveTransactionRequest)>,
    ) -> Result<(), TransactionError> {
        for (transaction_id, request) in transactions {
            self.update_transaction_header(user_id, transaction_id, request)
                .await?;
        }
        Ok(())
    }

    /// Get transaction header with related information
    pub async fn get_transaction_header_with_info(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<TransactionHeaderWithInfo, TransactionError> {
        let row = sqlx::query(sql_queries::TRANSACTION_HEADER_GET_WITH_INFO)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;

        match row {
            Some(row) => Ok(TransactionHeaderWithInfo {
                transaction_id: row.get("TRANSACTION_ID"),
                user_id: row.get("USER_ID"),
                shop_id: row.get("SHOP_ID"),
                shop_name: row.get("SHOP_NAME"),
                transaction_date: row.get("TRANSACTION_DATE"),
                category1_code: row.get("CATEGORY1_CODE"),
                from_account_code: row.get("FROM_ACCOUNT_CODE"),
                to_account_code: row.get("TO_ACCOUNT_CODE"),
                from_account_name: row.get("FROM_ACCOUNT_NAME"),
                to_account_name: row.get("TO_ACCOUNT_NAME"),
                total_amount: row.get("TOTAL_AMOUNT"),
                tax_rounding_type: row.get("TAX_ROUNDING_TYPE"),
                tax_included_type: row.get("TAX_INCLUDED_TYPE"),
                memo_id: row.get("MEMO_ID"),
                memo_text: row.get("MEMO_TEXT"),
                is_disabled: row.get("IS_DISABLED"),
                is_scheduled: row.get("IS_SCHEDULED"),
                entry_dt: row.get("ENTRY_DT"),
                update_dt: row.get("UPDATE_DT"),
                cancel_role: row.get("CANCEL_ROLE"),
                cancel_partner_date: row.get("CANCEL_PARTNER_DATE"),
            }),
            None => Err(TransactionError::NotFound),
        }
    }
}
