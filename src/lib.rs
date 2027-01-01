mod db;
mod validation;
mod consts;
mod security;
mod crypto;
// Used by the common database and the per-user databases that follow.
#[allow(dead_code)]
mod database_key;
mod settings;
mod sql_queries;
mod api_error;
mod types;
mod commands;
mod services {
    pub mod auth;
    pub mod user_management;
    pub mod encryption;
    pub mod category;
    pub mod i18n;
    pub mod transaction;
    pub mod account;
    pub mod shop;
    pub mod manufacturer;
    pub mod product;
    pub mod session;
    pub mod aggregation;
    pub mod recurring;
    pub mod period;
    pub mod holiday;
    pub mod master_data;
    pub mod like_escape;
    // Read and written by the per-user databases that follow.
    #[allow(dead_code)]
    pub mod key_store;
}

#[cfg(test)]
#[path = "unit_tests/test_helpers.rs"]
mod test_helpers;

#[cfg(test)]
#[path = "unit_tests/validation_tests.rs"]
mod validation_tests;

#[cfg(test)]
#[path = "unit_tests/font_size_tests.rs"]
mod font_size_tests;

use std::sync::Arc;
use tokio::sync::Mutex;
use tauri::Manager;
use db::Database;
use services::auth::AuthService;
use services::user_management::UserManagementService;
use services::encryption::EncryptionService;
use services::i18n::I18nService;
use services::category::CategoryService;
use services::transaction::TransactionService;
use services::recurring::RecurringService;
use services::session::SessionState;
use settings::SettingsManager;

