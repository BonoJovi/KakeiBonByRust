// User role constants
export const ROLE_ADMIN = 0;
export const ROLE_USER = 1;
export const ROLE_VISIT = 999;

// Language constants
export const LANG_ENGLISH = 'en';
export const LANG_JAPANESE = 'ja';
export const LANG_DEFAULT = LANG_JAPANESE;

// Font size constants
export const FONT_SIZE_SMALL = 'small';
export const FONT_SIZE_MEDIUM = 'medium';
export const FONT_SIZE_LARGE = 'large';
export const FONT_SIZE_CUSTOM = 'custom';
export const FONT_SIZE_DEFAULT = FONT_SIZE_MEDIUM;

// Font size i18n keys
export const I18N_FONT_SIZE_SMALL = 'font_size.small';
export const I18N_FONT_SIZE_MEDIUM = 'font_size.medium';
export const I18N_FONT_SIZE_LARGE = 'font_size.large';
export const I18N_FONT_SIZE_CUSTOM = 'font_size.custom';

// Font size menu configuration
export const FONT_SIZE_OPTIONS = [
    { code: FONT_SIZE_SMALL, key: I18N_FONT_SIZE_SMALL },
    { code: FONT_SIZE_MEDIUM, key: I18N_FONT_SIZE_MEDIUM },
    { code: FONT_SIZE_LARGE, key: I18N_FONT_SIZE_LARGE },
    { code: FONT_SIZE_CUSTOM, key: I18N_FONT_SIZE_CUSTOM, action: 'modal' }
];

// Session source_screen values for the side-trip pattern
// (must match src/consts.rs VALID_SOURCE_SCREENS)
export const SOURCE_SCREEN_TRANSACTION_MGMT = 'transaction_mgmt';

// Tax rounding mode constants (must match src/consts.rs)
export const TAX_ROUND_DOWN = 0;
export const TAX_ROUND_HALF_UP = 1;
export const TAX_ROUND_UP = 2;

// Tax inclusion type constants (must match src/consts.rs)
export const TAX_INCLUDED = 0;  // 内税 - tax is included in prices
export const TAX_EXCLUDED = 1;  // 外税 - tax is calculated separately

// Bounded-field length limits in characters (must match src/consts.rs).
// Used by HTML maxlength + JS submit-time validation.
export const MAX_NAME_LEN = 128;        // shop/manufacturer/product/account/category/user names
export const MAX_ACCOUNT_CODE_LEN = 50; // account code (checked on add; the code cannot be changed afterwards)
export const MAX_I18N_NAME_LEN = 256;   // category i18n names
export const MAX_ITEM_NAME_LEN = 200;   // transaction detail item_name, recurring rule detail item_name
export const MAX_RULE_NAME_LEN = 200;   // recurring rule name
export const MAX_MEMO_LEN = 1000;       // memo fields (transactions, recurring rules, shops, etc.)

// Minimum password length in characters (code points), as
// src/consts.rs MIN_PASSWORD_LENGTH; count with [...password].length.
export const MIN_PASSWORD_LENGTH = 16;

// Years the aggregation screens accept (inclusive). Mirrors MIN_YEAR /
// MAX_YEAR in src/consts.rs.
export const MIN_YEAR = 1900;
export const MAX_YEAR = 2100;

// Years of holidays seeded at startup, relative to the current year; a
// recurring rule may only span them (latent-audit M15 / M18). Mirrors
// consts::HOLIDAY_SEED_YEARS_BACK / _AHEAD in src/consts.rs.
export const HOLIDAY_SEED_YEARS_BACK = 5;
export const HOLIDAY_SEED_YEARS_AHEAD = 10;

// API error codes (must match the CODE_* constants in src/api_error.rs)
/**
 * ApiError codes returned by the Rust master-CRUD services. Kept in
 * lock-step with `src/api_error.rs` (`CODE_*` constants) — if you
 * rename one on either side, rename it here too.
 */
