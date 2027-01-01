use sqlx::sqlite::SqlitePool;
use sqlx::Row;
use crate::crypto::Crypto;
use crate::security::{derive_encryption_key, SecurityError};
use crate::sql_queries;
use crate::consts::REENCRYPT_ROWID_ALIAS;
pub use crate::types::encryption::{EncryptedField, EncryptionError};

impl std::fmt::Display for EncryptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EncryptionError::DatabaseError(e) => write!(f, "Database error: {}", e),
            EncryptionError::SecurityError(e) => write!(f, "Security error: {}", e),
            EncryptionError::DecryptionFailed(e) => write!(f, "Decryption failed: {}", e),
            EncryptionError::EncryptionFailed(e) => write!(f, "Encryption failed: {}", e),
            EncryptionError::NoEncryptedFields => write!(f, "No encrypted fields defined"),
            EncryptionError::InvalidIdentifier(name) => {
                write!(f, "Invalid SQL identifier: {}", name)
            }
            EncryptionError::IneligibleField(reason) => {
                write!(f, "Field cannot be encrypted: {}", reason)
            }
        }
    }
}

impl std::error::Error for EncryptionError {}

/// Validate a table or column name before it is interpolated into SQL.
///
/// Identifiers can never be bound as parameters, so the only safe option is to
/// restrict them to a conservative character set and length.
fn validate_sql_identifier(name: &str) -> Result<(), EncryptionError> {
    let valid = !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !name.starts_with(|c: char| c.is_ascii_digit());

    if valid {
        Ok(())
    } else {
        Err(EncryptionError::InvalidIdentifier(name.to_string()))
    }
}

impl From<sqlx::Error> for EncryptionError {
    fn from(err: sqlx::Error) -> Self {
        EncryptionError::DatabaseError(err)
    }
}

impl From<SecurityError> for EncryptionError {
    fn from(err: SecurityError) -> Self {
        EncryptionError::SecurityError(err)
    }
}

pub struct EncryptionService {
    pool: SqlitePool,
}

/// AES-GCM associated data that ties a ciphertext to one cell: table,
/// column, owner and row (Devin security review, round 3). A value copied
/// to another row, column or user then fails to decrypt instead of being
/// shown as if it belonged there. SQLite names are case-insensitive, so
/// they are upper-cased to match however a caller spells them.
pub fn field_aad(table_name: &str, column_name: &str, user_id: i64, rowid: i64) -> Vec<u8> {
    format!(
        "KakeiBon field v1\0{}\0{}\0{}\0{}",
        table_name.to_ascii_uppercase(),
        column_name.to_ascii_uppercase(),
        user_id,
        rowid
    )
    .into_bytes()
}

