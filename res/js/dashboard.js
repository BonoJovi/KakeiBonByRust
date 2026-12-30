import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { confirmDialog } from './confirm-dialog.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers } from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { HTML_FILES } from './html-files.js';
import { getCurrentSessionUser, isSessionAuthenticated } from './session.js';
import { createMenuBar, getMenuItem } from './menu.js';
import { getPeriodSettings, formatMonthlyPeriodLabel, formatMonthlyPeriodBaseLabel, fetchMonthlyPeriodBounds, fetchMonthlyPeriodEndDate, findMonthlyPeriodContaining } from './period.js';
import { showToast } from './toast.js';
import { escapeHtml } from './escape-html.js';
import { MIN_YEAR, MAX_YEAR, MENU_ACTIONS } from './consts.js';
import { updateChartTitles, createCategoryColorMap, updateExpensePieChart, updateCategoryBarChart, updateMonthlyTrendChart, formatAmount } from './dashboard-charts.js';

console.log('dashboard.js loaded');

document.addEventListener('DOMContentLoaded', async function() {
    console.log('[DOMContentLoaded] DOM loaded');

    // Create menu bar
    createMenuBar('management');

    // Check session authentication
    if (!await isSessionAuthenticated()) {
        console.error('Not authenticated, redirecting to login');
        window.location.href = HTML_FILES.INDEX;
        return;
    }

    // Get current user info
    const user = await getCurrentSessionUser();
    if (!user) {
        console.error('Failed to get user info, redirecting to login');
        window.location.href = HTML_FILES.INDEX;
        return;
    }

    console.log(`Logged in as: ${user.name} (ID: ${user.user_id}, Role: ${user.role})`);

    // Initialize i18n first for error messages
    await i18n.init();
    i18n.updateUI();

    // Check if user is admin (role 0) - admin cannot access dashboard for privacy reasons
    const ROLE_ADMIN = 0;
    if (user.role === ROLE_ADMIN) {
        console.log('Admin user detected, dashboard access denied');
        // alert() is intentional here: this is a navigation-bound access-denied
        // notice. The blocking modal guarantees the message is seen before the
        // window.location.href below tears down the page. A non-blocking toast
        // would be removed with the DOM mid-render. See Issue #50 comment.
        alert(i18n.t('dashboard.admin_access_denied') || 'Dashboard is not available for administrator accounts. Please login as a regular user.');
        window.location.href = HTML_FILES.INDEX;
        return;
    }

    // Setup menu handlers
    setupMenuHandlers();

    // Setup language menu (handlers first, then populate items)
    setupLanguageMenuHandlers();
    await setupLanguageMenu();

    // Setup font size
    setupFontSizeMenuHandlers();
    await setupFontSizeMenu();
    setupFontSizeModalHandlers();
    await applyFontSize();

    // Initialize filter defaults
    await initializeFilterDefaults();

    // Setup event handlers
    setupEventHandlers();
    setupMaintenanceHandlers();

    // Fit + center the window on this monitor
    await fitWindowToScreen();

    // Load initial dashboard data
    await loadDashboardData();

    console.log('[DOMContentLoaded] Initialization complete');
});

async function initializeFilterDefaults() {
    const yearInput = document.getElementById('year');
    const monthSelect = document.getElementById('month');

    // Open on the monthly period that contains today, not the calendar
    // month: with a custom start day the calendar month can name a future
    // period (latent-scan2 A3).
    const { year, month } = await findMonthlyPeriodContaining(new Date());
    yearInput.value = year;
    monthSelect.value = month;
}

