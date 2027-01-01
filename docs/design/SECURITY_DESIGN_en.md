# Security Design

**Last Updated**: 2026-12-31 JST  
**Source of truth**: the code. When this document disagrees with it, the code is right and this document is fixed.

---

## Table of Contents

1. [Overview](#overview)
2. [Passwords](#passwords)
3. [Data file encryption](#data-file-encryption)
4. [Field encryption](#field-encryption)
5. [Login and permissions](#login-and-permissions)
6. [Input and screen protection](#input-and-screen-protection)
7. [Threats and countermeasures](#threats-and-countermeasures)
8. [Tests and reviews](#tests-and-reviews)
9. [Related documents](#related-documents)

---

## Overview

KakeiBon is a desktop app that runs on one computer. Its data is kept only in SQLite files on that computer (in `~/.kakeibon/`) and is never sent over the network. Each user's household data is in a separate file, encrypted with its own key.

### What is protected

- Login passwords
- Each user's household data (neither other users nor anyone who obtains the files can read it)

### Assumptions and out of scope

- The computer and its OS user account are assumed to be controlled by their owner. Access to the database file is left to the OS.
- The common file (`KakeiBonCommon.sqlite3`) is not encrypted. It holds user names, password hashes, wrapped keys and the reset log.
- There is no network communication and no external service integration.

---

## Passwords

### How they are stored

Passwords themselves are never stored. Only an Argon2id hash (a one-way transformation) is stored, in `USERS.PAW`.

- Implementation: `hash_password` / `verify_password` in `src/security.rs`
- A new random salt is made for every hash. The result is stored as a PHC string (algorithm, parameters and salt included).
- Parameters are the argon2 crate defaults.
- Comparison is done by the argon2 crate, so the time taken does not depend on whether the password matches.

### Password rules

- At least 16 characters (`MIN_PASSWORD_LENGTH`, in `src/consts.rs` and `res/js/consts.js`). Whitespace only is rejected.
- Length is counted in characters (`.chars().count()` in the backend, `[...password].length` in the frontend), so both sides agree on Japanese text.
- No character-class rules (mixing letters, digits and symbols is not required).
- The backend check is `validate_password` in `src/validation.rs`. Every command that receives a password runs it; the screen check alone is not trusted.

### Changing and resetting passwords

| Operation | Who | Condition |
|-----------|-----|-----------|
| Change one's own password | The user (administrator included) | Current password required |
| Reset another user's password | Administrator only | General users only. Recorded, and the user is told |
| Reset the administrator's password | Administrator (before login) | Recovery code required |
| Rename another user | Administrator only | No password needed |
| Rename oneself | The user | Current password required |

- Changing one's own password rewraps the data file key with the new password (and, for the administrator, the secret key too). Any field-encrypted values are re-encrypted with the new key as well, and the new hash is stored, all in a single transaction (`change_password_in_tx` in `src/services/user_management.rs`). If anything fails, the data is left with either the old key and old password or the new key and new password, never a mix.
- An administrator reset rewraps the data file key using the sealed copy ([Password reset by the administrator](#password-reset-by-the-administrator)).

---

## Data file encryption

### How the files are split

| File | Contents | Encryption |
|------|----------|------------|
| `~/.kakeibon/KakeiBonCommon.sqlite3` | Users (`USERS`), key tables (`USER_DATABASE_KEYS` / `ADMIN_KEYS`), the reset log (`PASSWORD_RESET_LOG`), text used before login | None |
| `~/.kakeibon/users/<USER_ID>.sqlite3` | That user's budget data (their rows only) | Whole file, with SQLCipher |

- Each user's file is encrypted with its own random 256-bit key (`generate_database_key` in `src/database_key.rs`). It is opened at login (`src/user_database.rs`) and closed at logout.
- The key itself is never stored. The common file stores only two wrapped copies:
  - wrapped with the user's password: AES-256-GCM under a key made from the password with Argon2id (purpose string `KEY_WRAP_CONTEXT`, 16-byte salt). The purpose and user ID go into the associated data, so a wrap copied to another user's row does not open.
  - sealed with the administrator's public key (crypto_box sealed box): used only when the administrator sets a new password.
- The administrator's secret key is stored wrapped twice: with the administrator's password and with a **recovery code**. The recovery code is shown once, when the administrator registers (or, after updating from an older version, at the administrator's first login), and is not stored (6 groups of 4 characters from a 32-character alphabet).

### Password reset by the administrator

- The administrator opens the sealed key with their secret key and wraps it with the new password (`reset_general_user_password` in `src/services/user_management.rs`). The budget data is not read; only the key is rewrapped.
- Each reset is recorded in `PASSWORD_RESET_LOG` (append only), and the user is told at their next login.
- There is no screen for the administrator to view other users' data. The administrator can, however, log in as the user with the password they set. This is the trade-off for supporting a general user who forgot their password, and it closes when the user changes their password.
- An administrator who forgot their own password resets it with the recovery code from the login screen (`reset_admin_password_with_recovery_code`). This is recorded too.

### Moving from older versions

- At startup, the users in the old `KakeiBonDB.sqlite3` are copied to the common file (`src/legacy_database.rs`).
- Each user's budget rows move to their new encrypted file at their first login. Sealing their key needs the administrator's public key, so the administrator has to log in first.
- Once everyone has moved, the old file and the unencrypted backups made by the old "recalculate all totals" are deleted.

---

## Field encryption

> Now that whole data files are encrypted, this mechanism is unused and will be removed.

### How it works

Values of chosen columns can be stored encrypted with AES-256-GCM. AES-GCM also detects whether the encrypted value was modified.

- Implementation: `src/crypto.rs` (encrypt / decrypt) and `src/services/encryption.rs` (which columns are encrypted, and preparing the key)
- Stored format: `Base64(nonce 12 bytes || ciphertext || auth tag 16 bytes)`. A new random nonce is made for every encryption.
- A ciphertext is bound to its table, column, user and row (`field_aad`). These are not stored; decryption must supply them again. A ciphertext copied to another row, column or user therefore fails to decrypt instead of being shown as if it belonged there.

### How the key is made

- The key is derived from the user's password with Argon2id (`derive_encryption_key` in `src/security.rs`). 256 bits.
- The salt is 16 random bytes per user (`USERS.ENCRYPTION_SALT`, `ENCRYPTION_SALT_LEN`), made when the user is registered. Rows from older databases get one from the startup migration (`migrate_encryption_salt` in `src/db.rs`).
- A fixed string naming the purpose (`ENCRYPTION_KEY_CONTEXT`) is mixed into the derivation, so the stored password hash cannot be used as the key even though both use the same parameters.
- The key is never stored. It is derived from the password again for every encryption and decryption.

### Registering fields to encrypt

Which columns are encrypted is recorded in the `ENCRYPTED_FIELDS` table (the table itself holds no ciphertext).

| Column | Meaning |
|--------|---------|
| `FIELD_ID` | Number |
| `TABLE_NAME` / `COLUMN_NAME` | The table and column to encrypt |
| `DESCRIPTION` | Description |
| `IS_ACTIVE` | 1 when active |
| `ENTRY_DT` | When it was registered |

Only an administrator can register a field (command `register_encrypted_field`). Every registered field is re-encrypted on each password change, so only columns that meet all of these are accepted:

- A TEXT column of a per-user table (one with a `USER_ID` column) other than `USERS`
- An ordinary (rowid) table
- No values in it yet (nothing encrypts values written before registration)
- Table and column names of letters, digits and `_` only (the names are written into the SQL directly)

### Current state

- **No** column is registered for encryption by default.
- Values entered on screen (memos included) are currently stored as plain text. The encryption mechanism exists, but the screens' save paths do not use it yet.
- Encrypting memos would need, besides registering the column, calls to `encrypt_field` / `decrypt_field` in the save and display paths, and a decision on how those paths receive the password.

---

## Login and permissions

### Login and session

- Login is the `login_user` command. It looks the user up by name and checks the password against the hash.
- Every login starts by clearing the previous session.
- The session lives only in memory (`SessionState` in `src/services/session.rs`) and holds only the user ID, name and role. It holds no password or key, is never written to disk, and disappears when the app closes.
- Logging out (`clear_session`) also clears it.
- The first administrator can be registered (`register_admin`) only while there are no users.

### Roles and permissions

| Role | Value | Constant |
|------|-------|----------|
| Administrator | 0 | `ROLE_ADMIN` |
| General user | 1 | `ROLE_USER` |

| Operation | Administrator | General user |
|-----------|---------------|--------------|
| Add users; rename or reset the password of other users | ✅ | ❌ |
| User list | Everyone | Self only |
| List and register encrypted fields | ✅ | ❌ |
| Change one's own name and password | ✅ | ✅ |
| Dashboard, transaction and transaction detail screens | ❌ (cannot open) | ✅ |

- User management and encryption permissions are checked by the backend commands (`require_admin_session` and `get_session_user` in `src/commands/mod.rs`), not only by what the screen shows.
- Keeping the administrator out of the household screens is done on the screen side (`res/js/dashboard.js` and others), because household records are kept with general user accounts. The backend returns only the administrator's own data anyway, so removing that restriction would not expose other users' data.

### Separating each user's data

- Commands that handle household data take the user ID from the session (`get_session_user_id`), never from the screen.
- SQL for household data filters by `USER_ID`. Even an administrator never receives another user's data.
- The logged-in user's file holds only their own rows in the first place. Another user's file cannot be opened without that user's key.

---

## Input and screen protection

### SQL

- All SQL is in `src/sql_queries.rs`, and values are always passed as parameters (against SQL injection).
- LIKE searches escape `%` and `_` (`src/services/like_escape.rs`).
- The exception: table and column names cannot be parameters, so the encryption code restricts them to letters, digits and `_` before writing them into the SQL.

### Input checks

- Input is checked both on screen and in the backend. The screen check is for convenience; the backend check is the actual protection.
- Limits live in `src/consts.rs` and `res/js/consts.js` under the same name.
- Out-of-range values such as years and months are returned as errors so processing never crashes.

### WebView restrictions

- The Content Security Policy (`tauri.conf.json`) only allows scripts from the app's own files. Inline scripts, outside connections and frames are not allowed.
- The Tauri capabilities (`capabilities/default.json`) are empty. The screens can only call the app's own commands and cannot reach Tauri features such as windows or files.

---

## Threats and countermeasures

### Countered

| Threat | Countermeasure |
|--------|----------------|
| Passwords learned from the database file | Only Argon2id hashes are stored |
| Household data read from a stolen file | Each user's file is encrypted with SQLCipher; the key is stored only wrapped with the password |
| Opening another user's file | A separate key per user; wrapped keys are bound to the user ID |
| Encrypted values read | AES-256-GCM; the key is derived from the password each time and never stored |
| Encrypted values modified or copied elsewhere | The auth tag and the binding to row, column and user make decryption fail |
| A failed password change leaving encrypted values unreadable | Re-encryption and the hash update are one transaction |
| SQL injection | Values as parameters; names restricted to safe characters |
| A general user performing administrator operations | The backend checks the role |
| Seeing another user's data | User ID from the session; SQL filters by it |
| Script injected into a screen | CSP and empty Tauri capabilities |

### Remaining risks

| Risk | Details |
|------|---------|
| The administrator's master key | The administrator can reset a password and log in as that user. The reset log and the notice to the user make it visible |
| The common file | Not encrypted, so user names and the reset log can be read |
| Keeping the recovery code | Anyone with the recovery code can reset the administrator's password. It is assumed to be kept safe, for example on paper |
| Weak passwords | 16 characters are required, but an easily guessed password is still open to dictionary attacks |
| Login attempts | Failed attempts are not limited. The slowness of Argon2id slows brute force |
| Whether a username exists | An unknown username returns at once without checking a hash, so the response time reveals whether a name exists. Impact is small for a local app |
| Session timeout | The user stays logged in while the app is open. Log out or close the app when leaving the computer |
| Reading memory | An OS administrator or malicious software can read the app's memory. A desktop app cannot prevent this |
| Audit log | Logins and user management operations are not recorded |

---

## Tests and reviews

- Backend tests cover password hashing, key derivation, encryption and decryption, re-encryption and permission checks. See [BACKEND_TEST_INDEX](../testing/en/BACKEND_TEST_INDEX.md).
- `src/**/latent_audit/` holds tests that keep problems found in past reviews from coming back.
- GitHub CodeQL (`.github/workflows/codeql.yml`) and Dependabot watch the code and its dependencies. Responses are recorded in `docs/security/alerts/`.
- Run: `cargo test`

---

## Related documents

- [API specification (common)](../developer/en/api/API_COMMON.md)
- [API specification (authentication)](../developer/en/api/API_AUTH.md)
- [API specification (user management)](../developer/en/api/API_USER.md)
- [Encrypted field management](../developer/en/guides/ENCRYPTION_MANAGEMENT.md) (historical record: the design notes from when it was built)
- [Architecture](../developer/en/design/ARCHITECTURE_en.md)
- [Database design](../developer/en/design/DATABASE_DESIGN_en.md)
- [Coding standards](../developer/en/guides/CODING_STANDARDS_en.md)