impl EncryptionService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Get all active encrypted fields
    pub async fn get_encrypted_fields(&self) -> Result<Vec<EncryptedField>, EncryptionError> {
        let rows = sqlx::query(sql_queries::ENCRYPTION_GET_ACTIVE_FIELDS)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.iter().map(Self::encrypted_field_from_row).collect())
    }

    /// `get_encrypted_fields` on the caller's transaction.
    async fn get_encrypted_fields_in_tx<'c>(
        &self,
        tx: &mut sqlx::Transaction<'c, sqlx::Sqlite>,
    ) -> Result<Vec<EncryptedField>, EncryptionError> {
        let rows = sqlx::query(sql_queries::ENCRYPTION_GET_ACTIVE_FIELDS)
            .fetch_all(&mut **tx)
            .await?;
        Ok(rows.iter().map(Self::encrypted_field_from_row).collect())
    }

    fn encrypted_field_from_row(row: &sqlx::sqlite::SqliteRow) -> EncryptedField {
        EncryptedField {
            field_id: row.get("FIELD_ID"),
            table_name: row.get("TABLE_NAME"),
            column_name: row.get("COLUMN_NAME"),
            description: row.get("DESCRIPTION"),
            is_active: row.get::<i64, _>("IS_ACTIVE") == 1,
        }
    }

    /// Register a new encrypted field
    pub async fn register_encrypted_field(
        &self,
        table_name: &str,
        column_name: &str,
        description: Option<&str>,
    ) -> Result<i64, EncryptionError> {
        validate_sql_identifier(table_name)?;
        validate_sql_identifier(column_name)?;

        // Check and insert in one transaction, so no plaintext value can land
        // in the column between the eligibility check and the registration.
        let mut tx = self.pool.begin().await?;
        Self::ensure_field_eligible(&mut tx, table_name, column_name).await?;

        let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let next_id: i64 = sqlx::query_scalar(sql_queries::ENCRYPTION_GET_NEXT_FIELD_ID)
            .fetch_one(&mut *tx)
            .await?;

        sqlx::query(sql_queries::ENCRYPTION_INSERT_FIELD)
            .bind(next_id)
            .bind(table_name)
            .bind(column_name)
            .bind(description)
            .bind(now)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;

        Ok(next_id)
    }

    /// Reject a field that password re-encryption could not handle
    /// (latent-audit L27). Every registered field is decrypted and
    /// re-encrypted on each password change, so a column holding plaintext
    /// or non-text values would make every password change fail. A field
    /// must be a TEXT column of a per-user table (one with USER_ID) other
    /// than USERS, and must not hold any values yet: existing values were
    /// never encrypted, and nothing encrypts them retroactively. The table
    /// must be an ordinary rowid table, since re-encryption updates rows by
    /// ROWID.
    async fn ensure_field_eligible(
        tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
        table_name: &str,
        column_name: &str,
    ) -> Result<(), EncryptionError> {
        let field = format!("{}.{}", table_name, column_name);
        if table_name.eq_ignore_ascii_case("USERS") {
            return Err(EncryptionError::IneligibleField(format!(
                "{} holds credentials and key material",
                field
            )));
        }

        let table_kind: Option<(String, i64)> = sqlx::query_as(sql_queries::ENCRYPTION_GET_TABLE_KIND)
            .bind(table_name)
            .fetch_optional(&mut **tx)
            .await?;
        match table_kind {
            Some((kind, without_rowid)) if kind == "table" && without_rowid == 0 => {}
            Some(_) => {
                return Err(EncryptionError::IneligibleField(format!(
                    "{} is not an ordinary rowid table",
                    table_name
                )));
            }
            None => {
                return Err(EncryptionError::IneligibleField(format!(
                    "{} does not exist",
                    table_name
                )));
            }
        }

        // A declared ROWID column shadows the real rowid that re-encryption
        // reads and updates by.
        let declared_rowid: Option<String> = sqlx::query_scalar(sql_queries::ENCRYPTION_GET_COLUMN_TYPE)
            .bind(table_name)
            .bind("ROWID")
            .fetch_optional(&mut **tx)
            .await?;
        if declared_rowid.is_some() {
            return Err(EncryptionError::IneligibleField(format!(
                "{} declares a ROWID column",
                table_name
            )));
        }

        let user_id_type: Option<String> = sqlx::query_scalar(sql_queries::ENCRYPTION_GET_COLUMN_TYPE)
            .bind(table_name)
            .bind("USER_ID")
            .fetch_optional(&mut **tx)
            .await?;
        if user_id_type.is_none() {
            return Err(EncryptionError::IneligibleField(format!(
                "{} is not a per-user table",
                table_name
            )));
        }

        let column_type: Option<String> = sqlx::query_scalar(sql_queries::ENCRYPTION_GET_COLUMN_TYPE)
            .bind(table_name)
            .bind(column_name)
            .fetch_optional(&mut **tx)
            .await?;
        match column_type.as_deref() {
            Some("TEXT") => {}
            Some(other) => {
                return Err(EncryptionError::IneligibleField(format!(
                    "{} is {}, not TEXT",
                    field, other
                )));
            }
            None => {
                return Err(EncryptionError::IneligibleField(format!(
                    "{} does not exist",
                    field
                )));
            }
        }

        // Identifiers were validated by the caller and confirmed to exist.
        let has_values_query = format!(
            "SELECT EXISTS (SELECT 1 FROM {} WHERE {} IS NOT NULL)",
            table_name, column_name
        );
        let has_values: bool = sqlx::query_scalar(&has_values_query)
            .fetch_one(&mut **tx)
            .await?;
        if has_values {
            return Err(EncryptionError::IneligibleField(format!(
                "{} already holds unencrypted values",
                field
            )));
        }

        Ok(())
    }

    /// Whether the user has a non-NULL value in any active encrypted field
    /// (latent-audit L23). Such values can be decrypted only with the
    /// user's current password, so a password reset by an administrator
    /// must not happen while one exists.
    ///
    /// Runs on the caller's transaction so the check and the password
    /// update that depends on it see the same data.
    pub async fn user_has_encrypted_values_in_tx<'c>(
        &self,
        tx: &mut sqlx::Transaction<'c, sqlx::Sqlite>,
        user_id: i64,
    ) -> Result<bool, EncryptionError> {
        for field in self.get_encrypted_fields_in_tx(tx).await? {
            // Identifiers cannot be bound, so validate them before interpolating.
            validate_sql_identifier(&field.table_name)?;
            validate_sql_identifier(&field.column_name)?;
            let query =
                sql_queries::encryption_user_has_value(&field.table_name, &field.column_name);
            let exists: i64 = sqlx::query_scalar(&query)
                .bind(user_id)
                .fetch_one(&mut **tx)
                .await?;
            if exists != 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Re-encrypt all encrypted fields for a user, committing its own
    /// transaction. Kept for tests and any caller that doesn't need to
    /// share a transaction with a subsequent password-hash update; the
    /// production password-change path uses
    /// [`re_encrypt_user_data_in_tx`] so the re-encryption and the
    /// `USERS.PAW` update commit atomically (Fable-5 review #5).
    pub async fn re_encrypt_user_data(
        &self,
        user_id: i64,
        old_password: &str,
        new_password: &str,
    ) -> Result<(), EncryptionError> {
        let mut tx = self.pool.begin().await?;
        self.re_encrypt_user_data_in_tx(&mut tx, user_id, old_password, new_password).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Re-encrypt all encrypted fields for a user inside an existing
    /// transaction. The caller owns the `BEGIN`/`COMMIT` so that a
    /// password-change flow can bundle re-encryption, the
    /// `USERS.PAW` update, and optional username update into a single
    /// atomic step. If any step fails (or the process dies mid-write),
    /// the transaction rolls back and the DB is left with either the
    /// old key + old hash *or* the new key + new hash — never the
    /// "new key + old hash" state that would strand every encrypted
    /// value behind a password nobody knows (Fable-5 review #5).
    pub async fn re_encrypt_user_data_in_tx<'c>(
        &self,
        tx: &mut sqlx::Transaction<'c, sqlx::Sqlite>,
        user_id: i64,
        old_password: &str,
        new_password: &str,
    ) -> Result<(), EncryptionError> {
        // Get all encrypted fields
        let encrypted_fields = self.get_encrypted_fields().await?;

        if encrypted_fields.is_empty() {
            return Ok(());
        }

        // Derive encryption keys from the per-user salt persisted in USERS
        // (Fable-5 review #15). The pre-fix code used
        // `user_id.to_le_bytes()`, which meant every install shared the
        // same 8-byte salt for user_id = 1 and made rainbow-table
        // pre-computation on a stolen DB trivial.
        let salt = self.get_user_salt(user_id).await?;
        let old_key = derive_encryption_key(old_password, &salt)?;
        let new_key = derive_encryption_key(new_password, &salt)?;

        let old_crypto = Crypto::new(old_key);
        let new_crypto = Crypto::new(new_key);

        // Group fields by table
        let mut tables: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        for field in &encrypted_fields {
            tables.entry(field.table_name.clone())
                .or_insert_with(Vec::new)
                .push(field.column_name.clone());
        }

        // Re-encrypt data for each table
        for (table_name, columns) in tables {
            // Identifiers cannot be bound, so validate them before interpolating
            validate_sql_identifier(&table_name)?;
            for column in &columns {
                validate_sql_identifier(column)?;
            }

            // Build SELECT query.
            //
            // Fable-5 review #14 — the pre-fix shape used
            // `fetch_optional` (reads one row) and later
            // `UPDATE ... WHERE USER_ID = ?` (writes every row for the
            // user). If a user had multiple rows in the same table
            // (e.g., multiple TRANSACTIONS_HEADER with encrypted memos),
            // only the first row's decrypted plaintext was re-encrypted
            // and then **stamped over every other row**, permanently
            // destroying the other rows' data.
            //
            // Fix: read every row with its `ROWID` and re-encrypt each
            // one independently, then UPDATE that specific row by
            // `ROWID`. `ROWID` is guaranteed for every non-WITHOUT-ROWID
            // table in SQLite and is stable within a transaction, so
            // it's the right cheap PK for this loop even when the table
            // uses a composite or non-integer primary key.
            //
            // Every result column gets an explicit `AS` name so the loop
            // below reads it by name: without `AS`, SQLite leaves the
            // result column's name unspecified (a ROWID alias may come back
            // as the primary key's column name).
            let column_list = columns
                .iter()
                .map(|column| format!("{column} AS {column}"))
                .collect::<Vec<_>>()
                .join(", ");
            let select_query = format!(
                "SELECT ROWID AS {}, {} FROM {} WHERE USER_ID = ?",
                REENCRYPT_ROWID_ALIAS, column_list, table_name
            );

            // Fetch every encrypted row for this user (not just the first).
            let rows = sqlx::query(&select_query)
                .bind(user_id)
                .fetch_all(&mut **tx)
                .await?;

            for row in rows {
                let rowid: i64 = row
                    .try_get(REENCRYPT_ROWID_ALIAS)
                    .map_err(EncryptionError::DatabaseError)?;

                // Decrypt and re-encrypt each field for this specific row.
                let mut updates = Vec::new();
                for column in &columns {
                    // A decode failure here would otherwise skip the column and
                    // leave it encrypted with the old key, making it permanently
                    // unreadable after the password change.
                    let encrypted_value: Option<String> = row
                        .try_get(column.as_str())
                        .map_err(EncryptionError::DatabaseError)?;

                    if let Some(encrypted_value) = encrypted_value {
                        // The row keeps its ROWID, so the same cell context
                        // serves both keys.
                        let aad = field_aad(&table_name, column, user_id, rowid);

                        // Decrypt with old key
                        let decrypted = old_crypto.decrypt(&encrypted_value, &aad)
                            .map_err(|e| EncryptionError::DecryptionFailed(e.to_string()))?;

                        // Re-encrypt with new key
                        let re_encrypted = new_crypto.encrypt(&decrypted, &aad)
                            .map_err(|e| EncryptionError::EncryptionFailed(e.to_string()))?;

                        updates.push((column.clone(), re_encrypted));
                    }
                }

                // Build and execute UPDATE query for THIS row only.
                if !updates.is_empty() {
                    let set_clause = updates.iter()
                        .map(|(col, _)| format!("{} = ?", col))
                        .collect::<Vec<_>>()
                        .join(", ");

                    let update_query = format!(
                        "UPDATE {} SET {} WHERE ROWID = ?",
                        table_name, set_clause
                    );

                    let mut query = sqlx::query(&update_query);
                    for (_, value) in &updates {
                        query = query.bind(value);
                    }
                    query = query.bind(rowid);

                    query.execute(&mut **tx).await?;
                }
            }
        }

        Ok(())
    }

    /// Encrypt one cell's value for a user. The ciphertext is bound to
    /// `table_name`, `column_name`, `user_id` and `rowid` (see
    /// [`field_aad`]), so insert the row first and encrypt with its ROWID.
    pub async fn encrypt_field(
        &self,
        user_id: i64,
        password: &str,
        table_name: &str,
        column_name: &str,
        rowid: i64,
        plaintext: &str,
    ) -> Result<String, EncryptionError> {
        let salt = self.get_user_salt(user_id).await?;
        let key = derive_encryption_key(password, &salt)?;
        let crypto = Crypto::new(key);
        let aad = field_aad(table_name, column_name, user_id, rowid);

        crypto.encrypt(plaintext, &aad)
            .map_err(|e| EncryptionError::EncryptionFailed(e.to_string()))
    }

    /// Decrypt one cell's value for a user. The cell must be the one the
    /// value was encrypted for; a value copied elsewhere fails.
    pub async fn decrypt_field(
        &self,
        user_id: i64,
        password: &str,
        table_name: &str,
        column_name: &str,
        rowid: i64,
        ciphertext: &str,
    ) -> Result<String, EncryptionError> {
        let salt = self.get_user_salt(user_id).await?;
        let key = derive_encryption_key(password, &salt)?;
        let crypto = Crypto::new(key);
        let aad = field_aad(table_name, column_name, user_id, rowid);

        crypto.decrypt(ciphertext, &aad)
            .map_err(|e| EncryptionError::DecryptionFailed(e.to_string()))
    }

    /// Fetch the per-user Argon2 encryption salt stored in
    /// `USERS.ENCRYPTION_SALT`. Errors when the user is missing, or when
    /// the salt column is NULL (the migration `migrate_encryption_salt`
    /// backfills every legacy row, so a NULL here after startup means
    /// something skipped the register/backfill path and needs
    /// investigation, not silent fallback to the predictable
    /// `user_id.to_le_bytes()` salt the fix is replacing).
    async fn get_user_salt(&self, user_id: i64) -> Result<Vec<u8>, EncryptionError> {
        let salt: Option<Vec<u8>> = sqlx::query_scalar(sql_queries::USER_GET_ENCRYPTION_SALT)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?
            .flatten();
        salt.ok_or_else(|| EncryptionError::SecurityError(SecurityError::DerivationError(
            format!("Encryption salt not found for user {}", user_id),
        )))
    }
}

#[cfg(test)]
#[path = "unit_tests/encryption.rs"]
mod tests;

#[cfg(test)]
#[path = "latent_audit/encryption.rs"]
mod latent_audit;