export const API_ERROR_CODES = Object.freeze({
    DUPLICATE_NAME: 'duplicate_name',
    DUPLICATE_CODE: 'duplicate_code',
    NOT_FOUND: 'not_found',
    MANUFACTURER_NOT_FOUND: 'manufacturer_not_found',
    ADMIN_PROTECTED: 'admin_protected',
    IN_USE: 'in_use',
    VALIDATION: 'validation',
    DATABASE: 'database',
    // Fable-5 #1/#5 — password change rejected because the
    // caller-supplied current password did not verify.
    OLD_PASSWORD_INCORRECT: 'old_password_incorrect',
    // Fable-5 #20 — TRANSFER save/update rejected because FROM and
    // TO are the same account.
    TRANSFER_SAME_ACCOUNT: 'transfer_same_account',
    // A transaction or recurring rule left the account its category needs
    // as the NONE account.
    ACCOUNT_REQUIRED: 'account_required',
    // Latent-audit M15 / M18 — recurring rule period outside the years
    // with seeded holiday data.
    RECURRING_PERIOD_OUT_OF_RANGE: 'recurring_period_out_of_range',
    // A recurring rule's holiday shift would move an occurrence more than
    // 14 days (CodeRabbit on #171).
    RECURRING_HOLIDAY_SHIFT_TOO_LONG: 'recurring_holiday_shift_too_long',
    // Latent-audit M2 — header update rejected because it changes the
    // category1 of a transaction that has details.
    CATEGORY1_HAS_DETAILS: 'category1_has_details',
    // scan2-C5 — user delete rejected because it is the only general user.
    LAST_GENERAL_USER: 'last_general_user',
    // Latent-audit L23 — the administrator's password reset was refused
    // because the user has encrypted data.
    PASSWORD_RESET_ENCRYPTED_DATA: 'password_reset_encrypted_data',
    // Transaction cancellation (a whole expense + its refund): the
    // transaction cannot be cancelled, the refund date is before the
    // expense, or an edit would change a cancelled pair.
    CANCELLATION_NOT_ALLOWED: 'cancellation_not_allowed',
    CANCELLATION_DATE_BEFORE_EXPENSE: 'cancellation_date_before_expense',
    CANCELLATION_LOCKED: 'cancellation_locked',
});

// Codes only the authentication commands return (menu.js mapAuthErrorCode).
export const AUTH_ERROR_CODE_AUTH_INVALID_CREDENTIALS = 'auth_invalid_credentials';
export const AUTH_ERROR_CODE_AUTH_SETUP_COMPLETED = 'auth_setup_completed';
// Upgrading from the single-database version: the administrator logs in first.
export const AUTH_ERROR_CODE_ADMIN_LOGIN_REQUIRED = 'admin_login_required';

// Category levels
export const LEVEL_CATEGORY1 = 1;
export const LEVEL_CATEGORY2 = 2;
export const LEVEL_CATEGORY3 = 3;

// Side-trip drafts (sessionStorage keys)
// Detail-form draft persisted across the round-trip to product-management.
// When the user clicks "Open in product master" mid-edit, the in-flight form
// state is serialized to sessionStorage so it can be restored when the user
// comes back via the "Back to detail entry" button. The v1 suffix lets us
// evolve the schema later without crashing on stale drafts in a session.
export const DETAIL_DRAFT_KEY = 'kakeibon.detail_draft.v1';

// Holds the in-flight product-modal state while the user side-jumps to
// manufacturer-management to register a new manufacturer. The return trip
// (manufacturer save → "Back to product entry") lands on
// product-management.html?restore_product=1, which consumes this draft to
// re-open the product modal in its original state — including the
// just-registered manufacturer pre-selected and the original
// "Back to detail entry" target if the user originally came from the
// detail modal.
export const PRODUCT_DRAFT_KEY = 'kakeibon.product_draft.v1';

