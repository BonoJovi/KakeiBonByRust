use super::*;

impl TransactionService {
    /// Compute what `TOTAL_AMOUNT` should be for a transaction header given
    /// its current details and saved `TAX_ROUNDING_TYPE` / `TAX_INCLUDED_TYPE`. The frontend calls
    /// this after a detail edit to find out whether the header total it has
    /// cached is still correct, and prompts the user before overwriting it.
    ///
    /// Returns `None` when the header has no details: there is nothing to
    /// recommend, and a `0` would prompt the user to wipe a total entered
    /// directly on the header (latent-audit H4).
    pub async fn compute_recommended_total(
        &self,
        user_id: i64,
        transaction_id: i64,
    ) -> Result<Option<i64>, TransactionError> {
        let header_row = sqlx::query(sql_queries::TRANSACTION_HEADER_GET_TAX_SETTINGS)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(TransactionError::NotFound)?;
        let rounding_type: i64 = header_row.get("TAX_ROUNDING_TYPE");
        let included_type: i64 = header_row.get("TAX_INCLUDED_TYPE");

        // A cancelled expense and its refund keep their total (the refund is
        // the whole amount), so there is no other total to offer.
        if self.find_cancellation(user_id, transaction_id).await?.is_some() {
            return Ok(None);
        }

        let detail_rows = sqlx::query(sql_queries::TRANSACTION_DETAIL_GET_FOR_RECALCULATION)
            .bind(transaction_id)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await?;

        let details: Vec<DetailForRecalculation> = detail_rows
            .iter()
            .map(|r| DetailForRecalculation {
                amount: r.get("AMOUNT"),
                amount_including_tax: r.get("AMOUNT_INCLUDING_TAX"),
                tax_rate: r.get("TAX_RATE"),
            })
            .collect();

        if details.is_empty() {
            return Ok(None);
        }

        Ok(Some(calculate_recommended_total_with_settings(
            &details,
            rounding_type,
            included_type,
        )))
    }