function setupEventHandlers() {
    // Toggle filter section
    const toggleFilterBtn = document.getElementById('toggle-filter-btn');
    const filterFormContent = document.getElementById('filter-form-content');
    const filterHeader = document.getElementById('filter-header');

    if (toggleFilterBtn && filterFormContent) {
        toggleFilterBtn.addEventListener('click', () => {
            filterFormContent.classList.toggle('collapsed');
            toggleFilterBtn.classList.toggle('collapsed');
        });

        filterHeader.addEventListener('click', (e) => {
            if (e.target !== toggleFilterBtn) {
                filterFormContent.classList.toggle('collapsed');
                toggleFilterBtn.classList.toggle('collapsed');
            }
        });
    }

    // Execute button
    const executeBtn = document.getElementById('execute-btn');
    executeBtn.addEventListener('click', loadDashboardData);

    // Enter key in year input
    const yearInput = document.getElementById('year');
    yearInput.addEventListener('keypress', (e) => {
        if (e.key === 'Enter') {
            loadDashboardData();
        }
    });

    // Year spinner buttons
    const yearDownBtn = document.getElementById('year-down');
    const yearUpBtn = document.getElementById('year-up');

    yearDownBtn.addEventListener('click', () => {
        const currentYear = parseInt(yearInput.value) || new Date().getFullYear();
        if (currentYear > MIN_YEAR) {
            yearInput.value = currentYear - 1;
        }
    });

    yearUpBtn.addEventListener('click', () => {
        const currentYear = parseInt(yearInput.value) || new Date().getFullYear();
        if (currentYear < MAX_YEAR) {
            yearInput.value = currentYear + 1;
        }
    });
}

// Bumped per loadDashboardData() call: when the user switches months
// quickly, a slower, older load must not redraw the charts and titles over
// the newer month (latent-scan2 A4; the account balances have their own
// token, accountBalancesToken).
let dashboardLoadToken = 0;

async function loadDashboardData() {
    const token = ++dashboardLoadToken;
    const user = await getCurrentSessionUser();
    if (!user) {
        showMessage('error', 'User not authenticated');
        return;
    }

    const yearInput = document.getElementById('year');
    const monthSelect = document.getElementById('month');
    const trendMonthsSelect = document.getElementById('trend-months');

    const year = parseInt(yearInput.value);
    const month = parseInt(monthSelect.value);
    const trendMonths = parseInt(trendMonthsSelect.value);

    // Validate inputs
    if (isNaN(year) || year < MIN_YEAR || year > MAX_YEAR) {
        showMessage('error', i18n.t('dashboard.error_invalid_year') || 'Invalid year');
        return;
    }

    if (isNaN(month) || month < 1 || month > 12) {
        showMessage('error', i18n.t('dashboard.error_invalid_month') || 'Invalid month');
        return;
    }

    clearMessage();

    try {
        // Refresh the per-account balance snapshot in parallel with the
        // chart data. The user reads them side-by-side to reconcile chart
        // totals against ledger balances.
        loadAccountBalancesAsOf(year, month).catch((err) => {
            console.error('Failed to load account balances:', err);
        });

        // Load data in parallel
        const [categoryData, monthlyTrendData] = await Promise.all([
            invoke('get_monthly_aggregation', {
                userId: user.user_id,
                year: year,
                month: month,
                groupBy: 'category2',
                lang: i18n.getCurrentLanguage()
            }),
            getMonthlyTrendData(user.user_id, year, month, trendMonths)
        ]);

        console.log('Category data:', categoryData);
        console.log('Monthly trend data:', monthlyTrendData);

        const periodSettings = await getPeriodSettings();
        const lang = i18n.getCurrentLanguage();

        const monthPeriod = await formatMonthlyPeriodLabel(year, month, periodSettings.monthStartDay, lang);

        let trendPeriod = '';
        if (monthlyTrendData.length > 0) {
            const oldest = monthlyTrendData[0];
            const newest = monthlyTrendData[monthlyTrendData.length - 1];
            const oldestBase = formatMonthlyPeriodBaseLabel(oldest.year, oldest.month, lang);
            const newestBase = formatMonthlyPeriodBaseLabel(newest.year, newest.month, lang);
            const separator = lang === 'ja' ? '〜' : ' – ';
            const needsBoundsSuffix =
                periodSettings.monthHolidayShift !== 0 || periodSettings.monthStartDay !== 1;
            if (needsBoundsSuffix) {
                const [oldestBounds, newestBounds] = await Promise.all([
                    fetchMonthlyPeriodBounds(oldest.year, oldest.month),
                    fetchMonthlyPeriodBounds(newest.year, newest.month),
                ]);
                const formatShortDate = (d) => `${d.getMonth() + 1}/${d.getDate()}`;
                const rangeOpen = lang === 'ja' ? '（' : ' (';
                const rangeClose = lang === 'ja' ? '）' : ')';
                trendPeriod = `${oldestBase}${separator}${newestBase}${rangeOpen}${formatShortDate(oldestBounds.start)}${separator}${formatShortDate(newestBounds.end)}${rangeClose}`;
            } else {
                trendPeriod = `${oldestBase}${separator}${newestBase}`;
            }
        }

        if (token !== dashboardLoadToken) return;

        // Update chart titles with period
        updateChartTitles(monthPeriod, trendPeriod);

        // Create color map for consistent colors across charts
        const expenses = categoryData.filter(d => d.group_key && d.group_key.startsWith('EXPENSE/'));
        const expenseColorMap = createCategoryColorMap(expenses);

        // Update charts with shared color map
        updateExpensePieChart(categoryData, expenseColorMap);
        updateCategoryBarChart(categoryData, expenseColorMap);
        updateMonthlyTrendChart(monthlyTrendData);

    } catch (error) {
        console.error('Failed to load dashboard data:', error);
        if (token !== dashboardLoadToken) return;
        showMessage('error', error.toString());
    }
}