pub struct AppState {
    pub db: Arc<Database>,
    pub auth: Arc<Mutex<AuthService>>,
    pub user_management: Arc<Mutex<UserManagementService>>,
    pub encryption: Arc<Mutex<EncryptionService>>,
    pub settings: Arc<Mutex<SettingsManager>>,
    pub i18n: Arc<Mutex<I18nService>>,
    pub category: Arc<Mutex<CategoryService>>,
    pub transaction: Arc<Mutex<TransactionService>>,
    pub recurring: Arc<Mutex<RecurringService>>,
    pub session: Arc<SessionState>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::auth::login_user,
            commands::auth::register_admin,
            commands::auth::register_user,
            commands::auth::check_needs_setup,
            commands::auth::check_needs_user_setup,
            commands::window::handle_quit,
            commands::session::get_current_session_user,
            commands::session::is_session_authenticated,
            commands::session::set_session_source_screen,
            commands::session::get_session_source_screen,
            commands::session::clear_session_source_screen,
            commands::session::set_session_category1_code,
            commands::session::get_session_category1_code,
            commands::session::clear_session_category1_code,
            commands::session::set_session_modal_state,
            commands::session::get_session_modal_state,
            commands::session::clear_session_modal_state,
            commands::session::clear_session,
            commands::auth::test_db_connection,
            commands::auth::validate_password_frontend,
            commands::auth::validate_passwords_frontend,
            commands::user::list_users,
            commands::user::get_user,
            commands::user::create_general_user,
            commands::user::update_general_user_info,
            commands::user::update_general_user_with_reencryption,
            commands::user::reset_general_user_password,
            commands::user::update_admin_user_info,
            commands::user::update_admin_user_with_reencryption,
            commands::user::delete_general_user_info,
            commands::encryption::list_encrypted_fields,
            commands::encryption::register_encrypted_field,
            commands::settings::set_language,
            commands::settings::get_language,
            commands::i18n::get_i18n_resource,
            commands::i18n::get_i18n_resources_by_category,
            commands::i18n::get_translations,
            commands::settings::get_user_settings,
            commands::settings::update_user_settings,
            commands::period::get_user_period_settings,
            commands::period::update_user_period_settings,
            commands::period::get_monthly_period_bounds,
            commands::i18n::get_available_languages,
            commands::i18n::get_language_names,
            commands::settings::set_font_size,
            commands::settings::get_font_size,
            commands::window::center_window,
            commands::window::fit_window_to_monitor,
            commands::window::fit_window_to_monitor_windows,
            commands::window::deactivate_fcitx_ime,
            commands::category::get_category_tree_with_lang,
            commands::category::get_category_tree_all_with_lang,
            commands::category::enable_category2,
            commands::category::enable_category3,
            commands::category::add_category2,
            commands::category::add_category3,
            commands::category::get_category2_for_edit,
            commands::category::get_category3_for_edit,
            commands::category::update_category2,
            commands::category::update_category3,
            commands::category::move_category2_up,
            commands::category::move_category2_down,
            commands::category::move_category3_up,
            commands::category::move_category3_down,
            commands::category::disable_category2,
            commands::category::disable_category3,
            commands::transaction::get_transactions,
            commands::transaction::delete_transaction,
            commands::transaction::cancel_transaction,
            commands::account::get_account_templates,
            commands::account::get_accounts,
            commands::account::get_account_balances_as_of,
            commands::account::add_account,
            commands::account::update_account,
            commands::account::delete_account,
            commands::shop::get_shops,
            commands::shop::add_shop,
            commands::shop::update_shop,
            commands::shop::delete_shop,
            commands::manufacturer::get_manufacturers,
            commands::manufacturer::add_manufacturer,
            commands::manufacturer::update_manufacturer,
            commands::manufacturer::delete_manufacturer,
            commands::product::get_products,
            commands::product::add_product,
            commands::product::update_product,
            commands::product::delete_product,
            commands::product::search_products_by_name,
            commands::transaction::save_transaction_header,
            commands::transaction::get_transaction_header,
            commands::transaction::select_transaction_headers,
            commands::transaction::update_transaction_header,
            commands::transaction::confirm_scheduled_transaction,
            commands::transaction_detail::get_transaction_header_with_info,
            commands::transaction_detail::get_transaction_details,
            commands::transaction_detail::add_transaction_detail,
            commands::transaction_detail::update_transaction_detail,
            commands::transaction_detail::delete_transaction_detail,
            commands::transaction_detail::compute_recommended_transaction_total,
            commands::transaction_detail::update_transaction_header_total,
            commands::transaction_detail::recalculate_all_transaction_totals,
            commands::transaction_detail::restore_totals_from_backup,
            commands::aggregation::get_monthly_aggregation,
            commands::aggregation::get_daily_aggregation,
            commands::aggregation::get_period_aggregation,
            commands::aggregation::get_weekly_aggregation,
            commands::aggregation::get_weekly_aggregation_by_date,
            commands::aggregation::get_yearly_aggregation,
            commands::aggregation::get_monthly_aggregation_by_category,
            commands::recurring::create_recurring_rule,
            commands::recurring::get_recurring_period_limits,
            commands::recurring::delete_recurring_rule,
            commands::recurring::list_recurring_rules
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Initialize database
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| format!("Failed to create Tokio runtime: {}", e))?;
            let (db, auth, user_management, encryption, settings, i18n, category, transaction, recurring) = rt.block_on(async {
                let database = Database::new().await
                    .map_err(|e| format!("Failed to connect to database: {}", e))?;
                database.initialize().await
                    .map_err(|e| format!("Failed to initialize database: {}", e))?;

                // Run transaction-related table migrations
                database.migrate_transactions().await
                    .map_err(|e| format!("Failed to migrate transaction tables: {}", e))?;

                // Run v2.1.0 recurring scheduled transactions migrations
                database.migrate_recurring().await
                    .map_err(|e| format!("Failed to migrate recurring tables: {}", e))?;

                // Run v2.3.0 aggregation period customization migrations
                database.migrate_period_customization().await
                    .map_err(|e| format!("Failed to migrate period customization columns: {}", e))?;

                // Run v2.4.0 monthly period start day holiday shift migrations
                database.migrate_period_holiday_shift().await
                    .map_err(|e| format!("Failed to migrate period holiday shift column: {}", e))?;

                // Fable-5 review #15 — add ENCRYPTION_SALT to USERS and
                // backfill legacy rows with per-user random salts.
                database.migrate_encryption_salt().await
                    .map_err(|e| format!("Failed to migrate encryption salt column: {}", e))?;

                // PR15 (Fable-5 #20) — dedupe SHOPS and add UNIQUE(USER_ID,
                // SHOP_NAME). No-op after the first successful run and on
                // fresh installs (they get the inline UNIQUE via dbaccess.sql).
                database.migrate_shops_unique().await
                    .map_err(|e| format!("Failed to migrate SHOPS unique constraint: {}", e))?;

                // Fable-5 review #11 — SHOPS FK to USERS was missing
                // ON DELETE CASCADE, so deleting a user with SHOPS rows
                // failed and rolled back. Recreate the table with the
                // sibling-matching cascade. No-op after the first run.
                database.migrate_shops_user_id_cascade().await
                    .map_err(|e| format!("Failed to migrate SHOPS FK cascade: {}", e))?;

                // Latent-audit M3 — sweep category rows left behind by
                // user deletes before the fix. No-op once none remain.
                database.cleanup_orphan_user_categories().await
                    .map_err(|e| format!("Failed to clean up orphan user categories: {}", e))?;

                // Key tables of the per-user encrypted databases. They
                // belong to the common database only.
                services::key_store::create_key_tables(database.pool()).await
                    .map_err(|e| format!("Failed to create key tables: {}", e))?;

                let auth_service = AuthService::new(database.pool().clone());
                let user_management_service = UserManagementService::new(database.pool().clone());
                let encryption_service = EncryptionService::new(database.pool().clone());
                let settings_manager = SettingsManager::new()
                    .map_err(|e| format!("Failed to initialize settings: {}", e))?;
                let i18n_service = I18nService::new(database.pool().clone());
                let category_service = CategoryService::new(database.pool().clone());
                let transaction_service = TransactionService::new(database.pool().clone());
                let recurring_service = RecurringService::new(database.pool().clone());

                Ok::<_, String>((database, auth_service, user_management_service, encryption_service, settings_manager, i18n_service, category_service, transaction_service, recurring_service))
            })?;

            app.manage(AppState {
                db: Arc::new(db),
                auth: Arc::new(Mutex::new(auth)),
                user_management: Arc::new(Mutex::new(user_management)),
                encryption: Arc::new(Mutex::new(encryption)),
                settings: Arc::new(Mutex::new(settings)),
                i18n: Arc::new(Mutex::new(i18n)),
                category: Arc::new(Mutex::new(category)),
                transaction: Arc::new(Mutex::new(transaction)),
                recurring: Arc::new(Mutex::new(recurring)),
                session: Arc::new(SessionState::new()),
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
#[path = "unit_tests/lib.rs"]
mod tests;
