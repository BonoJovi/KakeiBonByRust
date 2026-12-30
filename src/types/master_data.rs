//! Enums and data structs of `services/master_data.rs`.

/// Static description of one master service's SQL surface + user-facing
/// labels. Kept as `&'static str` fields so it can live in a `const` at
/// each service module and be passed by reference into the helpers below —
/// no allocation, no lifetime plumbing.
///
/// Fields:
/// - `entity_label`      — capitalised English name for `ApiError` (`"Shop"`,
///   `"Manufacturer"`, ...). Serialised via `ApiError::not_found` /
///   `duplicate_name` and lowercased by those constructors before hitting
///   the wire as the classifier `entity` slug.
/// - `name_label`        — English label passed to `validation::validate_
///   master_name` (e.g. `"Shop name"`). Ends up in the validation error
///   text the frontend uses as the field-length message.
/// - `check_duplicate_for_add_sql` — `SELECT COUNT(*)` bound with
///   `(user_id, name)`.
/// - `check_duplicate_for_update_sql` — `SELECT COUNT(*)` bound with
///   `(user_id, name, exclude_id)`.
/// - `delete_sql` — bound with `(user_id, id)`. Must affect at most one
///   row. Shops, manufacturers and products delete physically, since a
///   delete is only allowed once nothing references the row; hiding a row
///   that is still in use is what `IS_DISABLED` is for (latent-audit M7).
pub struct MasterCrudSpec {
    pub entity_label: &'static str,
    pub name_label: &'static str,
    pub check_duplicate_for_add_sql: &'static str,
    pub check_duplicate_for_update_sql: &'static str,
    pub delete_sql: &'static str,
}