async function getMonthlyTrendData(userId, year, month, count) {
    const results = [];
    const lang = i18n.getCurrentLanguage();

    for (let i = count - 1; i >= 0; i--) {
        let y = year;
        let m = month - i;

        // Handle year rollover
        while (m <= 0) {
            m += 12;
            y--;
        }

        try {
            const data = await invoke('get_monthly_aggregation', {
                userId: userId,
                year: y,
                month: m,
                groupBy: 'category1',
                lang: lang
            });

            results.push({
                year: y,
                month: m,
                label: `${y}/${m}`,
                data: data
            });
        } catch (error) {
            console.error(`Failed to get data for ${y}/${m}:`, error);
            results.push({
                year: y,
                month: m,
                label: `${y}/${m}`,
                data: []
            });
        }
    }

    return results;
}

function showMessage(type, message) {
    const messageEl = document.getElementById('dashboard-message');
    if (messageEl) {
        messageEl.className = `message ${type}`;
        messageEl.textContent = message;
    }
}

function clearMessage() {
    const messageEl = document.getElementById('dashboard-message');
    if (messageEl) {
        messageEl.className = 'message';
        messageEl.textContent = '';
    }
}

// Menu handlers
function setupMenuHandlers() {
    console.log('[setupMenuHandlers] Setting up menu handlers');

    // File menu
    const fileMenu = document.getElementById('file-menu');
    const fileDropdown = document.getElementById('file-dropdown');
    const adminMenu = document.getElementById('admin-menu');
    const adminDropdown = document.getElementById('admin-dropdown');

    console.log('[setupMenuHandlers] fileMenu:', fileMenu);
    console.log('[setupMenuHandlers] fileDropdown:', fileDropdown);

    // Toggle dropdowns on click
    if (fileMenu && fileDropdown) {
        // The toggle may already be wired by menu.js; the items are only wired here
        if (fileMenu.dataset.initialized !== 'true') {
            fileMenu.addEventListener('click', (e) => {
                e.stopPropagation();
                fileDropdown.classList.toggle('show');
                if (adminDropdown) adminDropdown.classList.remove('show');
            });

            // Prevent clicks inside dropdown from closing it immediately
            fileDropdown.addEventListener('click', (e) => {
                e.stopPropagation();
            });

            fileMenu.dataset.initialized = 'true';
        }

        // File menu items for management pages
        // Structure: Back to Main, separator, Logout, Quit
        const backToMainItem = getMenuItem(fileDropdown, MENU_ACTIONS.BACK_TO_MAIN);
        const logoutItem = getMenuItem(fileDropdown, MENU_ACTIONS.LOGOUT);
        const quitItem = getMenuItem(fileDropdown, MENU_ACTIONS.QUIT);

        console.log('[setupMenuHandlers] backToMainItem:', backToMainItem);
        console.log('[setupMenuHandlers] logoutItem:', logoutItem);
        console.log('[setupMenuHandlers] quitItem:', quitItem);

        if (backToMainItem) {
            backToMainItem.addEventListener('click', function(e) {
                e.stopPropagation();
                console.log('Back to Main clicked');
                window.location.href = HTML_FILES.INDEX;
            });
        }

        if (logoutItem) {
            console.log('[setupMenuHandlers] Adding logout handler');
            logoutItem.addEventListener('click', async function(e) {
                e.preventDefault();
                e.stopPropagation();
                console.log('Logout clicked!');
                fileDropdown.classList.remove('show');
                try {
                    // Use session.clearSession() instead of invoke('logout')
                    const session = await import('./session.js');
                    await session.clearSession();
                    console.log('Session cleared, redirecting to login');
                    window.location.href = HTML_FILES.INDEX;
                } catch (error) {
                    console.error('Logout failed:', error);
                    showToast(i18n.t('error.logout_failed') + ': ' + error, { variant: 'error' });
                }
            });
        } else {
            console.error('[setupMenuHandlers] logoutItem NOT FOUND!');
        }

        if (quitItem) {
            quitItem.addEventListener('click', async function(e) {
                e.preventDefault();
                e.stopPropagation();
                console.log('Quit clicked');
                try {
                    await invoke('handle_quit');
                } catch (error) {
                    console.error('Quit failed:', error);
                    showToast(i18n.t('error.quit_failed') + ': ' + error, { variant: 'error' });
                }
            });
        }
    } else {
        console.error('[setupMenuHandlers] fileMenu or fileDropdown NOT FOUND!');
    }

    // Same semantics as the shared toggle in menu.js, so it does not matter
    // which of the two registers first (see dataset.initialized guard).
    if (adminMenu && adminDropdown && adminMenu.dataset.initialized !== 'true') {
        adminMenu.addEventListener('click', (e) => {
            e.stopPropagation();
            const isShown = adminDropdown.classList.contains('show');
            document.querySelectorAll('.dropdown').forEach((d) => {
                if (d !== adminDropdown) d.classList.remove('show');
            });
            adminDropdown.classList.toggle('show', !isShown);
        });
        adminMenu.dataset.initialized = 'true';
    }

    // Close dropdowns when clicking outside
    document.addEventListener('click', (e) => {
        // Don't close if clicking inside a dropdown
        if (e.target.closest('.dropdown')) {
            return;
        }
        if (fileDropdown) fileDropdown.classList.remove('show');
        if (adminDropdown) adminDropdown.classList.remove('show');
    });

    console.log('[setupMenuHandlers] Setup complete');
}

