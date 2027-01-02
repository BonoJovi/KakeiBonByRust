# Frontend Test Index

A per-file summary of the frontend tests in JavaScript.

**Last Updated**: 2026-12-31 JST

The counts in parentheses were taken when each entry was written and can lag behind; `npm test` prints the current totals. The `docs-sync` check makes sure every file named here still exists.

---

For detailed Japanese version with all test cases, see [Japanese Frontend Test Index](../ja/FRONTEND_TEST_INDEX.md).

## Quick Reference

### Screen-Specific Tests (83 tests)
- **pages/index-setup-validation.test.js** - Boots the real setup forms (menu.js on index.html) for both the administrator and the user form: a blank or whitespace user name, an empty or whitespace password, fewer than 16 characters (counted as code points, so "password🔐🔐🔐🔐123" is refused) and a confirmation that differs (by one character, by letter case, or empty) are refused with `error.username_required` / `error.password_empty` / `error.password_too_short` / `error.password_mismatch` in that order, without calling `register_admin` / `register_user`; an accepted form sends the trimmed user name and the password as typed (34)
- **pages/user-management-admin-validation.test.js** - Boots the real user management page (admin session): adding a user refuses a blank name under the field and a mismatched, too short (code points) password in the form message, and sends `create_general_user` with the trimmed name; the Save button does not submit without a password; editing another user hides the current-password field, renames when the new password is left blank, and otherwise sets the new password with `reset_general_user_password` (checked first, the encrypted-data refusal explained; latent-audit L23); editing the admin's own row runs the shared self-edit checks, which must never call `update_admin_user_info` and save through `update_admin_user_with_reencryption` (33)
- **pages/user-management-self-edit-validation.test.js** - Boots the real user management page (general-user session) and runs the shared self-edit checks on the user's own row, which must never call `update_general_user_info` and save through `update_general_user_with_reencryption` (16)

### Feature-Specific Tests (611 tests)

