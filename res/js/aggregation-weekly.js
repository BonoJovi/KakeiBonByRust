import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { setupIndicators } from './indicators.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers} from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { setupLanguageMenuHandlers, setupLanguageMenu, setupFileMenuHandlers } from './menu.js';
import { HTML_FILES } from './html-files.js';
import { getCurrentSessionUser, isSessionAuthenticated } from './session.js';
import { createMenuBar } from './menu.js';
import * as AggCommon from './aggregation-common.js';

console.log('aggregation-weekly.js loaded');

document.addEventListener('DOMContentLoaded', async function() {
    console.log('[DOMContentLoaded] DOM loaded');

    createMenuBar('management');

    if (!await isSessionAuthenticated()) {
        console.error('Not authenticated, redirecting to login');
        window.location.href = HTML_FILES.INDEX;
        return;
    }

    const user = await getCurrentSessionUser();
    if (!user) {
        console.error('Failed to get user info, redirecting to login');
        window.location.href = HTML_FILES.INDEX;
        return;
    }

    console.log(`Logged in as: ${user.name} (ID: ${user.user_id}, Role: ${user.role})`);

    await i18n.init();
    i18n.updateUI();

    setupMenuHandlers();
    await setupLanguageMenu(rerunAggregationOnLanguageChange);
    setupLanguageMenuHandlers();
    setupFontSizeMenuHandlers();
    await setupFontSizeMenu();
    setupFontSizeModalHandlers();
    await applyFontSize();
    setupIndicators();

    initializeFilterDefaults();
    setupEventHandlers();
    await fitWindowToScreen();

    console.log('[DOMContentLoaded] Initialization complete');
});

function initializeFilterDefaults() {
    const dateInput = document.getElementById('reference-date');

    // Set today's date
    const today = AggCommon.getCurrentDate();
    dateInput.value = AggCommon.formatDate(today);

    updateWeekRangeDisplay();
}

function setupEventHandlers() {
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

    const executeBtn = document.getElementById('execute-btn');
    executeBtn.addEventListener('click', executeAggregation);

    const dateInput = document.getElementById('reference-date');
    dateInput.addEventListener('keypress', (e) => {
        if (e.key === 'Enter') executeAggregation();
    });
    dateInput.addEventListener('change', updateWeekRangeDisplay);

    const weekStartSelect = document.getElementById('week-start');
    weekStartSelect.addEventListener('change', updateWeekRangeDisplay);
}

function updateWeekRangeDisplay() {
    const display = document.getElementById('week-range-display');
    if (!display) return;

    const dateString = document.getElementById('reference-date').value;
    const weekStart = document.getElementById('week-start').value;

    if (!dateString) {
        display.textContent = '';
        return;
    }

    const refDate = new Date(dateString + 'T00:00:00');
    const dayOfWeek = refDate.getDay(); // 0=Sun, 1=Mon, ..., 6=Sat

    // Calculate days back to the start of the week
    let startOffset;
    if (weekStart === 'monday') {
        // Monday=0, Tue=1, ..., Sun=6
        startOffset = (dayOfWeek + 6) % 7;
    } else {
        // Sunday=0, Mon=1, ..., Sat=6
        startOffset = dayOfWeek;
    }

    const startDate = new Date(refDate);
    startDate.setDate(refDate.getDate() - startOffset);
    const endDate = new Date(startDate);
    endDate.setDate(startDate.getDate() + 6);

    const dayNames = {
        en: ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
        ja: ['日', '月', '火', '水', '木', '金', '土']
    };
    const lang = i18n.getCurrentLanguage ? i18n.getCurrentLanguage() : 'en';
    const names = dayNames[lang] || dayNames['en'];

    const formatShortDate = (d) => {
        const y = d.getFullYear();
        const m = String(d.getMonth() + 1).padStart(2, '0');
        const day = String(d.getDate()).padStart(2, '0');
        const dn = names[d.getDay()];
        return `${y}/${m}/${day}(${dn})`;
    };

    const label = i18n.t('aggregation.week_range_label') || 'Target week';
    display.textContent = `${label}: ${formatShortDate(startDate)} ~ ${formatShortDate(endDate)}`;
}

function setupMenuHandlers() {
    setupFileMenuHandlers();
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

    const dateString = document.getElementById('reference-date').value;
    const weekStart = document.getElementById('week-start').value;
    const groupBy = document.getElementById('group-by').value;

    if (!dateString) {
        showMessage('error', i18n.t('aggregation.error_no_date') || 'Please select a date');
        return;
    }

    const includeScheduled = document.getElementById('filter-include-scheduled').checked;
    await runAggregation({ user, groupBy, dateString, weekStart, includeScheduled });
}

async function runAggregation(request) {
    const { user, groupBy, dateString, weekStart, includeScheduled } = request;
    lastRequest = request;

    const resultsContainer = document.getElementById('results-container');
    // Taken only once the request really starts: an Execute stopped by
    // the input checks in executeAggregation must not make the running one stale, or its
    // loading state would never be cleared.
    const isLatest = nextAggregationRequest();
    resultsContainer.classList.add('loading');
    clearMessage();
    
    const accountNote = document.getElementById('account-note');
    if (accountNote) {
        accountNote.style.display = (groupBy === 'account') ? 'block' : 'none';
    }

    try {
        console.log(`Executing weekly aggregation: user_id=${user.user_id}, reference_date=${dateString}, week_start=${weekStart}, group_by=${groupBy}`);

        const results = await invoke('get_weekly_aggregation_by_date', {
            referenceDate: dateString,
            weekStart: weekStart,
            groupBy: groupBy,
            includeScheduled: includeScheduled
        });
        if (!isLatest()) return;

        console.log('Aggregation results:', results);
        
        const tbody = document.getElementById('results-list');
        const tfoot = document.getElementById('results-footer');
        AggCommon.renderResults(results, tbody, tfoot, groupBy);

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

function clearResults() {
    const tbody = document.getElementById('results-list');
    const tfoot = document.getElementById('results-footer');
    const resultCount = document.getElementById('result-count');

    tbody.innerHTML = '';
    tfoot.innerHTML = '';
    resultCount.textContent = '';
}

function showMessage(type, message) {
    const messageEl = document.getElementById('results-message');
    messageEl.textContent = message;
    messageEl.className = `message ${type}`;
    messageEl.style.display = 'block';
}

function clearMessage() {
    const messageEl = document.getElementById('results-message');
    messageEl.textContent = '';
    messageEl.style.display = 'none';
}