async function handleMenuClick(menuKey) {
    switch (menuKey) {
        case 'menu.back_to_main':
            window.location.href = HTML_FILES.INDEX;
            break;
        case 'menu.logout':
            try {
                const session = await import('./session.js');
                await session.clearSession();
                window.location.href = HTML_FILES.INDEX;
            } catch (error) {
                console.error('Logout failed:', error);
                showToast(i18n.t('error.logout_failed') + ': ' + error, { variant: 'error' });
            }
            break;
        case 'menu.quit':
            try {
                await invoke('handle_quit');
            } catch (error) {
                console.error('Quit failed:', error);
                showToast(i18n.t('error.quit_failed') + ': ' + error, { variant: 'error' });
            }
            break;
        case 'menu.user_management':
            window.location.href = HTML_FILES.USER_MANAGEMENT;
            break;
        case 'menu.category_management':
            window.location.href = HTML_FILES.CATEGORY_MANAGEMENT;
            break;
        case 'menu.account_management':
            window.location.href = HTML_FILES.ACCOUNT_MANAGEMENT;
            break;
        case 'menu.shop_management':
            window.location.href = HTML_FILES.SHOP_MANAGEMENT;
            break;
        case 'menu.manufacturer_management':
            window.location.href = HTML_FILES.MANUFACTURER_MANAGEMENT;
            break;
        case 'menu.product_management':
            window.location.href = HTML_FILES.PRODUCT_MANAGEMENT;
            break;
        case 'menu.transaction_management':
            window.location.href = HTML_FILES.TRANSACTION_MANAGEMENT;
            break;
        case 'menu.aggregation':
            window.location.href = HTML_FILES.AGGREGATION;
            break;
        case 'menu.aggregation_daily':
            window.location.href = HTML_FILES.AGGREGATION_DAILY;
            break;
        case 'menu.aggregation_weekly':
            window.location.href = HTML_FILES.AGGREGATION_WEEKLY;
            break;
        case 'menu.aggregation_yearly':
            window.location.href = HTML_FILES.AGGREGATION_YEARLY;
            break;
        case 'menu.aggregation_period':
            window.location.href = HTML_FILES.AGGREGATION_PERIOD;
            break;
        case 'menu.dashboard':
            window.location.href = HTML_FILES.DASHBOARD;
            break;
    }
}