    /// Recompute every transaction header's `TOTAL_AMOUNT` for `user_id`
    /// from the current details, and persist the result. Wraps the whole
    /// pass in a single SQL transaction so a failure mid-flight rolls back
    /// every change. A timestamped copy of the DB file is taken first
    /// (after a WAL checkpoint) so the user can roll the data back even
    /// after the transaction commits — see `restore_totals_from_backup`.
    pub async fn recalculate_all_transaction_totals(
        &self,
        user_id: i64,
    ) -> Result<RecalculationSummary, TransactionError> {
        let backup_path = self.backup_db_before_recalculation().await?;

        let mut tx = self.pool.begin().await?;

        let header_rows = load_headers_for_recalculation(&mut tx, user_id).await?;

        let mut details_by_transaction = load_details_by_transaction(&mut tx, user_id).await?;

        let cancelled_ids = load_cancelled_transaction_ids(&mut tx, user_id).await?;

        let total_headers = header_rows.len() as i64;
        let mut settings_corrected = 0i64;
        let mut total_overwritten = 0i64;
        let mut skipped = 0i64;
        let mut changes: Vec<RecalculationChangeEntry> = Vec::new();
        let mut journal: Vec<RecalculationJournalEntry> = Vec::new();

        for header_row in header_rows {
            let transaction_id: i64 = header_row.get("TRANSACTION_ID");
            let transaction_date: String = header_row.get("TRANSACTION_DATE");
            let rounding_before: i64 = header_row.get("TAX_ROUNDING_TYPE");
            let included_before: i64 = header_row.get("TAX_INCLUDED_TYPE");
            let total_before: i64 = header_row.get("TOTAL_AMOUNT");

            // Take the pre-loaded details for this header (removing to
            // release memory as we go); a header with no detail rows
            // yields an empty Vec, matching the prior fetch behaviour.
            let details = details_by_transaction.remove(&transaction_id).unwrap_or_default();

            // A header without details (e.g. a salary entered as a bare
            // total) has nothing to recompute from: every pattern yields 0,
            // which would overwrite the user's TOTAL_AMOUNT with 0
            // (latent-audit H4). Leave it untouched, like a cancelled pair.
            if cancelled_ids.contains(&transaction_id) || details.is_empty() {
                skipped += 1;
                continue;
            }
            let detail_amounts: Vec<i64> = details.iter().map(|d| d.amount).collect();

            // First, prefer to keep the user-entered TOTAL_AMOUNT verbatim by
            // searching for a (rounding, included) pattern that reproduces it.
            // If we find one, the only correction we need to make is to the
            // header's tax setting columns. If we do not, we fall back to
            // overwriting TOTAL_AMOUNT with what the *existing* settings
            // produce, since the user's entry is then internally inconsistent
            // with the details and we have no signal to prefer it.
            match find_matching_pattern(
                &details,
                total_before,
                (rounding_before, included_before),
            ) {
                Some((rounding_after, included_after))
                    if rounding_after == rounding_before
                        && included_after == included_before =>
                {
                    skipped += 1;
                }
                Some((rounding_after, included_after)) => {
                    sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE_TAX_SETTINGS_ONLY)
                        .bind(rounding_after)
                        .bind(included_after)
                        .bind(transaction_id)
                        .bind(user_id)
                        .execute(&mut *tx)
                        .await?;
                    settings_corrected += 1;
                    let (change, entry) = get_recalculation_change_records(
                        transaction_id,
                        &transaction_date,
                        &detail_amounts,
                        RecalculationHeaderState { total_amount: total_before, tax_rounding_type: rounding_before, tax_included_type: included_before },
                        RecalculationHeaderState { total_amount: total_before, tax_rounding_type: rounding_after, tax_included_type: included_after },
                        "settings_corrected",
                    );
                    changes.push(change);
                    journal.push(entry);
                }
                None => {
                    let total_after = calculate_recommended_total_with_settings(
                        &details,
                        rounding_before,
                        included_before,
                    );
                    if total_after == total_before {
                        // No pattern matched and the existing settings still
                        // happen to land on the existing total. Nothing to do.
                        skipped += 1;
                    } else {
                        sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE_TOTAL_ONLY)
                            .bind(total_after)
                            .bind(transaction_id)
                            .bind(user_id)
                            .execute(&mut *tx)
                            .await?;
                        total_overwritten += 1;
                        let (change, entry) = get_recalculation_change_records(
                            transaction_id,
                            &transaction_date,
                            &detail_amounts,
                            RecalculationHeaderState { total_amount: total_before, tax_rounding_type: rounding_before, tax_included_type: included_before },
                            RecalculationHeaderState { total_amount: total_after, tax_rounding_type: rounding_before, tax_included_type: included_before },
                            "total_overwritten",
                        );
                        changes.push(change);
                        journal.push(entry);
                    }
                }
            }
        }

        add_recalculation_journal(&mut tx, &backup_path, user_id, journal).await?;

        tx.commit().await?;

        Ok(RecalculationSummary {
            total_headers,
            settings_corrected,
            total_overwritten,
            skipped,
            backup_path: backup_path.to_string_lossy().to_string(),
            changes,
        })
    }

    /// Checkpoint the WAL and copy the DB file to a new timestamped backup
    /// next to it. Returns the backup's path.
    async fn backup_db_before_recalculation(&self) -> Result<std::path::PathBuf, TransactionError> {
        // Force the WAL log into the main DB file before we copy it; otherwise
        // the backup would miss any writes that have not been checkpointed yet.
        sqlx::query("PRAGMA wal_checkpoint(FULL)")
            .execute(&self.pool)
            .await?;

        // Build a timestamped backup path next to the live DB and copy.
        let main_path = &self.database_path;
        let dir = main_path.parent().ok_or_else(|| {
            TransactionError::DatabaseError("DB path has no parent directory".to_string())
        })?;
        // Each run gets its own backup (and therefore its own change
        // journal): millisecond precision plus a numeric suffix when a file
        // with that name already exists. Two runs in the same second used to
        // share one path, so the second overwrote the first run's backup and
        // journal and the first rollback restored nothing (CodeRabbit on
        // #147).
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S_%3f");
        let file_name = main_path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let base_name = format!("{}{}{}", file_name, crate::consts::RECALCULATION_BACKUP_MARKER, timestamp);
        let mut backup_path = dir.join(&base_name);
        let mut suffix = 2;
        while backup_path.exists() {
            backup_path = dir.join(format!("{}_{}", base_name, suffix));
            suffix += 1;
        }
        std::fs::copy(main_path, &backup_path).map_err(|e| {
            TransactionError::DatabaseError(format!(
                "Failed to copy DB to backup path {:?}: {}",
                backup_path, e
            ))
        })?;
        Ok(backup_path)
    }

    /// Roll back a `recalculate_all_transaction_totals` run, using the change
    /// journal written next to its backup (`<backup>.changes.json`).
    ///
    /// Only the headers the recalculation changed are touched, and for each of them
    /// the three columns it may have changed (`TOTAL_AMOUNT`,
    /// `TAX_ROUNDING_TYPE`, `TAX_INCLUDED_TYPE`) are reverted together — and
    /// only while the row still holds exactly what the recalculation wrote, so a
    /// rollback never erases an edit made after the recalculation ran
    /// (latent-audit M9). The backup DB file itself stays untouched as a
    /// full copy for manual recovery.
    pub async fn restore_totals_from_backup(
        &self,
        user_id: i64,
        backup_path: &str,
    ) -> Result<RestoreSummary, TransactionError> {
        let backup = std::path::Path::new(backup_path);
        if !backup.exists() {
            return Err(TransactionError::ValidationError(format!(
                "Backup file does not exist: {}",
                backup_path
            )));
        }
        // Only allow paths that live in the same directory as the live DB.
        // Stops a hostile caller from passing an arbitrary file path that
        // ATTACH would happily open.
        let main_dir = self
            .database_path
            .parent()
            .map(|p| p.to_path_buf())
            .ok_or_else(|| {
                TransactionError::DatabaseError("DB path has no parent directory".to_string())
            })?;
        // Canonicalize both sides so `..` segments and symlinks cannot be used
        // to point ATTACH at a file outside the DB directory.
        let main_dir = main_dir.canonicalize().unwrap_or(main_dir);
        let backup_dir = backup
            .parent()
            .map(|p| p.canonicalize().unwrap_or_else(|_| p.to_path_buf()))
            .ok_or_else(|| {
                TransactionError::ValidationError(
                    "Backup path has no parent directory".to_string(),
                )
            })?;
        if backup_dir != main_dir {
            return Err(TransactionError::ValidationError(format!(
                "Backup must live in the kakeibon DB directory ({:?})",
                main_dir
            )));
        }

        let backup_name = get_backup_name(backup);
        let journal_json: String = sqlx::query_scalar(sql_queries::TRANSACTION_GET_RECALCULATION_JOURNAL)
            .bind(&backup_name)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| {
                TransactionError::ValidationError(format!(
                    "Recalc change journal not found for backup: {}",
                    backup_path
                ))
            })?;
        let journal: RecalculationJournal = serde_json::from_str(&journal_json).map_err(|e| {
            TransactionError::ValidationError(format!("Invalid recalc change journal: {}", e))
        })?;
        if journal.user_id != user_id {
            return Err(TransactionError::ValidationError(
                "Backup belongs to a different user".to_string(),
            ));
        }

        // Revert only the headers the recalculation changed, all three columns, and
        // only while each still holds exactly what the recalculation wrote. A header
        // edited after the recalculation keeps the user's edit (latent-audit M9).
        let mut tx = self.pool.begin().await?;
        let mut restored = 0i64;
        for entry in &journal.changes {
            let result = sqlx::query(sql_queries::TRANSACTION_HEADER_REVERT_RECALCULATION)
                .bind(entry.before.total_amount)
                .bind(entry.before.tax_rounding_type)
                .bind(entry.before.tax_included_type)
                .bind(entry.transaction_id)
                .bind(user_id)
                .bind(entry.after.total_amount)
                .bind(entry.after.tax_rounding_type)
                .bind(entry.after.tax_included_type)
                .execute(&mut *tx)
                .await?;
            restored += result.rows_affected() as i64;
        }
        tx.commit().await?;

        Ok(RestoreSummary { restored })
    }

    /// Set `TOTAL_AMOUNT` on a transaction header without touching any other
    /// field. The frontend reaches for this after the user confirms the
    /// "header total drifted from details" prompt.
    pub async fn update_transaction_header_total(
        &self,
        user_id: i64,
        transaction_id: i64,
        new_total: i64,
    ) -> Result<(), TransactionError> {
        if new_total < 0 || new_total > consts::MAX_AMOUNT {
            return Err(TransactionError::ValidationError(
                "Amount must be between 0 and 999,999,999".to_string(),
            ));
        }

        // The total of a cancelled pair stays equal on both sides.
        if self.find_cancellation(user_id, transaction_id).await?.is_some() {
            let current = self.get_transaction_header(user_id, transaction_id).await?;
            if current.total_amount != new_total {
                return Err(TransactionError::CancellationLocked);
            }
        }

        let result = sqlx::query(sql_queries::TRANSACTION_HEADER_UPDATE_TOTAL_ONLY)
            .bind(new_total)
            .bind(transaction_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(TransactionError::NotFound);
        }

        Ok(())
    }
}