// Transaction screens
export const SUMMARY_MAX_CHARS = 20;

// Fields a cancelled expense and its refund cannot change (the backend
// refuses them with cancellation_locked).
export const CANCELLATION_LOCKED_FIELDS = ['category1', 'from-account', 'to-account', 'total-amount', 'is-scheduled'];

// Delay before the product autocomplete asks the backend.
export const AUTOCOMPLETE_DEBOUNCE_MS = 180;

// Aggregation and dashboard
/**
 * Group-by axes where one transaction can appear in more than one result
 * row: a TRANSFER is in both its FROM and TO account rows, and a transaction
 * whose details span several categories / products is in each of those rows.
 * On these axes the rows' counts cannot be summed into a transaction count
 * (latent-audit M11), so the total row shows no count or average.
 */
export const MULTI_ROW_GROUP_BYS = new Set(['account', 'category2', 'category3', 'product']);

/** Placeholder for total-row cells that have no meaningful value. */
export const NOT_APPLICABLE = '—';

// Color palette for charts
export const CHART_COLORS = [
    '#FF6384', '#36A2EB', '#FFCE56', '#4BC0C0',
    '#9966FF', '#FF9F40', '#E7E9ED', '#C9CBCF',
    '#7CB342', '#F06292', '#4DD0E1', '#FFD54F'
];

// Most months findMonthlyPeriodContaining (period.js) steps before it falls
// back to the calendar month; only guards against a backend that never
// answers with a matching period (latent-scan2 A3).
export const MAX_PERIOD_STEPS = 6;

// Shared UI components (confirm-dialog.js, toast.js, validation-display.js)
export const CONFIRM_DIALOG_ID = 'confirm-dialog';
export const TOAST_CONTAINER_ID = 'kb-toast-container';
export const TOAST_STYLE_ID = 'kb-toast-style';
export const TOAST_CLASS = 'kb-toast';
export const TOAST_VARIANTS = new Set(['info', 'success', 'warning', 'error']);
export const TOAST_DEFAULT_DURATION_MS = 3000;
export const TOAST_ENTER_TRANSITION_MS = 200;
export const TOAST_EXIT_TRANSITION_MS = 200;
export const VALIDATION_ERROR_CLASS = 'validation-error';
export const VALIDATION_ERROR_STYLE = 'color:#c0392b;font-size:12px;margin-top:4px;line-height:1.3;';
export const CHAR_COUNTER_CLASS = 'char-counter';
export const CHAR_COUNTER_STYLE = 'color:#888;font-size:11px;margin-top:2px;text-align:right;line-height:1.3;';

// Menu bar items. Each item built by menu.js createMenuBar carries one of
// these as its data-action, and handlers find the item by it
// (menu.js getMenuItem), never by its position in the menu, so adding,
// removing or reordering items cannot wire a click to the wrong page.
export const MENU_ACTIONS = Object.freeze({
    BACK_TO_MAIN: 'back-to-main',
    BACK_TO_TRANSACTIONS: 'back-to-transactions',
    LOGOUT: 'logout',
    QUIT: 'quit',
    USER_MANAGEMENT: 'user-management',
    CATEGORY_MANAGEMENT: 'category-management',
    ACCOUNT_MANAGEMENT: 'account-management',
    SHOP_MANAGEMENT: 'shop-management',
    MANUFACTURER_MANAGEMENT: 'manufacturer-management',
    PRODUCT_MANAGEMENT: 'product-management',
    TRANSACTION_MANAGEMENT: 'transaction-management',
    RECURRING_RULE: 'recurring-rule',
    DASHBOARD: 'dashboard',
    AGGREGATION_DAILY: 'aggregation-daily',
    AGGREGATION_WEEKLY: 'aggregation-weekly',
    AGGREGATION_MONTHLY: 'aggregation-monthly',
    AGGREGATION_YEARLY: 'aggregation-yearly',
    AGGREGATION_PERIOD: 'aggregation-period',
});