async function setupLanguageMenu() {
    const languageDropdown = document.getElementById('language-dropdown');
    if (!languageDropdown) return;

    try {
        // Fetch language names from backend. Each entry is shown in its own
        // native script (English / 日本語 / ...) regardless of the current UI
        // language, so users can always recognize the language they want.
        const languageNames = await invoke('get_language_names');
        const currentLang = i18n.getCurrentLanguage();

        languageDropdown.innerHTML = '';

        for (const [langCode, langName] of languageNames) {
            const item = document.createElement('div');
            item.className = 'dropdown-item';
            item.textContent = langName;
            item.dataset.langCode = langCode;

            // Mark current language with active class
            if (langCode === currentLang) {
                item.classList.add('active');
            }

            // Add click handler for this language item
            item.addEventListener('click', async function(e) {
                e.stopPropagation();
                console.log('Language selected:', langCode);
                await changeLanguage(langCode);
                languageDropdown.classList.remove('show');
            });

            languageDropdown.appendChild(item);
        }
    } catch (error) {
        console.error('Failed to setup language menu:', error);
    }
}

function setupLanguageMenuHandlers() {
    const languageMenu = document.getElementById('language-menu');
    const languageDropdown = document.getElementById('language-dropdown');

    if (!languageMenu || !languageDropdown) {
        console.error('Language menu elements not found');
        return;
    }

    // Remove any existing click handler by cloning the element
    const newLanguageMenu = languageMenu.cloneNode(true);
    languageMenu.parentNode.replaceChild(newLanguageMenu, languageMenu);

    // Re-get references after cloning
    const freshLanguageMenu = document.getElementById('language-menu');
    const freshLanguageDropdown = document.getElementById('language-dropdown');

    // Setup dropdown toggle
    freshLanguageMenu.addEventListener('click', function(e) {
        console.log('Language menu clicked');
        e.stopPropagation();

        const isShown = freshLanguageDropdown.classList.contains('show');

        // Close all other dropdowns first
        document.querySelectorAll('.dropdown').forEach(dropdown => {
            if (dropdown !== freshLanguageDropdown) {
                dropdown.classList.remove('show');
            }
        });

        // Toggle this dropdown
        if (!isShown) {
            freshLanguageDropdown.classList.add('show');
        } else {
            freshLanguageDropdown.classList.remove('show');
        }
    });
}

async function changeLanguage(lang) {
    try {
        await i18n.setLanguage(lang);
        await setupLanguageMenu();
        // Font Size submenu items are built via textContent (no data-i18n),
        // so an explicit redraw is needed after language change.
        await setupFontSizeMenu();

        // Reload dashboard data with new language
        await loadDashboardData();
    } catch (error) {
        console.error('Failed to change language:', error);
    }
}

// =============================================================================
// Data Maintenance: bulk-recalculate header totals + one-click rollback
// =============================================================================

// Holds the backup path returned by the most recent recalc, so the rollback
// button knows which file to point `restore_totals_from_backup` at without
// asking the user to remember it.
let lastRecalculationBackupPath = null;

function setupMaintenanceHandlers() {
    const recalcBtn = document.getElementById('recalc-totals-btn');
    const rollbackBtn = document.getElementById('rollback-totals-btn');
    if (!recalcBtn || !rollbackBtn) return;

    recalcBtn.addEventListener('click', handleRecalculateAllTotals);
    rollbackBtn.addEventListener('click', handleRollbackTotals);
}

function showMaintenanceMessage(type, text) {
    const div = document.getElementById('maintenance-message');
    if (!div) return;
    div.className = `message ${type}`;
    div.textContent = text;
}

