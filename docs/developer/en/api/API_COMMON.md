# Common API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by several screens, and the rules shared by every API.

---

## Calling conventions

### Argument names

This reference uses the Rust names of the arguments (snake_case). Pass them in camelCase from JavaScript. The fields of a result stay in snake_case.

```javascript
const shops = await invoke('get_shops', { includeDisabled: false });
console.log(shops[0].shop_name);
```

An argument of type `Option<...>` can be left out or set to `null`.

### Error format

Most commands fail with an `ApiError`. The screen uses its `code` to choose a message in the display language.

```javascript
{ code: "duplicate_name", message: "Shop name already exists", entity: "shop" }
```

Some commands, such as the session, I18n, settings and aggregation ones, fail with a string instead.

| `code` | Meaning |
|--------|---------|
| `duplicate_name` | The name is taken |
| `duplicate_code` | The code is taken |
| `not_found` | The target does not exist or is not yours |
| `manufacturer_not_found` | The manufacturer of a product does not exist |
| `admin_protected` | The operation is not allowed on the administrator |
| `in_use` | Other data uses it, so it cannot be deleted |
| `validation` | Invalid input, not logged in, or no permission |
| `database` | Database error |
| `auth_invalid_credentials` | Wrong username or password |
| `auth_setup_completed` | The first-run setup is already done |
| `old_password_incorrect` | The current password is wrong |
| `transfer_same_account` | A transfer has the same source and destination |
| `account_required` | The account the category needs is missing |
| `recurring_period_out_of_range` | The period of a recurring rule is out of range |
| `recurring_holiday_shift_too_long` | A holiday shift exceeds 14 days |
| `category1_has_details` | The category 1 cannot change while details exist |
| `last_general_user` | The last general user cannot be deleted |
| `password_reset_encrypted_data` | The password cannot be reset because encrypted data exists |
| `cancellation_not_allowed` | The transaction cannot be cancelled |
| `cancellation_date_before_expense` | The refund date is before the expense date |
| `cancellation_locked` | The transaction is in a cancelled pair and cannot be changed |

---

## Session API

### get_current_session_user

Returns the logged-in user.

**Parameters:** None

**Returns:** `Option<User>`: `null` when nobody is logged in

### is_session_authenticated

Returns whether a user is logged in.

**Parameters:** None

**Returns:** `bool`

### clear_session

Clears the user and all screen state (logout).

**Parameters:** None

**Returns:** None

### set_session_source_screen

Records the screen to return to when the user makes a side trip to a master screen.

**Parameters:**
- `source_screen` (String): Screen name. Only `transaction_mgmt` is accepted (`consts::VALID_SOURCE_SCREENS`)

**Returns:** None

### get_session_source_screen

Returns the recorded screen.

**Parameters:** None

**Returns:** `Option<String>`: `null` when not set

### clear_session_source_screen

Clears the recorded screen.

**Parameters:** None

**Returns:** None

### set_session_category1_code

Records the selected category 1.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)

**Returns:** None

### get_session_category1_code

Returns the recorded category 1.

**Parameters:** None

**Returns:** `Option<String>`: `null` when not set

### clear_session_category1_code

Clears the recorded category 1.

**Parameters:** None

**Returns:** None

### set_session_modal_state

Records the contents of a half-filled modal before a side trip.

**Parameters:**
- `modal_state` (String): String (JSON) built by the screen. The backend does not read it

**Returns:** None

### get_session_modal_state

Returns the recorded modal contents.

**Parameters:** None

**Returns:** `Option<String>`: `null` when not set

### clear_session_modal_state

Clears the recorded modal contents.

**Parameters:** None

**Returns:** None

---

## Internationalization (I18n) API

### get_translations

Returns every translation of a language. Used by `i18n.js`.

**Parameters:**
- `language` (String): Language code (`ja` / `en`)

**Returns:** `HashMap<String, String>`: Map of key to text

### get_i18n_resource

Returns the text of one key in the current language.

**Parameters:**
- `key` (String): Resource key (e.g. `common.save`)

**Returns:** `String`

**Behavior:**
- Falls back to Japanese when the current language has no text, and fails when Japanese has none either.

### get_i18n_resources_by_category

Returns the texts of one resource category in the current language.

**Parameters:**
- `category` (String): Resource category name

**Returns:** `HashMap<String, String>`: Map of key to text

### get_available_languages

Lists the language codes that have translations.

**Parameters:** None

**Returns:** `Vec<String>`: e.g. `["en", "ja"]`

### get_language_names

Returns pairs of language code and display name, ordered by code.

**Parameters:** None

**Returns:** `Vec<(String, String)>`: e.g. `[["en", "English"], ["ja", "日本語"]]`

**Behavior:**
- Each name is written in its own language and does not depend on the current language.

---

## Encryption API

### list_encrypted_fields

Lists the fields registered for encryption. Administrators only.

**Parameters:** None

**Returns:** `Vec<Value>`: Array of objects with `field_id`, `table_name`, `column_name`, `description` and `is_active`

**Behavior:**
- No screen uses it today, and no field is registered by default.

### register_encrypted_field

Registers a field for encryption. Administrators only.

**Parameters:**
- `table_name` (String): Table name
- `column_name` (String): Column name
- `description` (`Option<String>`): Description

**Returns:** `i64`: Id of the registered field

**Behavior:**
- Only a TEXT column of a table with `USER_ID` (other than `USERS`) that holds no value yet can be registered.
- No screen uses it today.

---

## System API

### test_db_connection

Checks the database connection.

**Parameters:** None

**Returns:** `String`: `"Database connection successful!"`

### center_window

Moves the window to the center of the screen.

**Parameters:** None

**Returns:** None

### fit_window_to_monitor

For Linux. Resizes the window and centers it on its current monitor. Does nothing on other systems.

**Parameters:**
- `width` (f64): Requested width (logical pixels)
- `height` (f64): Requested height (logical pixels)

**Returns:** None

**Behavior:**
- Does nothing while the window is maximized or fullscreen.
- The size is limited to the monitor (at least 800x600).

### fit_window_to_monitor_windows

The Windows version of `fit_window_to_monitor`. Does nothing on other systems.

**Parameters:**
- `width` (f64): Requested width (logical pixels)
- `height` (f64): Requested height (logical pixels)

**Returns:** None

### deactivate_fcitx_ime

Switches fcitx5 on Linux to direct input. Used by the username field of the login screen.

**Parameters:** None

**Returns:** None

**Behavior:**
- Succeeds without doing anything where fcitx5 is missing and on other systems.

### handle_quit

Quits the application.

**Parameters:** None

**Returns:** None

---

## Validation API

### validate_password_frontend

Checks a password against the password rules.

**Parameters:**
- `password` (String): Password to check

**Returns:** None

**Behavior:**
- It must not be blank and must have at least 16 characters (`MIN_PASSWORD_LENGTH`).

### validate_passwords_frontend

Checks the password rules and that the confirmation matches.

**Parameters:**
- `password` (String): Password
- `password_confirm` (String): Confirmation

**Returns:** None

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

### SessionInfo

```rust
pub struct SessionInfo {
    pub source_screen: Option<String>,
    pub category1_code: Option<String>,
    pub modal_state: Option<String>,
}
```

---

## Implementation files

- `src/commands/auth.rs`
- `src/commands/encryption.rs`
- `src/commands/i18n.rs`
- `src/commands/session.rs`
- `src/commands/window.rs`
- `src/api_error.rs`
- `src/validation.rs`
- `src/services/session.rs`
- `src/services/i18n.rs`
- `src/services/encryption.rs`
- `src/types/auth.rs`
- `src/types/session.rs`
