# User Management API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the user management screen (user-management.html). All of them need a login.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## User list API

### list_users

Lists the users.

**Parameters:** None

**Returns:** `Vec<Value>`: Array of objects with `user_id`, `name`, `role`, `entry_dt` and `update_dt`

**Behavior:**
- A general user gets only their own entry.

### get_user

Returns one user.

**Parameters:**
- `user_id` (i64): User id

**Returns:** `Value`: Object of the same shape as in `list_users`

**Behavior:**
- A general user can only read their own entry.

**Errors:**
- `not_found`: No such user

---

## User creation API

### create_general_user

Creates a general user. Administrators only.

**Parameters:**
- `username` (String): Username (128 characters or less, no leading or trailing space)
- `password` (String): Password (at least 16 characters)

**Returns:** `i64`: Id of the new user

**Behavior:**
- The default categories (20 category 2 and 126 category 3 entries) and the unspecified master data are created in the same transaction.

**Errors:**
- `duplicate_name`: The username is taken
- `validation`: No permission, or the input breaks a rule

---

## User update API

### update_general_user_info

An administrator renames a general user. It cannot change a password.

**Parameters:**
- `user_id` (i64): User to rename
- `username` (`Option<String>`): New name. `null` keeps the current one

**Returns:** None

**Behavior:**
- It refuses the session user. Use `update_general_user_with_reencryption` to rename yourself.

**Errors:**
- `duplicate_name`: The username is taken
- `validation`: The target is yourself, or you are not an administrator

### reset_general_user_password

An administrator sets a new password for a general user who forgot theirs.

**Parameters:**
- `user_id` (i64): Target user
- `username` (`Option<String>`): New name. `null` keeps the current one
- `new_password` (String): New password (at least 16 characters)

**Returns:** None

**Behavior:**
- The target's current password is not needed. It refuses the session user.
- The administrator's secret key, opened at their login, opens the target's key from the copy sealed for the administrator, which is then wrapped with the new password. The household data itself is never opened.
- Who reset whose password and when is recorded, and the target is told at each login until they set a password of their own.
- A user who has not logged in since the upgrade from the single-database version has their rows moved to their own database now, with the new password. This is how the administrator moves a user who does not log in, so the old file can be deleted.

### reset_admin_password_with_recovery_code

The administrator forgot their password: set a new one with the recovery code shown at first-run setup. Used from the login screen, so no session is needed.

**Parameters:**
- `username` (String): The administrator's name
- `recovery_code` (String): The recovery code (case, spaces and separators do not matter)
- `new_password` (String): New password (at least 16 characters)

**Returns:** None

**Behavior:**
- The administrator's secret key and their own database key are wrapped with the new password. The use is recorded with the password resets.

**Errors:**
- `auth_invalid_credentials`: The name is not the administrator's, or the code is wrong (it does not say which)

### list_password_reset_log

The record of password resets, newest first (administrator only). It cannot be changed or deleted.

**Returns:** Array of `log_id`, `admin_user_id`, `admin_name`, `target_user_id`, `target_name`, `reset_dt` (UTC)

### update_general_user_with_reencryption

A general user changes their own name, password, or both.

**Parameters:**
- `old_password` (String): Current password (required)
- `username` (`Option<String>`): New name. `null` keeps the current one
- `new_password` (`Option<String>`): New password. `null` keeps the current one

**Returns:** None

**Behavior:**
- The target is always the session user.
- The name, the password and the data file key rewrapped with the new password are saved in one transaction (the "reencryption" in the command name is left from the old mechanism).

**Errors:**
- `old_password_incorrect`: The current password is wrong
- `validation`: The new password is too short

### update_admin_user_info

The administrator-account version of `update_general_user_info`.

**Parameters:**
- `user_id` (i64): User to rename
- `username` (`Option<String>`): New name. `null` keeps the current one

**Returns:** None

**Behavior:**
- It refuses the session user and there is only one administrator, so normal use never reaches it.

### update_admin_user_with_reencryption

The administrator changes their own name, password, or both. It works like `update_general_user_with_reencryption`.

**Parameters:**
- `old_password` (String): Current password (required)
- `username` (`Option<String>`): New name. `null` keeps the current one
- `new_password` (`Option<String>`): New password. `null` keeps the current one

**Returns:** None

**Errors:**
- `old_password_incorrect`: The current password is wrong

---

## User deletion API

### delete_general_user_info

Deletes a general user and all of their data. Administrators only.

**Parameters:**
- `user_id` (i64): User to delete

**Returns:** None

**Behavior:**
- The rows are really removed, including transactions, accounts, masters and categories. It cannot be undone.

**Errors:**
- `admin_protected`: The target is the administrator
- `last_general_user`: The target is the only general user left
- `not_found`: No such user

---

## Implementation files

- `src/commands/user.rs`
- `src/services/user_management.rs`