// Map rounding/included codes to short human-readable labels for the change
// log textarea. Inlined here (rather than via i18n resources) because the
// labels appear only in this one place and live with the rest of the
// maintenance UI logic.
function roundingLabel(value) {
    const isJa = i18n.getCurrentLanguage && i18n.getCurrentLanguage() === 'ja';
    const map = isJa
        ? { 0: '切捨', 1: '四捨五入', 2: '切上' }
        : { 0: 'Down', 1: 'Half-up', 2: 'Up' };
    return map[value] ?? `?(${value})`;
}

function includedLabel(value) {
    const isJa = i18n.getCurrentLanguage && i18n.getCurrentLanguage() === 'ja';
    // 0 = TAX_INCLUDED (税込), 1 = TAX_EXCLUDED (税抜)
    const map = isJa
        ? { 0: '税込', 1: '税抜' }
        : { 0: 'Incl', 1: 'Excl' };
    return map[value] ?? `?(${value})`;
}

function formatChangeEntry(entry) {
    const detailsSummary = entry.detail_amounts && entry.detail_amounts.length > 0
        ? `[${entry.detail_amounts.join(', ')}]`
        : '[no details]';
    const totalLine = entry.total_amount_before === entry.total_amount_after
        ? `total: ¥${entry.total_amount_before.toLocaleString()} (kept)`
        : `total: ¥${entry.total_amount_before.toLocaleString()} → ¥${entry.total_amount_after.toLocaleString()}`;
    const roundingLine = entry.tax_rounding_type_before === entry.tax_rounding_type_after
        ? `rounding: ${roundingLabel(entry.tax_rounding_type_before)} (kept)`
        : `rounding: ${roundingLabel(entry.tax_rounding_type_before)} → ${roundingLabel(entry.tax_rounding_type_after)}`;
    const includedLine = entry.tax_included_type_before === entry.tax_included_type_after
        ? `included: ${includedLabel(entry.tax_included_type_before)} (kept)`
        : `included: ${includedLabel(entry.tax_included_type_before)} → ${includedLabel(entry.tax_included_type_after)}`;

    return `[${entry.transaction_date}] ${entry.change_type}\n`
        + `  amounts: ${detailsSummary}\n`
        + `  ${totalLine}\n`
        + `  ${roundingLine}\n`
        + `  ${includedLine}`;
}

function renderChangelog(changes) {
    const details = document.getElementById('maintenance-changelog-details');
    const textarea = document.getElementById('maintenance-changelog');
    if (!details || !textarea) return;

    if (!changes || changes.length === 0) {
        details.classList.add('hidden');
        textarea.value = '';
        return;
    }

    textarea.value = changes.map(formatChangeEntry).join('\n\n');
    details.classList.remove('hidden');
}

async function handleRecalculateAllTotals() {
    const confirmed = await confirmDialog({
        message: i18n.t('maintenance.recalc_confirm').replace(/\\n/g, '\n'),
        confirmLabel: i18n.t('maintenance.recalc_button'),
    });
    if (!confirmed) return;

    const recalcBtn = document.getElementById('recalc-totals-btn');
    recalcBtn.disabled = true;
    showMaintenanceMessage('info', i18n.t('maintenance.recalc_in_progress'));

    try {
        const summary = await invoke('recalculate_all_transaction_totals');
        lastRecalculationBackupPath = summary.backup_path;

        // Reveal the rollback button so the user can undo this in one click
        // if anything looks wrong, without having to find the backup file
        // themselves on disk.
        document.getElementById('rollback-totals-btn').classList.remove('hidden');

        const message = i18n.t('maintenance.recalc_success')
            .replace('{0}', summary.settings_corrected)
            .replace('{1}', summary.total_overwritten)
            .replace('{2}', summary.skipped)
            .replace('{3}', summary.total_headers);
        showMaintenanceMessage('success', message);

        renderChangelog(summary.changes);

        // Charts may have used the old totals — refresh them.
        await loadDashboardData();
    } catch (error) {
        console.error('Recalc failed:', error);
        showMaintenanceMessage(
            'error',
            `${i18n.t('maintenance.recalc_error')}: ${error.message || error}`
        );
    } finally {
        recalcBtn.disabled = false;
    }
}