/// Every header of `user_id`, oldest first, with the columns the recalculation
/// reads.
async fn load_headers_for_recalculation(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
) -> Result<Vec<sqlx::sqlite::SqliteRow>, TransactionError> {
    // Load every header for this user up front. Holding them in memory
    // keeps the hot loop below from interleaving SELECT cursors with
    // UPDATE statements on the same transaction.
    let header_rows = sqlx::query(
        "SELECT TRANSACTION_ID, TRANSACTION_DATE, TAX_ROUNDING_TYPE, TAX_INCLUDED_TYPE, TOTAL_AMOUNT \
         FROM TRANSACTIONS_HEADER WHERE USER_ID = ? \
         ORDER BY TRANSACTION_DATE, TRANSACTION_ID",
    )
    .bind(user_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(header_rows)
}

/// TRANSACTION_IDs on either side of a cancellation pair of `user_id`.
async fn load_cancelled_transaction_ids(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
) -> Result<std::collections::HashSet<i64>, TransactionError> {
    // A cancelled pair keeps equal totals on both sides, so the recalculation
    // leaves both of its headers as they are.
    let cancelled_ids: std::collections::HashSet<i64> =
        sqlx::query_scalar(sql_queries::TRANSACTION_CANCELLATION_IDS_FOR_USER)
            .bind(user_id)
            .bind(user_id)
            .fetch_all(&mut **tx)
            .await?
            .into_iter()
            .collect();
    Ok(cancelled_ids)
}

/// Every detail row of `user_id`, bucketed by TRANSACTION_ID.
async fn load_details_by_transaction(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    user_id: i64,
) -> Result<std::collections::HashMap<i64, Vec<DetailForRecalculation>>, TransactionError> {
    // PR12 (Fable-5 #32): fetch every detail row for the user in
    // one query and bucket by TRANSACTION_ID before the loop below,
    // instead of running one SELECT per header. On a database with
    // 1000 headers this collapses 1001 queries to 2. The SQL's
    // `ORDER BY TRANSACTION_ID, DETAIL_ID` preserves the in-detail
    // ordering the single-transaction query used to give us, so
    // `detail_amounts` and the tax-recompute inputs are identical.
    let all_detail_rows =
        sqlx::query(sql_queries::TRANSACTION_DETAIL_GET_ALL_FOR_USER_RECALCULATION)
            .bind(user_id)
            .fetch_all(&mut **tx)
            .await?;
    let mut details_by_transaction: std::collections::HashMap<i64, Vec<DetailForRecalculation>> =
        std::collections::HashMap::new();
    for row in all_detail_rows {
        let transaction_id: i64 = row.get("TRANSACTION_ID");
        details_by_transaction.entry(transaction_id).or_default().push(DetailForRecalculation {
            amount: row.get("AMOUNT"),
            amount_including_tax: row.get("AMOUNT_INCLUDING_TAX"),
            tax_rate: row.get("TAX_RATE"),
        });
    }
    Ok(details_by_transaction)
}

/// The list entry and the journal entry for one header the recalculation changed.
fn get_recalculation_change_records(
    transaction_id: i64,
    transaction_date: &str,
    detail_amounts: &[i64],
    before: RecalculationHeaderState,
    after: RecalculationHeaderState,
    change_type: &str,
) -> (RecalculationChangeEntry, RecalculationJournalEntry) {
    let change = RecalculationChangeEntry {
        transaction_date: transaction_date.to_string(),
        detail_amounts: detail_amounts.to_vec(),
        total_amount_before: before.total_amount,
        total_amount_after: after.total_amount,
        tax_rounding_type_before: before.tax_rounding_type,
        tax_rounding_type_after: after.tax_rounding_type,
        tax_included_type_before: before.tax_included_type,
        tax_included_type_after: after.tax_included_type,
        change_type: change_type.to_string(),
    };
    (change, RecalculationJournalEntry { transaction_id, before, after })
}

/// The journal's key: the backup's file name (it lives beside the database).
fn get_backup_name(backup_path: &std::path::Path) -> String {
    backup_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Store the change journal in the recalculation's own transaction, inside
/// the user's encrypted database: written next to the backup it was a
/// plain file showing the amounts before and after.
async fn add_recalculation_journal(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    backup_path: &std::path::Path,
    user_id: i64,
    journal: Vec<RecalculationJournalEntry>,
) -> Result<(), TransactionError> {
    let journal = RecalculationJournal { user_id, changes: journal };
    let journal_json = serde_json::to_string(&journal).map_err(|e| {
        TransactionError::DatabaseError(format!("Failed to serialize recalc journal: {}", e))
    })?;
    sqlx::query(sql_queries::TRANSACTION_INSERT_RECALCULATION_JOURNAL)
        .bind(get_backup_name(backup_path))
        .bind(user_id)
        .bind(journal_json)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
