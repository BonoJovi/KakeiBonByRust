# Authentication & Setup API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the login screen (index.html): first-run setup and login.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## Setup check API

### check_needs_setup

Returns whether there is no user at all.

**Parameters:** None

**Returns:** `bool`: `true` when an administrator must be registered

### check_common_database_missing

Returns whether the common database is missing: no user is registered, but users' data files (`users/<USER_ID>.sqlite3`) exist.

**Parameters:** None

**Returns:** `bool`: `true` when the login page should explain how to restore the backup instead of showing setup

### check_needs_user_setup

Returns whether there is no general user.

**Parameters:** None

**Returns:** `bool`: `true` when a general user must be registered

---

## Registration API

### register_admin

Registers the administrator as the first user.

**Parameters:**
- `username` (String): Username (128 characters or less, no leading or trailing space)
- `password` (String): Password (at least 16 characters)

**Returns:** `AdminRegistration`: the administrator's recovery code, shown once

**Behavior:**
- Creates the administrator's key pair (the secret key wrapped by the password and by the recovery code) and the administrator's encrypted database.
- The default categories and the unspecified account are created in the same transaction.

**Errors:**
- `auth_setup_completed`: A user already exists
- `common_database_missing`: No user exists, but users' data files do (the common database was lost)
- `validation`: The username or password breaks a rule

### register_user

Registers the first general user, right after the administrator logs in.

**Parameters:**
- `username` (String): Username (128 characters or less, no leading or trailing space)
- `password` (String): Password (at least 16 characters)

**Returns:** `String`: `"User registered successfully"`

**Behavior:**
- A login is required.
- Later users are created with `create_general_user`.

**Errors:**
- `auth_setup_completed`: A general user already exists
- `validation`: Not logged in, or the input breaks a rule

---

## Login API

### login_user

Checks the username and password and starts a session.

**Parameters:**
- `username` (String): Username
- `password` (String): Password

**Returns:** `LoginResponse`: The logged-in user

**Behavior:**
- Every call clears the previous session first, so a failed login leaves nobody logged in.
- The password unwraps the key of the user's own encrypted database (`~/.kakeibon/users/<USER_ID>.sqlite3`), which stays open until logout.
- After upgrading from the single-database version, the user's rows move from `KakeiBonDB.sqlite3` to their own database at this first login. The administrator's first login also creates their keys and returns the recovery code. The old file is deleted once every user has moved.
- Log out with `clear_session` ([Common API](./API_COMMON.md)).

**Errors:**
- `auth_invalid_credentials`: Wrong username or password
- `admin_login_required`: After the upgrade, a general user logged in before the administrator

---

## Data structures

### User

```rust
pub struct User {
    pub user_id: i64,
    pub name: String,
    pub role: i64,
}
```

### LoginResponse

The `User` fields, plus:

```rust
pub struct LoginResponse {
    #[serde(flatten)]
    pub user: User,
    /// When the administrator set this password, until the user sets their own
    pub password_reset_dt: Option<String>,
    /// Only at the administrator's first login after the upgrade
    pub recovery_code: Option<String>,
}
```

### AdminRegistration

```rust
pub struct AdminRegistration {
    pub recovery_code: String,
}
```

---

## Implementation files

- `src/commands/auth.rs`
- `src/services/auth.rs`
- `src/services/session.rs`
- `src/security.rs`
- `src/types/auth.rs`
- `src/types/session.rs`