async function handleRollbackTotals() {
    if (!lastRecalculationBackupPath) {
        showMaintenanceMessage('error', i18n.t('maintenance.rollback_no_backup'));
        return;
    }
    const confirmed = await confirmDialog({
        message: i18n.t('maintenance.rollback_confirm').replace(/\\n/g, '\n'),
        confirmLabel: i18n.t('maintenance.rollback_button'),
    });
    if (!confirmed) return;

    const rollbackBtn = document.getElementById('rollback-totals-btn');
    rollbackBtn.disabled = true;
    showMaintenanceMessage('info', i18n.t('maintenance.rollback_in_progress'));

    try {
        const summary = await invoke('restore_totals_from_backup', {
            backupPath: lastRecalculationBackupPath
        });
        const message = i18n.t('maintenance.rollback_success').replace('{0}', summary.restored);
        showMaintenanceMessage('success', message);

        // Hide the rollback button now that it has been used.
        rollbackBtn.classList.add('hidden');
        lastRecalculationBackupPath = null;

        await loadDashboardData();
    } catch (error) {
        console.error('Rollback failed:', error);
        showMaintenanceMessage(
            'error',
            `${i18n.t('maintenance.rollback_error')}: ${error.message || error}`
        );
    } finally {
        rollbackBtn.disabled = false;
    }
}

// =============================================================================
// Account Balances panel (above the charts, follows the year/month filter)
// =============================================================================

/**
 * Load the per-account balance snapshot for the end of the given month's
 * period and render it into the table. The "as of" date is the last day of
 * the user's monthly period (custom start day and holiday shift applied), so
 * the balances line up with the charts' period (latent-audit L14).
 */
// Bumped per loadAccountBalancesAsOf() call: when the month changes quickly,
// a slower, older request must not overwrite the newer month's label or rows.
let accountBalancesToken = 0;

async function loadAccountBalancesAsOf(year, month) {
    const token = ++accountBalancesToken;
    const asOf = await fetchMonthlyPeriodEndDate(year, month);
    if (token !== accountBalancesToken) return;

    const asOfDateEl = document.getElementById('account-balances-as-of-date');
    const tbody = document.getElementById('account-balances-tbody');
    if (!asOfDateEl || !tbody) return;

    const asOfTemplate = i18n.t('dashboard.balance_as_of') || '{date}';
    asOfDateEl.textContent = asOfTemplate.replace('{date}', asOf);
    tbody.innerHTML = `<tr><td colspan="2" class="account-balances-empty">${
        i18n.t('dashboard.balances_loading') || 'Loading...'
    }</td></tr>`;

    let balances;
    try {
        balances = await invoke('get_account_balances_as_of', { asOfDate: asOf });
    } catch (error) {
        if (token !== accountBalancesToken) return;
        tbody.innerHTML = `<tr><td colspan="2" class="account-balances-empty">${
            i18n.t('dashboard.balances_error') || 'Failed to load balances'
        }: ${escapeHtml(error.message || error)}</td></tr>`;
        return;
    }
    if (token !== accountBalancesToken) return;

    if (!balances || balances.length === 0) {
        tbody.innerHTML = `<tr><td colspan="2" class="account-balances-empty">${
            i18n.t('dashboard.balances_empty') || 'No accounts'
        }</td></tr>`;
        return;
    }

    // Filter out the synthetic NONE account — it carries no real balance and
    // would only confuse the reconciliation view.
    const visible = balances.filter((b) => b.account_code !== 'NONE');

    tbody.innerHTML = visible
        .map((b) => {
            const cls = b.balance < 0 ? 'balance-negative' : 'balance-positive';
            // A disabled (closed) account is listed only while it still holds
            // money; mark it so the user knows why it is here.
            const disabledLabel = b.is_disabled === 1
                ? ` ${escapeHtml(i18n.t('common.disabled_label'))}`
                : '';
            return `<tr>
                <td>${escapeHtml(b.account_name)}${disabledLabel}</td>
                <td class="balance-col ${cls}">${escapeHtml(formatAmount(b.balance))}</td>
            </tr>`;
        })
        .join('');
}