- **transaction-detail-tax-calculation.test.js** - Tax calculation tests on the real helpers in `detail-tax-calc.js` (tax rates, 1 yen, the maximum amount, rounding types, exact splits of a tax-included amount, a round trip); a typed tax-included price is always kept, with the tax carved out of it when no exact tax-excluded split exists (latent-audit scan2-T2) (33)
- **toast.test.js** - Toast notification tests (14)
- **custom-validity.test.js** - Native form-validation bubbles in the UI language (`res/js/custom-validity.js`): below `min`, above `max`, a fraction (`step`), an empty required field, an unreadable number and a partly filled date / date-time each get their i18n message (with the min / max value filled in; other field types with bad input keep the WebView message); the message is cleared when the value changes and replaced on the next check; a negative total amount in the real transaction form gets the min message (11)
- **tax-calc.test.js** - Tax calculation utility tests (12)
- **pages/transaction-detail-draft-storage.test.js** - Imports the real detail page module and calls its exported `persistDraft` / `consumeDraft` / `clearDraft` (the detail draft kept in sessionStorage for the detail → product master round trip): a stored draft reads back unchanged, nothing stored reads as null, malformed JSON reads as null and is removed, clear removes the draft, a second persist overwrites the first, and an edit-mode draft keeps `detail_id` and `selected_product_id` (6)
- **pages/transaction-detail-product-link.test.js** - Boots the real detail page: picking a product suggestion sets the hidden product id and picking another replaces it; typing after a pick drops the id, so the detail is saved with `productId` null; editing a product-linked detail restores its id, a free-text detail has none, and a row without a `product_id` field is saved with `productId` null; reopening the window clears the id and the list; the list shows the newest answer with no item active (Enter picks nothing); an answer that arrives after the window was reopened is not shown (9)
- **pages/transaction-detail-form-page.test.js** - Boots the real detail page: the medium and minor categories are saved only when chosen (null otherwise), and clearing the medium category empties the minor category choices; a negative amount is rejected on its field before saving, and 0 yen is saved; the tax rate offers 0 / 8 / 10 % (10 % preselected) and is sent as a number; a memo over 1000 code points is rejected before saving, 1000 emoji are accepted, and a blank memo is saved as null; a tax rate change recalculates from the amount typed last; the tax is rounded by the header rounding type (floor when the header has none); the header total is shown as `¥1,234,567` / `¥0` (20)
- **pages/product-management-product-draft.test.js** - Boots the real product master page: "Open in manufacturer master" saves the window inputs as the product draft, with the transaction to return to from `?return_to=` (null when opened from the menu), and a second jump overwrites the draft; coming back with `?restore_product=1` restores the inputs, removes the draft and shows "Back to detail entry" only when the draft has a transaction to return to; a malformed draft is discarded and no draft opens no window (7)
- **pages/manufacturer-management-product-draft.test.js** - Boots the real manufacturer master page with `?return_to_product=1`: after adding a manufacturer, its id from the reloaded list is written into the product draft as a string, replacing an earlier pick and keeping every other field; without a draft, or when the name is not in the reloaded list, the draft is left as it is; opened from the menu, the draft is not touched (6)
- **modal-double-submit.test.js** - Shared `Modal._handleSave` re-entrancy guard + unhandled-rejection swallow tests (6)
- **modal-stale-save-close.test.js** - Shared `Modal`: a save that finishes after the modal was closed and re-opened does not close or reset the re-opened session, and the re-opened modal can save while the earlier save is still pending (latent-audit L22) (2)
- **modal-utils-focus-trap.test.js** - Shared `setupFocusTrap` for windows that do not use the Modal class: it moves focus itself on every Tab / Shift+Tab (WebKitGTK does not always move focus between buttons), wraps at both ends, skips hidden inputs, disabled controls and hidden parts, brings focus back from behind the window, treats Shift + `Unidentified` as Shift+Tab, does nothing while the window is closed, and the returned function removes it; when a second trapped window is open above another, only the upper one handles Tab, so Tab and Shift+Tab cycle through it, and the lower one traps again once the upper one closes (11)
- **header-recalc-focus-trap.test.js** - The header total recalculation prompt (`header-recalc.js`): Tab and Shift+Tab move between its two buttons and wrap, and Tab from behind the prompt brings focus back inside (4)
- **pages/recurring-rule-delete-focus-trap.test.js** - Boots the real recurring rule page: in the rule delete window Tab wraps from the last button to the first, Shift+Tab moves to the previous button, Tab from behind the window brings focus back inside, and Esc closes the window like Cancel without calling a delete command (4)
- **pages/transaction-detail-focus-trap.test.js** - Boots the real detail page: in the detail add/edit window and the detail delete window Tab wraps from the last button to the first and Shift+Tab from the first to the last (the hidden inputs are not stops), and Tab from behind a window brings focus back inside (6)
- **nav-button-and-amount-style.test.js** - Real page markup and stylesheets: the eight buttons that move to another screen (Manage Shops, Manage Details, the "← Back to …" buttons, Open in product / manufacturer master) carry `.btn-nav`, their pages load `indicators.css`, which paints `.btn-secondary.btn-nav` blue, and the detail screen back button uses `detail_mgmt.back_to_list`; the five aggregation stylesheets style `.amount` with `tabular-nums` and not the monospace font, which WebKit drew smaller (20)
- **indicators-wrap.test.js** - `wrapInputFields` on the real page markup: a field in a row next to a button (the product window's manufacturer select, the detail window's item name) gets one `.input-wrapper` and so one active-field dot; no page ends up with nested wrappers; a bare field in a form group is still wrapped (4)
- **pages/product-management-side-trip-return.test.js** - Boots the real product master page on the side trip from the detail window (`?return_to=`): the Add window opens by itself with or without a typed item name; Cancel goes back to the detail window (`?restore=1`) with the draft unchanged; a successful Save links the new product into the draft and goes back; Cancel pressed while the save is still running goes back only once the save has linked the product, and only once; without the side trip, closing the Add window stays on the page (5)
- **pages/manufacturer-management-side-trip-return.test.js** - Boots the real manufacturer master page on the side trip from the product window (`?return_to_product=1`): Cancel on the Add window goes back to the product window (`?restore_product=1`) with the draft unchanged; a successful Save links the new manufacturer into the draft and goes back; Cancel pressed while the save is still running goes back only once the save has linked the manufacturer, and only once; without the side trip, closing the Add window stays on the page (4)
- **master-crud.test.js** - Shared `saveMasterEntry` + `mapMasterErrorCode` + `formatApiError` (Fable-5 #D3/#D4/#23) tests (30)
- **attach-char-counter-ime.test.js** - `attachCharCounter` baseline + IME composition guard (Fable-5 #D1) tests (8)
- **aggregation-error-translate.test.js** - `translateAggregationError` shape-guard tests (Fable-5 #9): coerces `Err(String)` / `ApiError { code, message }` / `Error` to a substring-matchable string before routing to i18n keys, and swaps unusable coerced values (`"[object Object]"`, `"null"`, `"undefined"`, `""`) for the localised generic banner, so the aggregation banner never renders those literals (13)
- **aggregation-latest-request.test.js** - `createLatestRequestGuard` (aggregation-common.js): only the most recent request is latest, and each guard counts its own requests (latent-audit scan2-A4) (2)
- **parse-amount-strict.test.js** - `parseAmountStrict` money-field strict integer parser (Fable-5 #10): replaces `parseInt(el.value) || 0` across the detail / transaction / recurring-rule submit paths, rejecting decimals, locale commas, scientific notation, sign prefixes, full-width digits, trailing garbage, and precision-losing integers past `Number.MAX_SAFE_INTEGER` (24)
- **format-amount.test.js** - `formatAmount`, the yen format every screen shares: `¥1,234,567`, `¥0`, and `-¥1,234` with the minus sign before `¥` (3)
- **format-local-date.test.js** - `formatLocalDate` timezone-safe `YYYY-MM-DD` formatter (Fable-5 #13): replaces `new Date().toISOString().slice(0, 10)` in the recurring-rule modal so JST users opening the form before 09:00 no longer see yesterday's date in start-date / end-date / anchor-date defaults; test file pins `TZ=Asia/Tokyo` so a UTC regression is actually caught; `formatUtcAsLocalDateTime` shows a stored UTC timestamp (`YYYY-MM-DD HH:MM:SS`) in local time, with the `T` separator, text after the timestamp, non-timestamp and empty cases (22)
- **period-end-date.test.js** - `fetchMonthlyPeriodEndDate` (period.js): the dashboard account balances are taken as of the last day of the user's monthly period (custom start day / holiday shift from `get_monthly_period_bounds`), falling back to the calendar month end if the backend fails (latent-audit L14) (2)
- **period-containing.test.js** - `findMonthlyPeriodContaining` / `findYearlyPeriodContaining` (period.js). Yearly: the year containing a date for starts 01-01, 04-01, 12-31 and 02-31 (month end), on both sides of the start. Monthly: returns the calendar month when its period contains the date, the previous month when that period starts later (start day 25), the next month when it ended earlier (holiday shift back over the month end), keeps stepping when the period is two months away (start day 31 + next business day), wraps the year both ways, and falls back to the calendar month when the backend fails or no period ever matches (latent-audit scan2-A3) (16)
- **aggregation-render-unspecified.test.js** - `renderResults` unspecified-group i18n swap (Fable-5 #22): backend now returns an empty `group_name` string when the SHOP / PRODUCT / ACCOUNT reference is unspecified, and the renderer swaps it for `i18n.t('common.unspecified')` so English users don't see Japanese "指定なし" leaking through (5)
- **pages/transaction-detail-page.test.js** - Boots the real detail page against `transaction-detail-management.html`: opening a product-linked detail and saving without changes keeps its `productId` (latent-audit H3), a double submit adds the detail only once (latent-audit M19), and a legacy row with `amount_including_tax = 0` shows AMOUNT + TAX_AMOUNT instead of ¥0 (latent-audit L7) (3)
- **pages/transaction-detail-included-typing.test.js** - Boots the real detail page: typing a tax-included amount digit by digit keeps every digit (the field is no longer rewritten mid-typing) and saves the typed price (latent-audit scan2-T1) (1)
- **pages/transaction-detail-unreachable-included-price.test.js** - Boots the real detail page: a tax-included price with no exact tax-excluded split (1000 at 10 % floor) is kept as typed and saved as 909 + 91 (latent-audit scan2-T2) (1)
- **pages/transaction-detail-hidden-category.test.js** - Boots the real detail page: editing a detail whose category2 (with its category3) or category3 alone is hidden keeps the category on a memo-only save, the hidden entry being offered with `common.disabled_label` (latent-audit scan2-T3) (2)
- **pages/transaction-detail-product-suggest.test.js** - Boots the real detail page: the medium and minor categories come before the item name; the item name field has a short placeholder and a tooltip hint; focusing the empty field lists product suggestions with the detail's categories (`category1Code` / `category2Code` / `category3Code`); no list appears when focus has already left the field; typing while the focus search is pending does not show its stale answer; picking a suggestion closes the list for good (6)
- **pages/transaction-management-page.test.js** - Boots the real transaction page against `transaction-management.html`: saving a header without details shows no ¥0 recalc prompt and completes the save flow (latent-audit H4); a blank transaction date is rejected with `validation.required` before sending (latent-audit L8); deleting the only row on the last page moves back to the last page, and a late older page response does not overwrite a newer one (latent-audit L5) (4)
- **pages/user-management-reset-log.test.js** - The password reset record on the user management page (admin session): who reset whose password and when, in the order the backend returns it, with the time in local time; an empty record shows `user_mgmt.reset_log_empty` (2)
- **pages/user-management-page.test.js** - Boots the real user management page (admin session): a whitespace-only username is rejected with the required-field message before `create_general_user`, while a normal name still reaches it (latent-audit M13); an admin sees the Add User button and its footer (latent-audit L30); created and updated times are shown in local time, not as stored UTC (4)
- **pages/user-management-delete-last-user.test.js** - Boots the real user management page (admin session): when the backend refuses to delete the last general user (`last_general_user`), the screen shows `user_mgmt.last_general_user` instead of the generic failure with the English backend text (latent-audit scan2-C5) (1)
- **pages/user-management-delete-page.test.js** - Boots the real user management page (admin session): only general user rows have a delete button; the delete button opens the delete window with the user name as it is; Cancel and × close it without deleting; after a cancel, the user picked last is deleted; a successful delete shows `user_mgmt.user_deleted`, reloads the list and closes the window; a `not_found` error shows `error.delete_user_failed` with the backend message and keeps the window open; `admin_protected` shows `user_mgmt.admin_protected`; a name with HTML markup is shown as plain text (9)
- **pages/index-logout-hides-user-setup.test.js** - Boots the real index page (menu.js): logging out while the user-setup form is shown, before the 1 s switch after login has run, or before the login's setup check has answered, leaves only the login form on screen (`#user-setup`, `#admin-setup` and `#app-content` hidden) (latent-audit scan2-C6) (3)
- **pages/index-login-page.test.js** - Boots the real index page (menu.js): with no session the login form is shown and the user name focused; the password field is masked; submitting cancels the browser submission and sends the user name and password as typed (untrimmed) to `login_user`; a successful login shows `login.success` and `login.welcome` (the name as text, not HTML) and switches to the app after 1 s when no user setup is needed; wrong credentials show `error.invalid_credentials`, other errors `error.login_failed` with the backend message; logout clears the session, the fields and the message; when the session cannot be cleared the app stays on screen and `error.logout_failed` is shown (12)
- **pages/file-menu-handlers.test.js** - `setupFileMenuHandlers` in menu.js, the File menu wiring shared by every page except the index page: opening the File menu closes the other dropdowns; a click outside the menu bar closes every dropdown; Back to Transactions runs the page's `beforeBack` first; Logout clears the session; a second call does not wire the items twice (5)
- **pages/recurring-rule-page.test.js** - Boots the real recurring rule page: a TRANSFER template from an account to itself is rejected with `transaction_mgmt.transfer_same_account` before `create_recurring_rule`, while two different accounts still go through, and a backend `transfer_same_account` rejection shows the same message (latent-audit M16) ; a backend `recurring_holiday_shift_too_long` rejection shows `recurring_rule.holiday_shift_too_long` (4)
- **pages/recurring-rule-account-required.test.js** - Boots the real recurring rule page: a rule whose category needs an account left "Unspecified" (EXPENSE: From, INCOME: To, TRANSFER: both) is refused before `create_recurring_rule` with `transaction_mgmt.from_account_required` / `to_account_required`, an income rule with only a To account is created, and a backend `account_required` refusal shows `transaction_mgmt.account_required` (6)
- **pages/recurring-rule-double-submit.test.js** - Boots the real recurring rule page: a double submit while `create_recurring_rule` is in flight invokes it only once (latent-audit M19) (1)
- **pages/recurring-rule-period-range.test.js** - Boots the real recurring rule page: the start / end date pickers are bounded to the seeded holiday years, an out-of-range period is stopped before `create_recurring_rule` with `recurring_rule.period_out_of_range`, a backend `recurring_period_out_of_range` rejection shows the same message, and bounds that changed since the page loaded are applied to the pickers on submit (latent-audit M15 / M18) (5)
- **pages/recurring-rule-anchor-follows-start.test.js** - Boots the real recurring rule page: the daily anchor starts as the start date and follows it until the user edits the anchor, and follows again after Reset (latent-audit scan2-R2) (2)
- **pages/product-management-edit-manufacturer-roundtrip.test.js** - Boots the real product page: editing a product, jumping to the manufacturer master and coming back reopens the same product in edit mode, and saving calls `update_product` for it, never `add_product` (latent-audit scan2-M2) (1)
- **pages/recurring-rule-derived-total.test.js** - Boots the real recurring rule page: the total field is read-only and follows the detail and the header's rounding / tax-included settings, and `create_recurring_rule` receives no typed total (latent-audit M17) (2)
- **pages/recurring-rule-cycle-options.test.js** - Boots the real recurring rule page: the day-of-month mode sends `DAY_OR_END` and the new end-of-month mode sends `END` (latent-audit M14); choosing "daily" resets the holiday shift to "no shift" and disables it (latent-audit L13) (3)
- **pages/recurring-rule-cycle-label-i18n.test.js** - Boots the real recurring rule page with DAY / WEEK / MONTH / YEAR rules: every cycle label in the list comes from i18n (weekly and yearly were fixed English text), and the four cycle keys are seeded for ja and en (latent-audit L16) (2)
- **pages/recurring-rule-date-order.test.js** - Boots the real recurring rule page: an empty start / end date, a start date after the end date and a daily anchor after the end date are each stopped by the form with a localized message instead of the backend's English text, and `create_recurring_rule` is not called; dates in order still create the rule (latent-audit scan2-R8) (5)
- **pages/recurring-rule-reset.test.js** - Boots the real recurring rule page: after choosing Monthly and pressing Reset, the cycle fields match the checked Daily radio again (anchor shown, Monthly fields hidden, holiday shift "no shift" and disabled) and the default dates (today / one year later) are re-applied (latent-audit scan2-R4) (1)
- **pages/recurring-rule-rounding-recalc.test.js** - Boots the real recurring rule page: changing the tax rounding after the amount recomputes the detail's tax fields (tax excluded: 105 at 10 % becomes 11 / 116 under ceil; tax included: the typed 116 stays and the tax-excluded amount becomes 105), and the request sent to `create_recurring_rule` carries them (latent-audit scan2-R5) (2)
- **pages/menu-i18n-seed.test.js** - `menu.back_to_transactions` and every other `data-i18n` key rendered by the menu bar are seeded in `res/sql/dbaccess.sql` for ja and en, so the detail screen's File menu no longer shows the raw key (latent-audit scan2-C2) (2)
- **pages/i18n-literal-user-text.test.js** - User text is inserted literally: `i18n.t()` keeps `$&`, `$'`, `` $` `` and `$$` in a user name, fills every placeholder in one pass (a value containing `{b}` is not filled again), leaves a placeholder with no param as it is, and the recurring-rule delete confirmation keeps a rule name containing `$'` and `{1}` (latent-audit scan2-C4) (7)
- **pages/dashboard-balance-header.test.js** - The dashboard's Account Balances column header uses its own key that resolves to 残高 / Balance after `dbaccess.sql` is applied, instead of `dashboard.balance` (収支, the chart label) (latent-audit scan2-C3) (1)
- **pages/transaction-list-none-account-label.test.js** - Boots the real transaction list: a row whose account is NONE shows `common.unspecified` instead of the stored name 指定なし (latent-audit scan2-M8) (1)
- **pages/transaction-list-account-missing.test.js** - Boots the real transaction list: a row whose category needs an account left "Unspecified" (EXPENSE: From, INCOME: To, TRANSFER: both), saved before the account check, shows `⚠ transaction_mgmt.account_missing_label` on the missing side and `transaction_mgmt.account_missing_hint` under the accounts; rows with the needed account, and the unused side, keep the plain labels; confirming such a scheduled row that the backend refuses with `account_required` shows `transaction_mgmt.account_required` (8)
- **pages/transaction-list-summary.test.js** - Boots the real transaction page: the list's second line is the description (摘要) — the first detail's item name, with "etc." when there are more details, the memo when there are none, "-" when neither, cut to 20 characters with the full text on hover (7)
- **pages/transaction-detail-none-account-label.test.js** - Boots the real transaction detail screen: the header's account shows `common.unspecified` for the NONE account instead of the stored name 指定なし (latent-audit scan2-M8) (1)
- **pages/dashboard-balance-sign.test.js** - Boots the real dashboard: the trend chart's Balance tooltip keeps the minus sign ("-¥30,000"), the axis ticks show the full signed amount without K / M abbreviations, and the account balances read "-¥1,234" (latent-audit scan2-A2) (3)
- **pages/dashboard-default-period.test.js** - Boots the real dashboard with start day 25 on 2026-09-10: it opens on the August period that contains today, not the future September period, and loads that month (latent-audit scan2-A3) (1)
- **pages/dashboard-stale-reload.test.js** - Boots the real dashboard: when a slow September load finishes after a newer March load, the charts and titles stay on March (latent-audit scan2-A4) (1)
- **single-flight.test.js** - `singleFlight` submit guard (latent-audit M19): ignores re-entrant calls, calls `preventDefault` on every submit, releases after resolve and after throw (4)
- **pages/product-management-page.test.js** - Boots the real product master page: editing a product whose manufacturer is disabled keeps `manufacturer_id` on save (latent-audit M5) (1)
- **pages/product-management-link-draft.test.js** - Boots the real product master page from the detail → product-master jump (`?return_to=`): after adding a product, the detail draft is linked only to the product whose name matches exactly, never to another search candidate (latent-audit L17); without a detail draft none is created, an empty search leaves the draft alone, and linking keeps every non-product field (5)
- **pages/shop-management-disabled.test.js** - Boots the real shop master page: "show disabled" lists disabled shops with the disabled label, a late response from a quick double toggle does not overwrite the newer list, and the add / edit form's "disabled" checkbox is shown and sent as `isDisabled` (latent-audit M7) (4)
- **pages/shop-management-side-trip-back.test.js** - Boots the real shop master page on the side trip from the transaction window (session source screen `transaction_mgmt`): the "Back to transaction entry" button is shown and moves to the transaction page, which restores its window from the saved modal state (1)
- **pages/shop-management-no-side-trip-back.test.js** - Boots the real shop master page without the side trip: the "Back to transaction entry" button stays hidden (1)
- **pages/transaction-management-disabled-shop.test.js** - Boots the real transaction page: editing a transaction whose shop is disabled keeps that shop selected (shown with the disabled label) and saves it, while a new transaction is not offered the disabled shop (latent-audit M7) (2)
- **pages/account-management-disabled.test.js** - Boots the real account master page: "show disabled" lists disabled accounts with the disabled label (NONE never listed), a late response from a quick double toggle does not overwrite the newer list, and the add / edit form's "disabled" checkbox is shown and sent as `isDisabled` (latent-audit M7) (4)
- **pages/account-management-save-error-keeps-form.test.js** - Boots the real account master page: a save rejected by the backend (`duplicate_code`) or stopped by the form checks (whitespace-only name) keeps the modal open with the typed input (latent-audit scan2-M4) (2)
- **pages/account-management-validation-i18n.test.js** - Boots the real account master page: the input checks (empty code / name / template / initial balance) show localized messages next to their inputs, and a failed account list load shows only `account_mgmt.failed_to_load`, without "Error loading accounts" or the backend's English detail (latent-audit scan2-R8 follow-up) (5)
- **pages/account-management-code-max-length.test.js** - Boots the real account master page: on add, the account code shows a "n / 50" counter and is cut at 50 characters, a 51-character code is stopped before `add_account` with `validation.max_length`, and a 50-character code is sent; on edit, the read-only code has no counter and an existing code longer than 50 characters is sent to `update_account` unchanged (4)
- **pages/transaction-management-disabled-account.test.js** - Boots the real transaction page: editing a transaction whose account is disabled keeps that account selected (shown with the disabled label) and saves it, while a new transaction is not offered the disabled account (latent-audit M7) (2)
- **pages/transaction-management-category1-has-details.test.js** - Boots the real transaction page: when the backend refuses to change the category1 of a transaction with details (`category1_has_details`), the screen shows `transaction_mgmt.category1_has_details` and keeps the modal open (latent-audit M2) (1)
- **pages/transaction-management-cancellation.test.js** - Boots the real transaction page with a plain expense, a cancelled expense and its refund: the list marks the pair, the edit window offers "Register cancellation" for an actual expense and calls `cancel_transaction` with the refund date, refuses with i18n toasts (refund before the expense, unsaved changes), explains a pair and locks its amount / category / accounts / scheduled flag, keeps the locked total when the tax settings change, starts the refund date at the current minute but not before the expense, and the delete confirmation says what deleting either one does (12)
- **modal-open-awaits-onopen.test.js** - `Modal.open()` returns a promise that settles only after an async `onOpen` has finished (and at once for a synchronous one), so callers can fill the form in afterwards (latent-audit L6) (2)
- **pages/transaction-management-restore-draft.test.js** - Boots the real transaction page with a saved new-transaction draft: the restored date, shop and memo survive the modal's own initialisation (latent-audit L6) (1)
- **pages/transaction-management-shop-roundtrip-draft.test.js** - Boots the real transaction page through the Manage-shops round trip: a new transaction keeps its scheduled flag, an edited one keeps its rounding, account and cleared memo, and a category1 cleared in edit mode stays cleared (latent-audit scan2-T4) (3)
- **pages/transaction-management-rejected-save-keeps-form.test.js** - Boots the real transaction page: a TRANSFER between two "Unspecified" accounts, a total rejected by `parseAmountStrict` (`1e3`) and a generic backend error each keep the modal open with the date, total and memo (latent-audit scan2-T5) (3)
- **pages/transaction-management-restore-disabled-shop.test.js** - Boots the real transaction page with a saved draft whose shop was disabled since: the restored new transaction falls back to "Unspecified" (latent-audit M7, reachable since L6) (1)
- **pages/transaction-management-restore-reopened.test.js** - Boots the real transaction page with a saved draft, then closes and reopens the modal while the restore is still waiting: the draft is not written into the reopened form (latent-audit L6) (1)
- **pages/transaction-management-add-account-groups.test.js** - Boots the real transaction page: the add window shows both the From and To account fields, also after an income or expense was opened for editing and closed, and an edit opened after it still hides the unused field (4)
- **pages/aggregation-monthly-page.test.js** - Boots the real monthly aggregation page: an empty `group_name` renders as `common.unspecified` (latent-audit M12); the total row shows "—" for count / average on the account and category2 axes, and still sums the count on category1 (latent-audit M11); negative amounts render as "-¥1,234" (latent-audit L12) (5)
- **pages/aggregation-yearly-total-count.test.js** - Boots the real yearly aggregation page: the shared renderer's total row shows "—" for count / average on the account axis (latent-audit M11) (1)
- **pages/aggregation-default-period-monthly.test.js** - Boots the real monthly aggregation page with start day 25 on 2026-09-10: it opens on the August period that contains today, not the future September period (latent-audit scan2-A3) (1)
- **pages/aggregation-default-period-yearly.test.js** - Boots the real yearly aggregation page with the year starting 04-01 on 2026-02-10: it opens on 2025, the period that contains today, not the future 2026 period (latent-audit scan2-A3) (1)
- **pages/aggregation-monthly-stale.test.js** - Boots the real monthly aggregation page (shared scenario in `pages/_aggregation-stale.js`): a slower, older Execute neither overwrites the newer table nor shows its error, the loading state stays until the latest request finishes, and an Execute stopped by the input checks does not leave the running request's loading state on (latent-audit scan2-A4) (4)
- **pages/aggregation-daily-stale.test.js** - Boots the real daily aggregation page (shared scenario in `pages/_aggregation-stale.js`): a slower, older Execute neither overwrites the newer table nor shows its error, the loading state stays until the latest request finishes, and an Execute stopped by the input checks does not leave the running request's loading state on (latent-audit scan2-A4) (4)
- **pages/aggregation-weekly-stale.test.js** - Boots the real weekly aggregation page (shared scenario in `pages/_aggregation-stale.js`): a slower, older Execute neither overwrites the newer table nor shows its error, the loading state stays until the latest request finishes, and an Execute stopped by the input checks does not leave the running request's loading state on (latent-audit scan2-A4) (4)
- **pages/aggregation-period-stale.test.js** - Boots the real period aggregation page (shared scenario in `pages/_aggregation-stale.js`): a slower, older Execute neither overwrites the newer table nor shows its error, the loading state stays until the latest request finishes, and an Execute stopped by the input checks does not leave the running request's loading state on (latent-audit scan2-A4) (4)
- **pages/aggregation-yearly-stale.test.js** - Boots the real yearly aggregation page (shared scenario in `pages/_aggregation-stale.js`): a slower, older Execute neither overwrites the newer table nor shows its error, the loading state stays until the latest request finishes, and an Execute stopped by the input checks does not leave the running request's loading state on (latent-audit scan2-A4) (4)
- **pages/aggregation-monthly-language-change.test.js** - Boots the real monthly aggregation page (shared scenario in `pages/_aggregation-language.js`): once an aggregation has started (shown or still running), a language change runs it again with the same conditions, even after the form was edited, so the group names from the backend follow the new language; the late old-language answer is dropped; before any Execute it runs nothing (4)
- **pages/aggregation-daily-language-change.test.js** - Boots the real daily aggregation page (shared scenario in `pages/_aggregation-language.js`): once an aggregation has started (shown or still running), a language change runs it again with the same conditions, even after the form was edited, so the group names from the backend follow the new language; the late old-language answer is dropped; before any Execute it runs nothing (4)
- **pages/aggregation-weekly-language-change.test.js** - Boots the real weekly aggregation page (shared scenario in `pages/_aggregation-language.js`): once an aggregation has started (shown or still running), a language change runs it again with the same conditions, even after the form was edited, so the group names from the backend follow the new language; the late old-language answer is dropped; before any Execute it runs nothing (4)
- **pages/aggregation-period-language-change.test.js** - Boots the real period aggregation page (shared scenario in `pages/_aggregation-language.js`): once an aggregation has started (shown or still running), a language change runs it again with the same conditions, even after the form was edited, so the group names from the backend follow the new language; the late old-language answer is dropped; before any Execute it runs nothing (4)
- **pages/aggregation-yearly-language-change.test.js** - Boots the real yearly aggregation page (shared scenario in `pages/_aggregation-language.js`): once an aggregation has started (shown or still running), a language change runs it again with the same conditions, even after the form was edited, so the group names from the backend follow the new language; the late old-language answer is dropped; before any Execute it runs nothing (4)
- **language-menu-late-render.test.js** - `language-menu.js`: the items run the screen's latest callback even when the callback-less render from menu.js finishes after the screen's render (1)
- **pages/dashboard-bar-top10.test.js** - Boots the real dashboard: the category bar chart lists the largest expenses first (by magnitude, since expense totals are negative) and its top 10 keeps the largest one (latent-audit scan2-A1) (1)
- **pages/dashboard-recalc-confirm.test.js** - Boots the real dashboard: "Recalculate all header totals" asks in the app's confirmation window instead of the native confirm(); Cancel runs nothing and the confirm button runs the recalculation (2)
- **confirm-dialog.test.js** - `confirm-dialog.js`: the app confirmation window shows the message (line breaks kept), title and button labels, answers true only for the confirm button (false for Cancel, ×, Esc and a click outside), moves Tab / Shift+Tab between its buttons with the focus on Cancel first, shows markup in the message as text, uses the danger color for deletions, and answers an earlier open question with false (10)
- **no-native-confirm.test.js** - No script in `res/js` calls the native `confirm()`, either bare or through `window.` / `self.` / `globalThis.` (a method of another object such as `obj.confirm(` is not counted) (1)
- **pages/index-admin-recovery.test.js** - Administrator recovery on the login page (admin-recovery.js via menu.js): after setup the recovery code is shown once before the login form and removed when confirmed; "Forgot the administrator password?" opens a form that sends the name, code and new password, an empty code is stopped before sending, a wrong name or code shows `recovery.invalid`, a right one returns to the login form with `recovery.success`; a login whose password the administrator set shows `login.password_reset_notice` as a warning that stays (5)
- **pages/index-upgrade-login.test.js** - Logging in after upgrading from the single-database version (menu.js on index.html): the administrator's first login shows the recovery code once before the app goes on and logging out takes it off the screen, and a general user who logs in first gets `error.admin_login_required` (3)
- **pages/index-missing-common-database.test.js** - Starting with the common database missing (menu.js on index.html): when users' data files exist but no user is registered, the page explains how to restore the backup instead of showing setup or login (1)
- **pages/index-setup-page.test.js** - Boots the real setup forms (menu.js on index.html): a blank username is stopped before `register_admin`, a backend "Username cannot be empty" is reported as the username error (not the password one), and `duplicate_name` shows `error.username_duplicate` (latent-audit L25) (3)
- **pages/category-management-page.test.js** - Boots the real category management page: moving or showing a category that no longer exists shows `category_mgmt.not_found` and reloads the tree (latent-audit L19) (2)
- **pages/category-management-move-buttons.test.js** - Boots the real category management page: the first / last *visible* CATEGORY2 and CATEGORY3 have their ↑ / ↓ disabled, ignoring hidden siblings listed after them; hidden rows have no ↑/↓ (latent-audit scan2-M5) (2)
- **pages/transaction-management-filter-hidden-category.test.js** - Boots the real transaction list: the category filter also offers a hidden CATEGORY2 and its CATEGORY3, labelled with `common.disabled_label`, so their past transactions can still be searched (latent-audit scan2-M7) (1)
- **pages/transaction-management-save-before-details.test.js** - Boots the real transaction list: "Manage details" with unsaved header edits asks in an in-app dialog (`#save-before-details-modal`, `transaction_mgmt.save_before_details_confirm`, no native `confirm()`), saves the header through the normal save and moves on, and a second click while saving does not save twice; Cancel or Esc closes only the dialog and keeps the edit modal open without saving; without changes it moves on at once (latent-audit scan2-T6) (5)
- **pages/transaction-management-edit-roundtrip.test.js** - Boots the real transaction list: opening a saved header shows its date without seconds (00:00 when it has no time), a null memo as an empty field and the other saved values; saving sends the date as `YYYY-MM-DD HH:MM:00`, the memo trimmed (blank → null) and the accounts as their codes (`NONE` when none is chosen); a header saved without changes sends its saved values back, and a new header goes to `save_transaction_header` (10)
- **pages/transaction-management-edit-accounts.test.js** - Boots the real transaction list: choosing a category shows the From account for an expense, the To account for an income and both for a transfer or any other category; a hidden account is set to `NONE` and no category hides both; clicking Save sends a filled-in header and a total of 0, but not a header with no date, category or total, and a transfer with the same account twice shows `transaction_mgmt.transfer_same_account` instead (14)
- **pages/transaction-management-edit-shop.test.js** - Boots the real transaction list: the Shop select lists Unspecified first and then the shops in order; opening a saved header selects its shop, and Unspecified when it has none or the shop is not in the list; saving sends the chosen shop as an integer `shopId`, or null for Unspecified, for an edited and for a new header (11)
- **pages/transaction-management-edit-modal-errors.test.js** - Boots the real transaction list: opening a transaction shows the edit title and loads that header, the add window shows the add title and loads none; after the window is closed the next add saves a new header and the next edit updates the transaction that was opened; a failed save shows `transaction_mgmt.failed_to_save` with the backend message (or the plain text) and keeps the window open, a backend memo limit error is shown under the memo instead and is gone when the window is opened again; a failed load shows `transaction_mgmt.failed_to_load` with the backend message (11)
- **pages/transaction-management-amounts.test.js** - Boots the real transaction list: the list shows each total as `¥` with ja-JP commas (`¥1,234,567`, `¥999`, `¥0`); the edit window shows the saved total as plain digits and sends it back unchanged, and a typed total of plain digits is sent as a number; on Save the field's own checks stop "1,000", "1099.5" and "-5", and "1e3" or a total past the safe integer range shows `common.error_amount_not_integer` under the field without sending; the message clears once the total is fixed (12)
- **pages/transaction-management-account-required.test.js** - Boots the real transaction list: saving a header whose category needs an account left "Unspecified" (EXPENSE: From, INCOME: To, TRANSFER: both) is refused with a message under the empty field and the window stays open; the message clears once the account is chosen, an income with only a To account is sent, and a backend `account_required` refusal shows the `transaction_mgmt.account_required` toast (7)
- **pages/user-management-password-page.test.js** - Admin session: a 16-space password is reported as the password error, not as the raw `user_mgmt.empty_name` key on the username (latent-audit L24); 8 emoji (16 UTF-16 units, 8 characters) are rejected by the frontend length check (latent-audit L31) (2)
- **pages/user-management-nonadmin-page.test.js** - General-user session: no Add User button, no empty footer line where the button was, and no delete button on the user's own row (latent-audit L30) (3)
- **pages/index-setup-password-length.test.js** - Setup forms count password characters, not UTF-16 units: 8 emoji are rejected for admin and user setup (latent-audit L31) (2)
- **release-bundle-excludes-tests.test.js** - Walks the folder that Tauri bundles into the app (`build.frontendDist` in tauri.conf.json) and finds no test files and no `node_modules` there (2)

### Aggregation Tests (115 tests)
- **aggregation-daily.test.js** - Daily aggregation (16)
- **aggregation-weekly.test.js** - Weekly aggregation (22)
- **aggregation-monthly.test.js** - Monthly aggregation (33)
- **aggregation-yearly.test.js** - Yearly aggregation (21)
- **aggregation-period.test.js** - Period aggregation (23)

### Language, Layout and Project Rules
- **line-height-language.test.js** - Every page loads `menu.css`, which gives `body` a unitless line-height that form controls inherit, and no stylesheet resets it to `normal`, so rows keep their height when the language changes (35)
- **pages/account-management-template-language.test.js** - Boots the real account master page: template names are shown in Japanese, follow a change to English in the open dialog, and the chosen template is kept (3)
- **pages/dashboard-changelog-labels.test.js** - Boots the real dashboard: the recalculation change log names the tax rounding and tax-included settings with i18n keys, not words written in dashboard.js (1)
- **pages/recurring-rule-language-change.test.js** - Boots the real recurring rule page: a change to English redraws the category choices and the rules list and keeps the choices (1)
- **pages/transaction-detail-language-change.test.js** - Boots the real detail page: a change to English redraws the category names in the detail list (1)
- **pages/transaction-management-account-groups-by-code.test.js** - Boots the real transaction window: which account fields are shown follows the category code (EXPENSE: From, INCOME: To, TRANSFER: both), not the displayed name (3)
- **pages/transaction-management-language-change.test.js** - Boots the real transaction list: category names start in Japanese, and a change to English redraws the list and the filter (2)
- **project-rules.test.js** - Project rules read from the sources: SQL only in sql_queries.rs, ja and en text for every i18n key, `.js` in imports, constants in consts.rs / consts.js, types in src/types, no Rust tests in production files, camelCase names, files under the split limit (9)

### Shared helpers (not counted in the jest total)
- **aggregation-test-helpers.js** - Shared mock/fixture helpers imported by the aggregation `.test.js` files
- **pages/_user-self-edit-checks.js** - Self-edit checks shared by the admin and general-user user management tests: every save of one's own row, a rename included, needs the current password and goes through the command that checks it (`newPassword` null for a rename); refusals in order: mismatch (also a confirmation without a password), whitespace, too short, current password missing; a wrong current password is shown under that field
- **pages/_aggregation-language.js** - Language-change scenario shared by the five `pages/aggregation-*-language-change.test.js` files
- **pages/_page-harness.js** - Shared jsdom page harness (module mocks, page body loading, boot) used by `pages/*.test.js` and `modal-stale-save-close.test.js`

---

## Test Statistics Summary

| Category | Test Count |
|----------|------------|
| **Screen-Specific Tests** | **83** |
| pages/index-setup-validation.test.js | 34 |
| pages/user-management-admin-validation.test.js | 33 |
| pages/user-management-self-edit-validation.test.js | 16 |
| **Feature-Specific Tests** | **611** |
| transaction-detail-tax-calculation.test.js | 33 |
| toast.test.js | 14 |
| custom-validity.test.js | 11 |
| tax-calc.test.js | 12 |
| pages/transaction-detail-draft-storage.test.js | 6 |
| pages/transaction-detail-product-link.test.js | 9 |
| pages/transaction-detail-form-page.test.js | 20 |
| pages/product-management-product-draft.test.js | 7 |
| pages/manufacturer-management-product-draft.test.js | 6 |
| modal-double-submit.test.js | 6 |
| modal-stale-save-close.test.js | 2 |
| modal-utils-focus-trap.test.js | 11 |
| header-recalc-focus-trap.test.js | 4 |
| pages/recurring-rule-delete-focus-trap.test.js | 4 |
| pages/transaction-detail-focus-trap.test.js | 6 |
| nav-button-and-amount-style.test.js | 20 |
| indicators-wrap.test.js | 4 |
| pages/product-management-side-trip-return.test.js | 5 |
| pages/manufacturer-management-side-trip-return.test.js | 4 |
| master-crud.test.js | 30 |
| attach-char-counter-ime.test.js | 8 |
| aggregation-error-translate.test.js | 13 |
| aggregation-latest-request.test.js | 2 |
| parse-amount-strict.test.js | 24 |
| format-amount.test.js | 3 |
| format-local-date.test.js | 22 |
| period-end-date.test.js | 2 |
| period-containing.test.js | 16 |
| aggregation-render-unspecified.test.js | 5 |
| pages/transaction-detail-page.test.js | 3 |
| pages/transaction-detail-included-typing.test.js | 1 |
| pages/transaction-detail-unreachable-included-price.test.js | 1 |
| pages/transaction-detail-hidden-category.test.js | 2 |
| pages/transaction-detail-product-suggest.test.js | 6 |
| pages/transaction-management-page.test.js | 4 |
| pages/user-management-page.test.js | 4 |
| pages/user-management-reset-log.test.js | 2 |
| pages/user-management-delete-last-user.test.js | 1 |
| pages/user-management-delete-page.test.js | 9 |
| pages/index-logout-hides-user-setup.test.js | 3 |
| pages/index-login-page.test.js | 12 |
| pages/file-menu-handlers.test.js | 5 |
| pages/recurring-rule-page.test.js | 4 |
| pages/recurring-rule-account-required.test.js | 6 |
| pages/recurring-rule-double-submit.test.js | 1 |
| pages/recurring-rule-period-range.test.js | 5 |
| pages/recurring-rule-anchor-follows-start.test.js | 2 |
| pages/product-management-edit-manufacturer-roundtrip.test.js | 1 |
| pages/recurring-rule-derived-total.test.js | 2 |
| pages/recurring-rule-cycle-options.test.js | 3 |
| pages/recurring-rule-cycle-label-i18n.test.js | 2 |
| pages/recurring-rule-date-order.test.js | 5 |
| pages/recurring-rule-reset.test.js | 1 |
| pages/recurring-rule-rounding-recalc.test.js | 2 |
| pages/menu-i18n-seed.test.js | 2 |
| pages/i18n-literal-user-text.test.js | 7 |
| pages/dashboard-balance-header.test.js | 1 |
| pages/transaction-list-none-account-label.test.js | 1 |
| pages/transaction-list-account-missing.test.js | 8 |
| pages/transaction-list-summary.test.js | 7 |
| pages/transaction-detail-none-account-label.test.js | 1 |
| pages/dashboard-balance-sign.test.js | 3 |
| pages/dashboard-default-period.test.js | 1 |
| pages/dashboard-stale-reload.test.js | 1 |
| single-flight.test.js | 4 |
| pages/product-management-page.test.js | 1 |
| pages/product-management-link-draft.test.js | 5 |
| pages/shop-management-disabled.test.js | 4 |
| pages/shop-management-side-trip-back.test.js | 1 |
| pages/shop-management-no-side-trip-back.test.js | 1 |
| pages/transaction-management-disabled-shop.test.js | 2 |
| pages/account-management-disabled.test.js | 4 |
| pages/account-management-save-error-keeps-form.test.js | 2 |
| pages/account-management-validation-i18n.test.js | 5 |
| pages/account-management-code-max-length.test.js | 4 |
| pages/transaction-management-disabled-account.test.js | 2 |
| pages/transaction-management-category1-has-details.test.js | 1 |
| pages/transaction-management-cancellation.test.js | 12 |
| modal-open-awaits-onopen.test.js | 2 |
| pages/transaction-management-restore-draft.test.js | 1 |
| pages/transaction-management-shop-roundtrip-draft.test.js | 3 |
| pages/transaction-management-rejected-save-keeps-form.test.js | 3 |
| pages/transaction-management-restore-disabled-shop.test.js | 1 |
| pages/transaction-management-restore-reopened.test.js | 1 |
| pages/transaction-management-add-account-groups.test.js | 4 |
| pages/aggregation-monthly-page.test.js | 5 |
| pages/aggregation-yearly-total-count.test.js | 1 |
| pages/aggregation-default-period-monthly.test.js | 1 |
| pages/aggregation-default-period-yearly.test.js | 1 |
| pages/aggregation-monthly-stale.test.js | 4 |
| pages/aggregation-daily-stale.test.js | 4 |
| pages/aggregation-weekly-stale.test.js | 4 |
| pages/aggregation-period-stale.test.js | 4 |
| pages/aggregation-yearly-stale.test.js | 4 |
| pages/aggregation-monthly-language-change.test.js | 4 |
| pages/aggregation-daily-language-change.test.js | 4 |
| pages/aggregation-weekly-language-change.test.js | 4 |
| pages/aggregation-period-language-change.test.js | 4 |
| pages/aggregation-yearly-language-change.test.js | 4 |
| language-menu-late-render.test.js | 1 |
| pages/dashboard-bar-top10.test.js | 1 |
| pages/dashboard-recalc-confirm.test.js | 2 |
| confirm-dialog.test.js | 10 |
| no-native-confirm.test.js | 1 |
| pages/index-admin-recovery.test.js | 5 |
| pages/index-upgrade-login.test.js | 3 |
| pages/index-missing-common-database.test.js | 1 |
| pages/index-setup-page.test.js | 3 |
| pages/category-management-page.test.js | 2 |
| pages/category-management-move-buttons.test.js | 2 |
| pages/transaction-management-filter-hidden-category.test.js | 1 |
| pages/transaction-management-save-before-details.test.js | 5 |
| pages/transaction-management-edit-roundtrip.test.js | 10 |
| pages/transaction-management-edit-accounts.test.js | 14 |
| pages/transaction-management-edit-shop.test.js | 11 |
| pages/transaction-management-edit-modal-errors.test.js | 11 |
| pages/transaction-management-amounts.test.js | 12 |
| pages/transaction-management-account-required.test.js | 7 |
| pages/user-management-password-page.test.js | 2 |
| pages/user-management-nonadmin-page.test.js | 3 |
| pages/index-setup-password-length.test.js | 2 |
| release-bundle-excludes-tests.test.js | 2 |
| **Aggregation Tests** | **115** |
| aggregation-daily.test.js | 16 |
| aggregation-weekly.test.js | 22 |
| aggregation-monthly.test.js | 33 |
| aggregation-yearly.test.js | 21 |
| aggregation-period.test.js | 23 |
| **Total (jest)** | **829** |

Grand total is Screen + Feature + Aggregation.

---

## How to Run Tests

### Run all tests

```bash
cd tests/frontend
npm test
```

### Run specific test file

```bash
cd tests/frontend
npm test pages/index-setup-validation.test.js
npm test pages/index-login-page.test.js
npm test pages/user-management-delete-page.test.js
```

### Run specific test case

```bash
npm test -- --testNamePattern="Empty Password"
npm test -- --testNamePattern="Username Validation"
```

### Generate coverage report

```bash
npm run test:coverage
```

### Refreshing the authoritative counts

```bash
cd tests/frontend
node --experimental-vm-modules node_modules/jest/bin/jest.js --json > /tmp/jest.json
# Per-file counts:
node -e "const j=JSON.parse(require('fs').readFileSync('/tmp/jest.json','utf8')); \
  j.testResults.map(r=>({f:r.name.replace(/^.*\\//,''),n:r.assertionResults.length})) \
  .sort((a,b)=>a.f.localeCompare(b.f)).forEach(r=>console.log(String(r.n).padStart(4)+'  '+r.f)); \
  console.log('total:',j.numTotalTests);"
```

---

## Related Documents

- [Backend Test Index](BACKEND_TEST_INDEX.md) - Complete list of Rust tests
- [Test Overview](TEST_OVERVIEW.md) - Test strategy and execution guide
- [Test Design](TEST_DESIGN.md) - Test architecture and design philosophy
- [Test Results](TEST_RESULTS.md) - Latest test execution results
