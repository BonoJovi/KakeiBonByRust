import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { escapeHtml } from './escape-html.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers} from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { HTML_FILES } from './html-files.js';
import { getCurrentSessionUser, isSessionAuthenticated } from './session.js';
import { createMenuBar, setupFileMenuHandlers, setupLanguageMenu, setupLanguageMenuHandlers } from './menu.js';
import * as AggCommon from './aggregation-common.js';
import { NOT_APPLICABLE, MIN_YEAR, MAX_YEAR } from './consts.js';
import { findMonthlyPeriodContaining } from './period.js';

console.log('aggregation.js loaded');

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

    await i18n.init();
    i18n.updateUI();

    // Setup menu handlers
    setupMenuHandlers();

    // Setup language menu
    await setupLanguageMenu(rerunAggregationOnLanguageChange);
    setupLanguageMenuHandlers();

    // Setup font size
    setupFontSizeMenuHandlers();
    await setupFontSizeMenu();
    setupFontSizeModalHandlers();
    await applyFontSize();

    // Initialize filter defaults
    await initializeFilterDefaults();

    // Setup event handlers
    setupEventHandlers();

    // Adjust window size
    await fitWindowToScreen();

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

        // Also toggle when clicking the header
        filterHeader.addEventListener('click', (e) => {
            // Don't toggle if clicking directly on the button
            if (e.target !== toggleFilterBtn) {
                filterFormContent.classList.toggle('collapsed');
                toggleFilterBtn.classList.toggle('collapsed');
            }
        });
    }

    // Execute button
    const executeBtn = document.getElementById('execute-btn');
    executeBtn.addEventListener('click', executeAggregation);

    // Enter key in year input
    const yearInput = document.getElementById('year');
    yearInput.addEventListener('keypress', (e) => {
        if (e.key === 'Enter') {
            executeAggregation();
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

// Latest-request guard: a slower, older Execute must not overwrite the
// newer result, message or loading state (latent-scan2 A4).
const nextAggregationRequest = AggCommon.createLatestRequestGuard();

// The group names come from the backend in the language of the request, so
// the labels in a shown result stay in the old language after a language
// change. The last request that started (shown, or still running) is kept,
// and a language change runs it again with the same conditions, even if the
// form was edited since.
let lastRequest = null;

async function rerunAggregationOnLanguageChange() {
    if (!lastRequest) return;
    try {
        await runAggregation(lastRequest);
    } catch (error) {
        console.error('Failed to rerun the aggregation after the language change:', error);
    }
}

async function executeAggregation() {
    const user = await getCurrentSessionUser();
    if (!user) {
        showMessage('error', i18n.t('common.not_authenticated') || 'Not authenticated');
        return;
    }

    const yearInput = document.getElementById('year');
    const monthSelect = document.getElementById('month');
    const groupBySelect = document.getElementById('group-by');

    const year = parseInt(yearInput.value);
    const month = parseInt(monthSelect.value);
    const groupBy = groupBySelect.value;

    // Validate inputs
    if (isNaN(year) || year < MIN_YEAR || year > MAX_YEAR) {
        showMessage('error', i18n.t('aggregation.error_invalid_year') || 'Invalid year');
        return;
    }

    if (isNaN(month) || month < 1 || month > 12) {
        showMessage('error', i18n.t('aggregation.error_invalid_month') || 'Invalid month');
        return;
    }

    const includeScheduled = document.getElementById('filter-include-scheduled').checked;
    await runAggregation({ user, groupBy, year, month, includeScheduled });
}

async function runAggregation(request) {
    const { user, groupBy, year, month, includeScheduled } = request;
    lastRequest = request;

    // Show loading state
    const resultsContainer = document.getElementById('results-container');
    // Taken only once the request really starts: an Execute stopped by
    // the input checks in executeAggregation must not make the running one stale, or its
    // loading state would never be cleared.
    const isLatest = nextAggregationRequest();
    resultsContainer.classList.add('loading');
    clearMessage();
    
    // Show/hide account note based on grouping
    const accountNote = document.getElementById('account-note');
    if (accountNote) {
        accountNote.style.display = (groupBy === 'account') ? 'block' : 'none';
    }

    try {
        console.log(`Executing aggregation: user_id=${user.user_id}, year=${year}, month=${month}, group_by=${groupBy}`);

        const results = await invoke('get_monthly_aggregation', {
            year: year,
            month: month,
            groupBy: groupBy,
            includeScheduled: includeScheduled
        });
        if (!isLatest()) return;

        console.log('Aggregation results:', results);
        displayResults(results, groupBy);

        // Update result count
        const resultCount = document.getElementById('result-count');
        resultCount.textContent = `(${results.length} ${i18n.t('aggregation.items') || 'items'})`;

    } catch (error) {
        if (!isLatest()) return;
        console.error('Aggregation error:', error);
        showMessage('error', AggCommon.translateAggregationError(error));
        clearResults();
    } finally {
        if (isLatest()) {
            resultsContainer.classList.remove('loading');
        }
    }
}

function displayResults(results, groupBy) {
    const tbody = document.getElementById('results-list');
    const tfoot = document.getElementById('results-footer');

    // Clear previous results
    tbody.innerHTML = '';
    tfoot.innerHTML = '';

    if (results.length === 0) {
        tbody.innerHTML = `
            <tr>
                <td colspan="4" class="empty-state">
                    ${i18n.t('aggregation.no_results') || 'No results found'}
                </td>
            </tr>
        `;
        return;
    }

    // Calculate totals
    let totalAmount = 0;
    let totalCount = 0;

    // Display each result
    results.forEach(result => {
        const tr = document.createElement('tr');
        const amountClass = result.total_amount >= 0 ? 'amount-positive' : 'amount-negative';
        const amountPrefix = result.total_amount >= 0 ? '+' : '';
        const averageClass = result.avg_amount >= 0 ? 'amount-positive' : 'amount-negative';
        const averagePrefix = result.avg_amount >= 0 ? '+' : '';

        tr.innerHTML = `
            <td>${escapeHtml(result.group_name || i18n.t('common.unspecified'))}</td>
            <td class="amount ${amountClass}">${amountPrefix}${formatAmount(result.total_amount)}</td>
            <td class="amount">${result.count.toLocaleString()}</td>
            <td class="amount ${averageClass}">${averagePrefix}${formatAmount(result.avg_amount)}</td>
        `;

        tbody.appendChild(tr);

        totalAmount += result.total_amount;
        totalCount += result.count;
    });

    // Calculate overall average. On axes where a transaction can sit in
    // several rows the summed count would over-count it (latent-audit M11),
    // so count / average are omitted from the total row.
    const averageAmount = totalCount > 0 ? Math.round(totalAmount / totalCount) : 0;
    const totalAmountClass = totalAmount >= 0 ? 'amount-positive' : 'amount-negative';
    const totalAverageClass = averageAmount >= 0 ? 'amount-positive' : 'amount-negative';
    const additive = AggCommon.isCountAdditive(groupBy);

    // Display totals in footer
    const footerTr = document.createElement('tr');
    footerTr.innerHTML = `
        <td>${i18n.t('aggregation.total') || 'Total'}</td>
        <td class="amount ${totalAmountClass}">${totalAmount >= 0 ? '+' : ''}${formatAmount(totalAmount)}</td>
        <td class="amount">${additive ? totalCount.toLocaleString() : NOT_APPLICABLE}</td>
        <td class="amount ${additive ? totalAverageClass : ''}">${additive ? `${averageAmount >= 0 ? '+' : ''}${formatAmount(averageAmount)}` : NOT_APPLICABLE}</td>
    `;
    tfoot.appendChild(footerTr);
}

function clearResults() {
    const tbody = document.getElementById('results-list');
    const tfoot = document.getElementById('results-footer');
    const resultCount = document.getElementById('result-count');

    tbody.innerHTML = '';
    tfoot.innerHTML = '';
    resultCount.textContent = '';
}

function formatAmount(amount) {
    // Format as Japanese yen style, sign before the currency symbol:
    // "-¥1,234" rather than "¥-1,234", matching the "+¥1,234" positives
    // (latent-audit L12).
    const formatted = '¥' + Math.abs(amount).toLocaleString();
    return amount < 0 ? `-${formatted}` : formatted;
}

function showMessage(type, message) {
    const messageEl = document.getElementById('results-message');
    messageEl.textContent = message;
    messageEl.className = `message ${type}`;
}

function clearMessage() {
    const messageEl = document.getElementById('results-message');
    messageEl.textContent = '';
    messageEl.className = 'message';
}

// Menu handlers (copied from other management pages)
function setupMenuHandlers() {
    setupFileMenuHandlers();
}
