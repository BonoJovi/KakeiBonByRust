import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { confirmDialog } from './confirm-dialog.js';
import { setupIndicators } from './indicators.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers } from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { setupLanguageMenuHandlers, setupLanguageMenu, handleLogout, handleQuit } from './menu.js';
import { HTML_FILES } from './html-files.js';
import { TAX_ROUND_DOWN, TAX_ROUND_HALF_UP, TAX_ROUND_UP, ROLE_ADMIN, ROLE_USER, MAX_MEMO_LEN, SOURCE_SCREEN_TRANSACTION_MGMT, SUMMARY_MAX_CHARS, CANCELLATION_LOCKED_FIELDS, API_ERROR_CODES } from './consts.js';
import { Modal } from './modal.js';
import { getCurrentSessionUser, isSessionAuthenticated, setSessionSourceScreen, getSessionModalState, setSessionModalState, clearSessionModalState } from './session.js';
import { createMenuBar } from './menu.js';
import { applyHeaderRecalculationPrompt } from './header-recalc.js';
import { calculateRecommendedTotal } from './tax-calc.js';
import { showValidationError, clearValidationError, showMaxLengthError, attachCharCounter } from './validation-display.js';
import { showToast } from './toast.js';
import { parseAmountStrict } from './parse-amount-strict.js';
import { escapeHtml } from './escape-html.js';
import { formatApiError } from './master-crud.js';
import { missingRequiredAccounts } from './required-accounts.js';

let currentUserId = null;
let currentUserRole = null;

// Pagination state
let currentPage = 1;
// Incremented per loadTransactions call; a response whose token is no longer
// the latest is dropped, so a slow earlier page request can never overwrite
// a newer one (latent-audit L5).
let loadTransactionsToken = 0;
const perPage = 50;

// Filter state
let currentFilters = {
    startDate: null,
    endDate: null,
    category1Code: null,
    category2Code: null,
    category3Code: null,
    minAmount: null,
    maxAmount: null,
    keyword: null,
    includeScheduled: false
};

document.addEventListener('DOMContentLoaded', async function() {
    
    // Create menu bar
    createMenuBar('management');
    try {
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
        
        currentUserId = user.user_id;
        currentUserRole = user.role;
        console.log(`Logged in as: ${user.name} (ID: ${currentUserId}, Role: ${currentUserRole})`);

        // Initialize i18n
        await i18n.init();
        i18n.updateUI();

        // Check if user is admin - admin cannot access transaction management
        if (currentUserRole === ROLE_ADMIN) {
            console.log('Admin user detected, transaction management access denied');
            // alert() is intentional here: navigation-bound access-denied
            // notice (see Issue #50 rule). Blocking alert guarantees the
            // message is seen before window.location.href tears down the page.
            alert(i18n.t('transaction.admin_access_denied') || 'Transaction management is not available for administrator accounts. Please login as a regular user.');
            window.location.href = HTML_FILES.INDEX;
            return;
        }

        // Setup menu handlers
        setupMenuHandlers();
        
        // Setup language and font size menus
        await setupLanguageMenu();
        setupLanguageMenuHandlers();
        
        setupFontSizeMenuHandlers();
        await setupFontSizeMenu();
        setupFontSizeModalHandlers();
        await applyFontSize();
        
        // Setup accessibility indicators
        setupIndicators();
        
        // Setup event listeners
        setupEventListeners();
        
        // Load category data for filters
        await loadCategoriesForFilter();
        
        // Load transactions
        await loadTransactions();
        
        // Check if we need to restore modal state
        await restoreModalState();
        
        // Fit + center the window on this monitor
        await fitWindowToScreen();
        
    } catch (error) {
        console.error('Failed to initialize:', error);
    }
});


function setupMenuHandlers() {
    // File menu handlers
    const fileMenu = document.getElementById('file-menu');
    const fileDropdown = document.getElementById('file-dropdown');
    
    if (fileMenu && fileDropdown) {
        // The toggle may already be wired by menu.js; the items are only wired here
        if (fileMenu.dataset.initialized !== 'true') {
            fileMenu.addEventListener('click', (e) => {
                e.stopPropagation();
                fileDropdown.classList.toggle('show');
            });
            fileMenu.dataset.initialized = 'true';
        }
        
        // Back to main
        const backToMainItem = fileDropdown.querySelector('[data-i18n="menu.back_to_main"]');
        if (backToMainItem) {
            backToMainItem.addEventListener('click', () => {
                window.location.href = HTML_FILES.INDEX;
            });
        }
        
        // Logout
        const logoutItem = fileDropdown.querySelector('[data-i18n="menu.logout"]');
        if (logoutItem) {
            logoutItem.addEventListener('click', handleLogout);
        }
        
        // Quit
        const quitItem = fileDropdown.querySelector('[data-i18n="menu.quit"]');
        if (quitItem) {
            quitItem.addEventListener('click', handleQuit);
        }
    }
    
    // Close dropdowns when clicking outside
    document.addEventListener('click', () => {
        document.querySelectorAll('.dropdown').forEach(dropdown => {
            dropdown.classList.remove('show');
        });
    });
}

function setupEventListeners() {
    // Toggle filter panel content
    const toggleFilterContentBtn = document.getElementById('toggle-filter-content-btn');
    const filterPanel = document.getElementById('filter-panel');
    const toggleArrow = toggleFilterContentBtn.querySelector('.toggle-arrow');
    
    toggleFilterContentBtn.addEventListener('click', () => {
        filterPanel.classList.toggle('hidden');
        // Change arrow direction
        toggleArrow.textContent = filterPanel.classList.contains('hidden') ? '▼' : '▲';
    });

    // Apply filter
    const applyFilterBtn = document.getElementById('apply-filter-btn');
    applyFilterBtn.addEventListener('click', applyFilters);

    // Clear filter
    const clearFilterBtn = document.getElementById('clear-filter-btn');
    clearFilterBtn.addEventListener('click', clearFilters);

    // Pagination
    const prevPageBtn = document.getElementById('prev-page-btn');
    const nextPageBtn = document.getElementById('next-page-btn');
    
    prevPageBtn.addEventListener('click', () => {
        if (currentPage > 1) {
            currentPage--;
            loadTransactions();
        }
    });
    
    nextPageBtn.addEventListener('click', () => {
        currentPage++;
        loadTransactions();
    });

    // Add transaction button
    const addTransactionBtn = document.getElementById('add-transaction-btn');
    addTransactionBtn.addEventListener('click', openTransactionModal);

    // Initialize transaction modal with common Modal class
    initializeTransactionModal(loadTransactions);

    // Setup spinner buttons for amount range filters
    setupAmountSpinners();

    // Live-clear validation errors as the user edits + character counter
    const memoInput = document.getElementById('transaction-memo');
    memoInput?.addEventListener('input', () => clearValidationError(memoInput));
    if (memoInput) attachCharCounter(memoInput, MAX_MEMO_LEN);
}

function setupAmountSpinners() {
    // Setup spinner for min amount
    const minAmountInput = document.getElementById('filter-min-amount');
    const minSpinnerContainer = minAmountInput.closest('.input-with-spinner');
    const minUpBtn = minSpinnerContainer.querySelector('.spinner-up');
    const minDownBtn = minSpinnerContainer.querySelector('.spinner-down');
    
    minUpBtn.addEventListener('click', () => {
        const currentValue = parseInt(minAmountInput.value) || 0;
        const step = 1000; // Increment by 1000
        minAmountInput.value = currentValue + step;
    });
    
    minDownBtn.addEventListener('click', () => {
        const currentValue = parseInt(minAmountInput.value) || 0;
        const step = 1000; // Decrement by 1000
        const newValue = Math.max(0, currentValue - step);
        minAmountInput.value = newValue;
    });
    
    // Setup spinner for max amount
    const maxAmountInput = document.getElementById('filter-max-amount');
    const maxSpinnerContainer = maxAmountInput.closest('.input-with-spinner');
    const maxUpBtn = maxSpinnerContainer.querySelector('.spinner-up');
    const maxDownBtn = maxSpinnerContainer.querySelector('.spinner-down');
    
    maxUpBtn.addEventListener('click', () => {
        const currentValue = parseInt(maxAmountInput.value) || 0;
        const step = 1000; // Increment by 1000
        maxAmountInput.value = currentValue + step;
    });
    
    maxDownBtn.addEventListener('click', () => {
        const currentValue = parseInt(maxAmountInput.value) || 0;
        const step = 1000; // Decrement by 1000
        const newValue = Math.max(0, currentValue - step);
        maxAmountInput.value = newValue;
    });
}

async function loadCategoriesForFilter() {
    try {
        // Hidden categories are offered too, labelled, so their past
        // transactions can still be searched; hiding only removes a
        // category from the entry pickers (scan2-M7).
        const categoryTree = await invoke('get_category_tree_all_with_lang', {
            langCode: i18n.currentLanguage
        });
        const filterLabel = (name, isDisabled) =>
            isDisabled === 1 ? `${name} ${i18n.t('common.disabled_label')}` : name;
        
        // Populate Category1 dropdown
        const category1Select = document.getElementById('filter-category1');
        if (!category1Select) {
            console.error('Category1 select element not found');
            return;
        }
        
        category1Select.innerHTML = '<option value="">' + i18n.t('common.all') + '</option>';
        
        categoryTree.forEach((cat1) => {
            const option = document.createElement('option');
            option.value = cat1.category1.category1_code;
            option.textContent = cat1.category1.category1_name_i18n;
            category1Select.appendChild(option);
        });
        
        // Handle Category1 change to populate Category2
        category1Select.addEventListener('change', () => {
            const selectedCat1 = category1Select.value;
            const category2Select = document.getElementById('filter-category2');
            const category3Select = document.getElementById('filter-category3');
            
            // Reset Category2 and Category3
            category2Select.innerHTML = '<option value="">' + i18n.t('common.all') + '</option>';
            category3Select.innerHTML = '<option value="">' + i18n.t('common.all') + '</option>';
            
            if (selectedCat1) {
                const cat1Data = categoryTree.find(c => c.category1.category1_code === selectedCat1);
                if (cat1Data && cat1Data.children) {
                    cat1Data.children.forEach(cat2 => {
                        const option = document.createElement('option');
                        option.value = cat2.category2.category2_code;
                        option.textContent = filterLabel(cat2.category2.category2_name_i18n, cat2.category2.is_disabled);
                        category2Select.appendChild(option);
                    });
                }
            }
        });
        
        // Handle Category2 change to populate Category3
        const category2Select = document.getElementById('filter-category2');
        category2Select.addEventListener('change', () => {
            const selectedCat1 = category1Select.value;
            const selectedCat2 = category2Select.value;
            const category3Select = document.getElementById('filter-category3');
            
            // Reset Category3
            category3Select.innerHTML = '<option value="">' + i18n.t('common.all') + '</option>';
            
            if (selectedCat1 && selectedCat2) {
                const cat1Data = categoryTree.find(c => c.category1.category1_code === selectedCat1);
                if (cat1Data && cat1Data.children) {
                    const cat2Data = cat1Data.children.find(c => c.category2.category2_code === selectedCat2);
                    if (cat2Data && cat2Data.children) {
                        cat2Data.children.forEach(cat3 => {
                            const option = document.createElement('option');
                            option.value = cat3.category3_code;
                            option.textContent = filterLabel(cat3.category3_name_i18n, cat3.is_disabled);
                            category3Select.appendChild(option);
                        });
                    }
                }
            }
        });
        
        console.log('[loadCategoriesForFilter] Event listeners attached successfully');
        console.log('[loadCategoriesForFilter] END - SUCCESS');
        
    } catch (error) {
        console.error('Failed to load categories:', error);
        showToast(i18n.t('error.category_load_failed') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

async function loadTransactions() {
    const token = ++loadTransactionsToken;
    try {
        const listContainer = document.getElementById('transaction-list');
        listContainer.innerHTML = '<div class="loading" data-i18n="common.loading">Loading...</div>';
        i18n.updateUI();

        const response = await invoke('get_transactions', {
            startDate: currentFilters.startDate,
            endDate: currentFilters.endDate,
            category1Code: currentFilters.category1Code,
            category2Code: currentFilters.category2Code,
            category3Code: currentFilters.category3Code,
            minAmount: currentFilters.minAmount,
            maxAmount: currentFilters.maxAmount,
            keyword: currentFilters.keyword,
            includeScheduled: currentFilters.includeScheduled,
            page: currentPage,
            perPage: perPage
        });

        if (token !== loadTransactionsToken) return; // superseded by a newer load

        console.log('Transactions loaded:', response);

        // Deleting the only row on the last page leaves currentPage past the
        // end (e.g. 3 of 2), which rendered an empty page. Move back to the
        // last existing page and load that instead (latent-audit L5).
        const lastPage = Math.max(1, response.total_pages || 1);
        if (currentPage > lastPage) {
            currentPage = lastPage;
            await loadTransactions();
            return;
        }

        renderTransactions(response.transactions);
        updatePagination(response);

    } catch (error) {
        if (token !== loadTransactionsToken) return; // superseded by a newer load
        console.error('Failed to load transactions:', error);
        const listContainer = document.getElementById('transaction-list');
        // formatApiError unwraps the { code, message, entity } object
        // shape that get_transactions returns after the ApiError migration
        // (PR2b, Devin #104 review). The prefix is now i18n (PR2c / P3 #21);
        // loadTransactions runs downstream of `await i18n.init()`, so
        // `i18n.t` is guaranteed to resolve to the translated string.
        listContainer.innerHTML = `<div class="error">${escapeHtml(i18n.t('transaction_mgmt.load_transactions_failed'))}: ${escapeHtml(formatApiError(error))}</div>`;
    }
}

function renderTransactions(transactions) {
    const listContainer = document.getElementById('transaction-list');
    
    if (!transactions || transactions.length === 0) {
        listContainer.innerHTML = '<div class="empty-state" data-i18n="transaction_mgmt.no_transactions">No transactions found</div>';
        i18n.updateUI();
        return;
    }

    listContainer.innerHTML = '';
    
    transactions.forEach(transaction => {
        const item = createTransactionItem(transaction);
        listContainer.appendChild(item);
    });
}

function createTransactionItem(transaction) {
    const item = document.createElement('div');
    item.className = 'transaction-item';

    // Scheduled transaction visual differentiation
    if (transaction.is_scheduled === 1) {
        item.classList.add('scheduled');
    }

    // Create content wrapper (for non-button content)
    const contentWrapper = document.createElement('div');
    contentWrapper.className = 'transaction-content';

    // Date (format: YYYY-MM-DD HH:MM:SS -> YYYY-MM-DD HH:MM)
    const dateDiv = document.createElement('div');
    dateDiv.className = 'transaction-date';
    const dateTime = transaction.transaction_date.substring(0, 16); // YYYY-MM-DD HH:MM
    dateDiv.textContent = dateTime;
    // Add scheduled badge after date
    if (transaction.is_scheduled === 1) {
        const badge = document.createElement('span');
        badge.className = 'scheduled-badge';
        badge.textContent = i18n.t('transaction_mgmt.scheduled_label') || 'Scheduled';
        badge.setAttribute('data-i18n', 'transaction_mgmt.scheduled_label');
        dateDiv.appendChild(badge);
    }
    // A cancelled expense and its refund: both are left out of the totals.
    if (transaction.cancel_role === 'expense' || transaction.cancel_role === 'refund') {
        const key = transaction.cancel_role === 'expense'
            ? 'transaction_mgmt.cancelled_label'
            : 'transaction_mgmt.refund_label';
        const badge = document.createElement('span');
        badge.className = transaction.cancel_role === 'expense' ? 'cancelled-badge' : 'refund-badge';
        badge.textContent = i18n.t(key);
        badge.setAttribute('data-i18n', key);
        dateDiv.appendChild(badge);
    }
    contentWrapper.appendChild(dateDiv);

    // Category (only category1)
    const categoryDiv = document.createElement('div');
    categoryDiv.className = 'transaction-category';
    categoryDiv.textContent = transaction.category1_name || transaction.category1_code;
    contentWrapper.appendChild(categoryDiv);
    
    // Accounts (FROM -> TO) - Display account names, fallback to codes if names not available.
    // The NONE account is stored as 指定なし, so it gets the localized label
    // like the form's NONE option (latent-scan2 M8).
    const accountDiv = document.createElement('div');
    accountDiv.className = 'transaction-account';
    // A row saved before the account check (#238) can lack the account its
    // category needs; it counts as an expense or income on no account
    // balance. Mark that side and say how to fix it.
    const missingAccounts = missingRequiredAccounts(
        transaction.category1_code, transaction.from_account_code, transaction.to_account_code);
    const accountSide = (code, name, missing) => {
        const span = document.createElement('span');
        span.className = 'account-side';
        if (missing) {
            span.classList.add('account-missing');
            const icon = document.createElement('span');
            icon.setAttribute('aria-hidden', 'true');
            icon.textContent = '⚠ ';
            const label = document.createElement('span');
            label.setAttribute('data-i18n', 'transaction_mgmt.account_missing_label');
            label.textContent = i18n.t('transaction_mgmt.account_missing_label');
            span.append(icon, label);
        } else {
            span.textContent = code === 'NONE' ? i18n.t('common.unspecified') : (name || code);
        }
        return span;
    };
    accountDiv.appendChild(accountSide(
        transaction.from_account_code, transaction.from_account_name, missingAccounts.from));
    accountDiv.appendChild(document.createTextNode(' → '));
    accountDiv.appendChild(accountSide(
        transaction.to_account_code, transaction.to_account_name, missingAccounts.to));
    if (missingAccounts.from || missingAccounts.to) {
        const hint = document.createElement('div');
        hint.className = 'account-missing-hint';
        hint.setAttribute('data-i18n', 'transaction_mgmt.account_missing_hint');
        hint.textContent = i18n.t('transaction_mgmt.account_missing_hint');
        accountDiv.appendChild(hint);
    }
    contentWrapper.appendChild(accountDiv);
    
    // Amount
    const amountDiv = document.createElement('div');
    amountDiv.className = `transaction-amount ${transaction.category1_code.toLowerCase()}`;
    amountDiv.textContent = formatAmount(transaction.total_amount);
    contentWrapper.appendChild(amountDiv);
    
    // Description (摘要): the item name of the first detail, so a row can be
    // told apart without opening it. " etc." says there are more details.
    // A transaction without details falls back to its memo.
    // Up to 20 characters; the full text shows on hover.
    const memoDiv = document.createElement('div');
    memoDiv.className = 'transaction-memo';
    const summary = transactionSummary(transaction);
    if (summary) {
        memoDiv.title = summary.full;
        memoDiv.textContent = summary.text;
    } else {
        memoDiv.textContent = '-';
    }
    contentWrapper.appendChild(memoDiv);
    
    item.appendChild(contentWrapper);
    
    // Actions
    const actionsDiv = document.createElement('div');
    actionsDiv.className = 'transaction-actions';
    
    // Confirm button for scheduled transactions
    if (transaction.is_scheduled === 1) {
        const confirmBtn = document.createElement('button');
        // `btn` (menu.css) gives the bold label and white-space: nowrap like
        // Edit / Delete; without it the 7em actions column squeezed the label
        // into one character per line.
        confirmBtn.className = 'btn btn-confirm';
        confirmBtn.textContent = i18n.t('transaction_mgmt.confirm_btn') || 'Confirm';
        confirmBtn.setAttribute('data-i18n', 'transaction_mgmt.confirm_btn');
        confirmBtn.addEventListener('click', () => confirmScheduledTransaction(transaction.transaction_id));
        actionsDiv.appendChild(confirmBtn);
    }

    const editBtn = document.createElement('button');
    editBtn.className = 'btn btn-secondary';
    editBtn.textContent = i18n.t('common.edit');
    editBtn.setAttribute('data-i18n', 'common.edit');
    editBtn.addEventListener('click', () => editTransaction(transaction.transaction_id));
    actionsDiv.appendChild(editBtn);
    
    const deleteBtn = document.createElement('button');
    deleteBtn.className = 'btn btn-danger';
    deleteBtn.textContent = i18n.t('common.delete');
    deleteBtn.setAttribute('data-i18n', 'common.delete');
    deleteBtn.addEventListener('click', () => deleteTransaction(transaction.transaction_id, transaction.cancel_role));
    actionsDiv.appendChild(deleteBtn);
    
    item.appendChild(actionsDiv);
    
    return item;
}

/**
 * The list row's description: the first detail's item name, followed by
 * " etc." when the transaction has more than one detail; the memo when it
 * has no details. Returns { text, full } (text cut to SUMMARY_MAX_CHARS
 * characters) or null when there is nothing to show.
 */
function transactionSummary(transaction) {
    const base = transaction.first_item_name || transaction.memo_text || '';
    if (!base) return null;
    const chars = [...base];
    const cut = chars.length > SUMMARY_MAX_CHARS
        ? chars.slice(0, SUMMARY_MAX_CHARS).join('') + '...'
        : base;
    const more = transaction.first_item_name && transaction.detail_count > 1
        ? ' ' + i18n.t('transaction_mgmt.summary_etc')
        : '';
    return { text: cut + more, full: base + more };
}

function getCategoryLabel(category1Code) {
    const labels = {
        'EXPENSE': '支出 / Expense',
        'INCOME': '収入 / Income',
        'TRANSFER': '振替 / Transfer'
    };
    return labels[category1Code] || category1Code;
}

function formatAmount(amount) {
    return '¥' + amount.toLocaleString('ja-JP');
}

function updatePagination(response) {
    document.getElementById('total-count').textContent = response.total_count;
    document.getElementById('current-page').textContent = response.page;
    document.getElementById('total-pages').textContent = response.total_pages;
    
    const prevBtn = document.getElementById('prev-page-btn');
    const nextBtn = document.getElementById('next-page-btn');
    
    prevBtn.disabled = response.page <= 1;
    nextBtn.disabled = response.page >= response.total_pages;
}

async function applyFilters() {
    currentFilters.startDate = document.getElementById('filter-start-date').value || null;
    currentFilters.endDate = document.getElementById('filter-end-date').value || null;
    currentFilters.category1Code = document.getElementById('filter-category1').value || null;
    currentFilters.category2Code = document.getElementById('filter-category2').value || null;
    currentFilters.category3Code = document.getElementById('filter-category3').value || null;
    
    const minAmountInput = document.getElementById('filter-min-amount').value;
    const maxAmountInput = document.getElementById('filter-max-amount').value;
    
    currentFilters.minAmount = minAmountInput ? parseInt(minAmountInput) : null;
    currentFilters.maxAmount = maxAmountInput ? parseInt(maxAmountInput) : null;
    currentFilters.keyword = document.getElementById('filter-keyword').value || null;
    currentFilters.includeScheduled = document.getElementById('filter-include-scheduled').checked;

    currentPage = 1; // Reset to first page
    
    // Close filter panel
    const filterPanel = document.getElementById('filter-panel');
    filterPanel.classList.add('hidden');
    
    await loadTransactions();
}

async function clearFilters() {
    document.getElementById('filter-start-date').value = '';
    document.getElementById('filter-end-date').value = '';
    document.getElementById('filter-category1').value = '';
    document.getElementById('filter-category2').value = '';
    document.getElementById('filter-category3').value = '';
    document.getElementById('filter-min-amount').value = '';
    document.getElementById('filter-max-amount').value = '';
    document.getElementById('filter-keyword').value = '';
    document.getElementById('filter-include-scheduled').checked = false;

    currentFilters = {
        startDate: null,
        endDate: null,
        category1Code: null,
        category2Code: null,
        category3Code: null,
        minAmount: null,
        maxAmount: null,
        keyword: null,
        includeScheduled: false
    };
    
    currentPage = 1;
    await loadTransactions();
}

async function editTransaction(transactionId) {
    await openTransactionModal(transactionId);
}

async function confirmScheduledTransaction(transactionId) {
    const confirmMessage = i18n.t('transaction_mgmt.confirm_scheduled') || 'Mark this scheduled transaction as actual?';
    const confirmed = await confirmDialog({
        message: confirmMessage,
        confirmLabel: i18n.t('transaction_mgmt.confirm_btn'),
    });
    if (!confirmed) return;
    try {
        await invoke('confirm_scheduled_transaction', { transactionId });
        await loadTransactions();
    } catch (error) {
        console.error('Failed to confirm scheduled transaction:', error);
        if (error && typeof error === 'object'
            && error.code === API_ERROR_CODES.ACCOUNT_REQUIRED) {
            showToast(i18n.t('transaction_mgmt.account_required'), { variant: 'error' });
            return;
        }
        showToast(i18n.t('transaction_mgmt.confirm_error') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

async function deleteTransaction(transactionId, cancelRole = null) {
    // Deleting a cancelled expense takes its refund with it; deleting a
    // refund undoes the cancellation. Say so before either happens.
    const confirmKey = cancelRole === 'expense'
        ? 'transaction_mgmt.delete_cancelled_confirm'
        : cancelRole === 'refund'
            ? 'transaction_mgmt.delete_refund_confirm'
            : 'transaction_mgmt.delete_confirm';
    const confirmMessage = i18n.t(confirmKey);
    
    const confirmed = await confirmDialog({
        message: confirmMessage,
        confirmLabel: i18n.t('common.delete'),
        danger: true,
    });
    if (!confirmed) {
        return;
    }
    
    try {
        await invoke('delete_transaction', {
            transactionId: transactionId
        });
        
        // Reload transactions
        await loadTransactions();
        
    } catch (error) {
        console.error('Failed to delete transaction:', error);
        showToast(i18n.t('transaction_mgmt.delete_error') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

// ============================================================================
// Transaction Modal Functions
// ============================================================================

let editingTransactionId = null;
// The edit modal's fields as loaded (JSON of collectModalFields()), or null
// in add mode (scan2-T6).
let loadedModalFields = null;
let categories = [];
let accounts = [];
// Disabled shops by id: not offered for new entries, but a transaction that
// already names one must still show it when edited (latent-audit M7).
let disabledShopsById = new Map();
// Same for disabled accounts, by account code.
let disabledAccountsByCode = new Map();
let transactionModal = null;
let saveBeforeDetailsModal = null;
let cancellationModal = null;
// The header of the transaction being edited, as loaded (cancellation).
let loadedTransaction = null;

// reloadTransactions: called after a save or cancellation changes the list.
function initializeTransactionModal(reloadTransactions) {
    const category1Select = document.getElementById('category1');
    
    // Initialize Modal instance
    transactionModal = new Modal('transaction-modal', {
        formId: 'transaction-form',
        closeButtonId: 'close-transaction-modal',
        cancelButtonId: 'cancel-transaction-btn',
        onOpen: async (mode, data) => {
            // Set modal title
            const modalTitle = document.getElementById('transaction-modal-title');
            if (mode === 'edit' && data.transactionId) {
                modalTitle.textContent = i18n.t('transaction_mgmt.edit_transaction');
                editingTransactionId = data.transactionId;
            } else {
                modalTitle.textContent = i18n.t('transaction_mgmt.add_transaction');
                editingTransactionId = null;
            }
            
            // Load master data
            await loadCategoriesForModal();
            await loadAccountsForModal();
            await loadShopsForModal();

            // Reset form
            const form = document.getElementById('transaction-form');
            form.reset();
            // form.reset() leaves the account fields as the last category
            // set them; show both, as on the first open. An edit hides the
            // unused one again in loadTransactionData.
            document.getElementById('from-account-group').style.display = '';
            document.getElementById('to-account-group').style.display = '';
            loadedTransaction = null;
            applyCancellationState(null);

            // Set current date/time (round to hour, minutes=00, seconds=00)
            const now = new Date();
            now.setMinutes(0);
            now.setSeconds(0);
            now.setMilliseconds(0);
            // Format: YYYY-MM-DDTHH:mm (datetime-local format)
            const dateTimeStr = now.getFullYear() + '-' 
                + String(now.getMonth() + 1).padStart(2, '0') + '-'
                + String(now.getDate()).padStart(2, '0') + 'T'
                + String(now.getHours()).padStart(2, '0') + ':00';
            document.getElementById('transaction-date').value = dateTimeStr;
            
            // Reset detail count for new transaction
            const countElement = document.getElementById('detail-count-info');
            if (countElement && mode === 'add') {
                const itemsLabel = countElement.querySelector('[data-i18n="transaction_mgmt.detail_items"]');
                countElement.textContent = '0 ';
                if (itemsLabel) {
                    countElement.appendChild(itemsLabel);
                }
            }
            
            // If editing, load transaction data
            if (mode === 'edit' && data.transactionId && typeof data.transactionId === 'number') {
                await loadTransactionData(data.transactionId);
            }

            // Clear validation error and refresh char counter after
            // programmatic value changes (form.reset() / loadTransactionData
            // do not fire 'input').
            const memoInput = document.getElementById('transaction-memo');
            clearValidationError(memoInput);
            memoInput?.dispatchEvent(new Event('input'));
            clearValidationError(document.getElementById('from-account'));
            clearValidationError(document.getElementById('to-account'));

            // The saved values, to tell whether the header was changed
            // before "Manage details" (scan2-T6). A restored draft is
            // applied after this, so its values count as changes.
            loadedModalFields = mode === 'edit' ? JSON.stringify(collectModalFields()) : null;
        },
        onSave: async (formData) => {
            await handleTransactionSubmit(new Event('submit'), reloadTransactions);
        },
        onClose: () => {
            editingTransactionId = null;
            loadedTransaction = null;
        }
    });

    // Category1 change handler - control account field visibility
    category1Select.addEventListener('change', handleCategory1Change);

    // Real-time recalculation of TOTAL_AMOUNT when the tax rounding mode or
    // tax-included flag is changed on an existing transaction. Lets the user
    // see what the header total would be under the new setting before they
    // hit Save (after which the same applyHeaderRecalculationPrompt fires
    // in case the cached value disagreed with the newly-saved one). For new
    // transactions there are no details to base the calculation on yet, so
    // the listener is a no-op until editingTransactionId is set.
    const handleTaxSettingChange = async () => {
        if (!editingTransactionId) return;
        // A cancelled expense keeps its total (the refund is the whole
        // amount); only the tax settings themselves change.
        if (loadedTransaction?.cancel_role) return;
        try {
            const details = await invoke('get_transaction_details', {
                transactionId: editingTransactionId
            });
            if (!details || details.length === 0) return;
            const rounding = parseInt(document.getElementById('tax-rounding').value, 10);
            const included = parseInt(document.getElementById('tax-included-type').value, 10);
            const recommended = calculateRecommendedTotal(details, rounding, included);
            document.getElementById('total-amount').value = recommended;
        } catch (error) {
            console.error('Failed to recompute total preview:', error);
        }
    };
    document.getElementById('tax-rounding').addEventListener('change', handleTaxSettingChange);
    document.getElementById('tax-included-type').addEventListener('change', handleTaxSettingChange);

    // Manage shops button handler
    const manageShopsBtn = document.getElementById('manage-shops-btn');
    if (manageShopsBtn) {
        manageShopsBtn.addEventListener('click', async () => {
            // Save modal state before navigation
            await saveModalState();
            // Set caller screen in session
            await setSessionSourceScreen(SOURCE_SCREEN_TRANSACTION_MGMT);
            window.location.href = HTML_FILES.SHOP_MANAGEMENT;
        });
    }

    // Manage details button handler
    const manageDetailsBtn = document.getElementById('manage-details-btn');
    if (manageDetailsBtn) {
        manageDetailsBtn.addEventListener('click', () => {
            if (!editingTransactionId) {
                // New transaction - need to save first
                showToast(i18n.t('transaction_mgmt.save_before_details'), { variant: 'warning' });
                return;
            }
            // Leaving used to drop unsaved header edits, and the detail
            // screen then worked against the old date and total (scan2-T6).
            if (JSON.stringify(collectModalFields()) !== loadedModalFields) {
                saveBeforeDetailsModal.open('confirm', { transactionId: editingTransactionId });
                return;
            }
            openDetailScreen(editingTransactionId);
        });
    }

    initializeSaveBeforeDetailsModal(reloadTransactions);
    initializeCancellationModal(reloadTransactions);
}

function openDetailScreen(transactionId) {
    window.location.href = `${HTML_FILES.TRANSACTION_DETAIL_MANAGEMENT}?transaction_id=${transactionId}`;
}

// "Save the header changes before Manage details?" (scan2-T6). An in-app
// modal, not confirm(): native dialogs break the flow under Tauri +
// WebKitGTK. Its Save button runs the normal header save; the Modal's own
// guard and loading state keep it from being sent twice, and the
// transaction modal behind it cannot be clicked meanwhile.
function initializeSaveBeforeDetailsModal(reloadTransactions) {
    if (!document.getElementById('save-before-details-modal')) return;
    saveBeforeDetailsModal = new Modal('save-before-details-modal', {
        closeButtonId: 'close-save-before-details',
        cancelButtonId: 'cancel-save-before-details',
        saveButtonId: 'confirm-save-before-details',
        // Both modals listen for Escape on document; handled below so one
        // press closes only this dialog, not the edit modal behind it.
        closeOnEscape: false,
        onSave: async (data) => {
            try {
                await handleTransactionSubmit(new Event('submit'), reloadTransactions);
            } catch {
                // The save already showed why. This dialog closes and the
                // edit modal stays open with the typed values.
                return;
            }
            openDetailScreen(data.transactionId);
        }
    });
    document.addEventListener('keydown', (e) => {
        const dialog = document.getElementById('save-before-details-modal');
        if (e.key === 'Escape' && !dialog.classList.contains('hidden')) {
            e.stopPropagation();
            saveBeforeDetailsModal.close();
        }
    }, true);
}

// ============================================================================
// Transaction cancellation (a whole expense + the refund the app creates)
// ============================================================================

/**
 * Whether the loaded transaction can be cancelled: an actual expense paid
 * from an account and not cancelled yet. Mirrors the backend check, which
 * has the last word.
 */
function canRegisterCancellation(transaction) {
    return Boolean(transaction)
        && transaction.category1_code === 'EXPENSE'
        && transaction.is_scheduled !== 1
        && transaction.from_account_code !== 'NONE'
        && !transaction.cancel_role;
}

/**
 * Show the edit window's cancellation note or button for `transaction`
 * (null: add mode), and lock the fields a cancelled pair cannot change.
 */
function applyCancellationState(transaction) {
    const section = document.getElementById('cancellation-section');
    if (!section) return;
    const status = document.getElementById('cancellation-status');
    const button = document.getElementById('register-cancellation-btn');
    const role = transaction?.cancel_role || null;

    if (role === 'expense' || role === 'refund') {
        const key = role === 'expense'
            ? 'transaction_mgmt.cancelled_status'
            : 'transaction_mgmt.refund_status';
        const date = String(transaction.cancel_partner_date || '').substring(0, 16);
        status.textContent = i18n.t(key, { date });
        status.style.display = '';
    } else {
        status.textContent = '';
        status.style.display = 'none';
    }
    button.style.display = canRegisterCancellation(transaction) ? '' : 'none';
    section.style.display = (role || canRegisterCancellation(transaction)) ? '' : 'none';

    for (const id of CANCELLATION_LOCKED_FIELDS) {
        const field = document.getElementById(id);
        if (field) field.disabled = Boolean(role);
    }
}

/**
 * The refund date the cancellation dialog starts with: now, to the minute,
 * but never before the expense (the backend refuses a refund dated before
 * it). Both are datetime-local strings (YYYY-MM-DDTHH:mm), which compare in
 * date order.
 */
function defaultRefundDateTimeLocal(expenseDate) {
    const now = new Date();
    const nowLocal = now.getFullYear() + '-'
        + String(now.getMonth() + 1).padStart(2, '0') + '-'
        + String(now.getDate()).padStart(2, '0') + 'T'
        + String(now.getHours()).padStart(2, '0') + ':'
        + String(now.getMinutes()).padStart(2, '0');
    const expenseLocal = String(expenseDate || '').replace(' ', 'T').substring(0, 16);
    return expenseLocal > nowLocal ? expenseLocal : nowLocal;
}

function initializeCancellationModal(reloadTransactions) {
    if (!document.getElementById('cancellation-modal')) return;
    cancellationModal = new Modal('cancellation-modal', {
        formId: 'cancellation-form',
        closeButtonId: 'close-cancellation-modal',
        cancelButtonId: 'cancel-cancellation-btn',
        // Handled below so one Escape closes only this dialog.
        closeOnEscape: false,
        onOpen: () => {
            document.getElementById('cancellation-refund-date').value =
                defaultRefundDateTimeLocal(loadedTransaction?.transaction_date);
        },
        onSave: async (data) => {
            await registerCancellation(data.transactionId, reloadTransactions);
        }
    });
    document.addEventListener('keydown', (e) => {
        const dialog = document.getElementById('cancellation-modal');
        if (e.key === 'Escape' && !dialog.classList.contains('hidden')) {
            e.stopPropagation();
            cancellationModal.close();
        }
    }, true);

    document.getElementById('register-cancellation-btn')?.addEventListener('click', () => {
        if (!editingTransactionId) return;
        // The cancellation is made from the saved expense; unsaved edits in
        // the window would be lost when it reloads.
        if (loadedModalFields !== null
            && JSON.stringify(collectModalFields()) !== loadedModalFields) {
            showToast(i18n.t('transaction_mgmt.cancel_save_first'), { variant: 'error' });
            return;
        }
        cancellationModal.open('add', { transactionId: editingTransactionId });
    });
}

async function registerCancellation(transactionId, reloadTransactions) {
    const refundInput = document.getElementById('cancellation-refund-date').value;
    // datetime-local (YYYY-MM-DDTHH:mm) → the stored form, as the save does.
    const refundDate = refundInput.replace('T', ' ') + ':00';
    try {
        await invoke('cancel_transaction', { transactionId, refundDate });
    } catch (error) {
        console.error('Failed to register the cancellation:', error);
        const code = error && typeof error === 'object' ? error.code : null;
        if (code === API_ERROR_CODES.CANCELLATION_NOT_ALLOWED) {
            showToast(i18n.t('transaction_mgmt.cancellation_not_allowed'), { variant: 'error' });
        } else if (code === API_ERROR_CODES.CANCELLATION_DATE_BEFORE_EXPENSE) {
            showToast(i18n.t('transaction_mgmt.cancellation_date_before_expense'), { variant: 'error' });
        } else {
            showToast(i18n.t('transaction_mgmt.cancel_failed') + ': ' + formatApiError(error), { variant: 'error' });
        }
        throw error;
    }
    showToast(i18n.t('transaction_mgmt.cancel_success'), { variant: 'success' });
    transactionModal.close();
    await reloadTransactions();
}

async function openTransactionModal(transactionId = null) {
    // Handle event object case (when called from button click)
    if (transactionId && typeof transactionId === 'object') {
        transactionId = null;
    }
    
    // Wait for onOpen (master lists, form reset, default date, and for an
    // edit the saved values) so a caller that fills the form in afterwards —
    // restoreModalState — is not overwritten by it (latent-audit L6).
    if (transactionId) {
        await transactionModal.open('edit', { transactionId });
    } else {
        await transactionModal.open('add', {});
    }
}

async function loadCategoriesForModal() {
    try {
        const categoryTree = await invoke('get_category_tree_with_lang', {
            langCode: i18n.currentLanguage
        });
        
        console.log('Category tree received:', categoryTree);
        
        categories = categoryTree;
        
        // Populate category1 dropdown (keep the default option with data-i18n)
        const category1Select = document.getElementById('category1');
        // Clear only the dynamically added options (keep first option)
        while (category1Select.options.length > 1) {
            category1Select.remove(1);
        }
        
        categoryTree.forEach(cat1 => {
            console.log('Category1:', cat1);
            const option = document.createElement('option');
            option.value = cat1.category1.category1_code;
            option.textContent = cat1.category1.category1_name_i18n;
            category1Select.appendChild(option);
        });
        
    } catch (error) {
        console.error('Failed to load categories:', error);
        showToast(i18n.t('error.category_load_failed') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

async function loadAccountsForModal() {
    try {
        const loaded = await invoke('get_accounts', { includeDisabled: true });
        // Disabled accounts are only added on demand by selectAccount()
        disabledAccountsByCode = new Map(
            loaded.filter(a => a.is_disabled === 1).map(a => [a.account_code, a])
        );
        accounts = loaded.filter(a => a.is_disabled !== 1);
        
        // Populate account dropdowns
        const fromAccountSelect = document.getElementById('from-account');
        const toAccountSelect = document.getElementById('to-account');
        
        // Clear ALL existing options first
        fromAccountSelect.innerHTML = '';
        toAccountSelect.innerHTML = '';
        
        // Add "NONE" option first
        const unspecifiedText = i18n.t('common.unspecified');
        
        const fromNoneOption = document.createElement('option');
        fromNoneOption.value = 'NONE';
        fromNoneOption.textContent = unspecifiedText;
        fromAccountSelect.appendChild(fromNoneOption);
        
        const toNoneOption = document.createElement('option');
        toNoneOption.value = 'NONE';
        toNoneOption.textContent = unspecifiedText;
        toAccountSelect.appendChild(toNoneOption);
        
        // Add actual accounts
        accounts.forEach(account => {
            if (account.account_code !== 'NONE') {
                const fromOption = document.createElement('option');
                fromOption.value = account.account_code;
                fromOption.textContent = account.account_name;
                fromAccountSelect.appendChild(fromOption);
                
                const toOption = document.createElement('option');
                toOption.value = account.account_code;
                toOption.textContent = account.account_name;
                toAccountSelect.appendChild(toOption);
            }
        });
        
    } catch (error) {
        console.error('Failed to load accounts:', error);
        showToast(i18n.t('error.load_accounts_failed') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

async function loadShopsForModal() {
    try {
        const shops = await invoke('get_shops', { includeDisabled: true });

        // Populate shop dropdown
        const shopSelect = document.getElementById('shop');

        // Clear ALL existing options first
        shopSelect.innerHTML = '';

        // Add "Unspecified" option first
        const unspecifiedText = i18n.t('common.unspecified');
        const noneOption = document.createElement('option');
        noneOption.value = '';
        noneOption.textContent = unspecifiedText;
        shopSelect.appendChild(noneOption);

        // Add actual shops; disabled ones are only added on demand by selectShop()
        disabledShopsById = new Map();
        shops.forEach(shop => {
            if (shop.is_disabled === 1) {
                disabledShopsById.set(String(shop.shop_id), shop);
                return;
            }
            const option = document.createElement('option');
            option.value = shop.shop_id;
            option.textContent = shop.shop_name;
            shopSelect.appendChild(option);
        });

    } catch (error) {
        console.error('Failed to load shops:', error);
        showToast(i18n.t('error.load_shops_failed') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

// Select an account in the from / to select. Like selectShop(), a disabled
// account gets an option only when an existing transaction that names it is
// shown, so editing that transaction keeps the account instead of dropping
// it; a new transaction (allowDisabled: false) falls back to "Unspecified".
function selectAccount(selectId, accountCode, { allowDisabled = true } = {}) {
    const select = document.getElementById(selectId);
    const value = accountCode || 'NONE';
    const hasOption = Array.from(select.options).some(o => o.value === value);
    if (!hasOption) {
        const disabledAccount = allowDisabled ? disabledAccountsByCode.get(value) : undefined;
        if (!disabledAccount) {
            select.value = 'NONE';
            return;
        }
        const option = document.createElement('option');
        option.value = value;
        option.textContent = `${disabledAccount.account_name} ${i18n.t('common.disabled_label')}`;
        select.appendChild(option);
    }
    select.value = value;
}

// Select a shop in the transaction form. A disabled shop has no option until
// an existing transaction that names it is shown; without one, the select
// would fall back to "Unspecified" and saving would silently drop the shop.
// A new transaction (allowDisabled: false) is never given a disabled shop,
// even when restoring a draft picked before the shop was disabled.
function selectShop(shopId, { allowDisabled = true } = {}) {
    const shopSelect = document.getElementById('shop');
    const value = shopId ? String(shopId) : '';
    const hasOption = Array.from(shopSelect.options).some(o => o.value === value);
    if (value && !hasOption) {
        const disabledShop = allowDisabled ? disabledShopsById.get(value) : undefined;
        if (!disabledShop) {
            shopSelect.value = '';
            return;
        }
        const option = document.createElement('option');
        option.value = value;
        option.textContent = `${disabledShop.shop_name} ${i18n.t('common.disabled_label')}`;
        shopSelect.appendChild(option);
    }
    shopSelect.value = value;
}

function handleCategory1Change(event) {
    const category1Code = event.target.value;
    const fromAccountGroup = document.getElementById('from-account-group');
    const toAccountGroup = document.getElementById('to-account-group');
    
    if (!category1Code) {
        // No category selected - hide both
        fromAccountGroup.style.display = 'none';
        toAccountGroup.style.display = 'none';
        // Reset both to NONE when hidden
        const fromAccountSelect = document.getElementById('from-account');
        const toAccountSelect = document.getElementById('to-account');
        if (fromAccountSelect) {
            fromAccountSelect.value = 'NONE';
        }
        if (toAccountSelect) {
            toAccountSelect.value = 'NONE';
        }
        return;
    }
    
    // Control visibility based on category1_code
    // Assuming: EXPENSE = show FROM, INCOME = show TO, TRANSFER = show both
    const category1 = categories.find(c => c.category1.category1_code === category1Code);
    
    if (!category1) {
        fromAccountGroup.style.display = 'none';
        toAccountGroup.style.display = 'none';
        // Reset both to NONE when hidden
        const fromAccountSelect = document.getElementById('from-account');
        const toAccountSelect = document.getElementById('to-account');
        if (fromAccountSelect) {
            fromAccountSelect.value = 'NONE';
        }
        if (toAccountSelect) {
            toAccountSelect.value = 'NONE';
        }
        return;
    }
    
    // Simple logic for now - adjust based on actual category codes
    const categoryName = category1.category1.category1_name_i18n.toLowerCase();
    const fromAccountSelect = document.getElementById('from-account');
    const toAccountSelect = document.getElementById('to-account');
    
    if (categoryName.includes('支出') || categoryName.includes('expense')) {
        fromAccountGroup.style.display = 'block';
        toAccountGroup.style.display = 'none';
        // Reset TO_ACCOUNT to NONE when hidden
        if (toAccountSelect) {
            toAccountSelect.value = 'NONE';
        }
    } else if (categoryName.includes('収入') || categoryName.includes('income')) {
        fromAccountGroup.style.display = 'none';
        toAccountGroup.style.display = 'block';
        // Reset FROM_ACCOUNT to NONE when hidden
        if (fromAccountSelect) {
            fromAccountSelect.value = 'NONE';
        }
    } else if (categoryName.includes('振替') || categoryName.includes('transfer')) {
        fromAccountGroup.style.display = 'block';
        toAccountGroup.style.display = 'block';
        // Both are visible, no reset needed
    } else {
        // Default: show both
        fromAccountGroup.style.display = 'block';
        toAccountGroup.style.display = 'block';
    }
    
    // Populate category2 dropdown (if exists in modal)
    const category2Select = document.getElementById('category2');
    if (category2Select) {
        category2Select.innerHTML = '<option value="">' + escapeHtml(i18n.t('common.select')) + '</option>';
        
        if (category1.children && category1.children.length > 0) {
            category1.children.forEach(cat2 => {
                const option = document.createElement('option');
                option.value = cat2.category2.category2_code;
                option.textContent = cat2.category2.category2_name_i18n;
                category2Select.appendChild(option);
            });
        }
    }
}

async function handleTransactionSubmit(event, reloadTransactions) {
    event.preventDefault();

    const transactionDateInput = document.getElementById('transaction-date').value;
    const shopIdValue = document.getElementById('shop').value;
    const shopId = shopIdValue ? parseInt(shopIdValue) : null;
    const category1Code = document.getElementById('category1').value;
    const fromAccountCode = document.getElementById('from-account').value;
    const toAccountCode = document.getElementById('to-account').value;
    // Fable-5 review #10 — `total-amount` was read with
    // `parseInt(...)` (no `|| 0` even), which silently truncated
    // decimals and locale-comma inputs. `parseAmountStrict` returns
    // null on any non-integer shape so the user sees the rejection
    // before the invoke lands. `tax-rounding` / `tax-included-type`
    // stay on `parseInt` — they are `<select>` elements whose
    // options are hard-coded integer strings, unreachable by user
    // typing.
    const totalAmountInput = document.getElementById('total-amount');
    const totalAmount = parseAmountStrict(totalAmountInput.value);
    const taxRoundingValue = parseInt(document.getElementById('tax-rounding').value);
    const taxIncludedTypeValue = parseInt(document.getElementById('tax-included-type').value);
    const memoInput = document.getElementById('transaction-memo');
    const memoRaw = memoInput.value.trim();
    const memoText = memoRaw || null;
    const isScheduled = document.getElementById('is-scheduled').checked ? 1 : 0;

    // Validation — max memo length (mirrors Rust defense in src/services/transaction.rs)
    clearValidationError(memoInput);
    clearValidationError(totalAmountInput);
    // Validation — required date. A blank datetime-local used to be sent as
    // ':00' and surfaced the backend's raw English format error
    // (latent-audit L8). Throw like the memo check so the modal stays open.
    const transactionDateEl = document.getElementById('transaction-date');
    clearValidationError(transactionDateEl);
    if (!transactionDateInput) {
        showValidationError(transactionDateEl, i18n.t('validation.required'));
        throw new Error('Validation error: transaction date required');
    }
    if (memoRaw && [...memoRaw].length > MAX_MEMO_LEN) {
        showMaxLengthError(memoInput, i18n.t('transaction_mgmt.memo'), MAX_MEMO_LEN);
        throw new Error('Validation error: memo too long');
    }
    // Every rejected save throws so Modal keeps the form open; a resolved
    // onSave counts as success and closes it, wiping the input
    // (latent-scan2 T5). Modal's submit / save handlers catch the error.
    if (totalAmount === null) {
        showValidationError(totalAmountInput, i18n.t('common.error_amount_not_integer'));
        throw new Error('Validation error: total amount is not an integer');
    }

    // Fable-5 review #20 — TRANSFER with FROM == TO nets to zero but
    // the dashboard `ACCOUNT_BALANCES_AS_OF` CASE used to credit only
    // the TO side, inflating the account balance. The backend rejects
    // this outright (returning `ApiError { code: transfer_same_account }`);
    // catch it here first so the user sees a specific toast instead
    // of even reaching the invoke. It throws like the other checks so
    // the form stays open (latent-scan2 T5); the only caller is Modal's
    // onSave, whose handlers catch it.
    // The account the category needs must be chosen (EXPENSE: From,
    // INCOME: To, TRANSFER: both); "Unspecified" would count the amount on
    // no account. The backend refuses it too (account_required).
    const fromAccountEl = document.getElementById('from-account');
    const toAccountEl = document.getElementById('to-account');
    clearValidationError(fromAccountEl);
    clearValidationError(toAccountEl);
    const missingAccounts = missingRequiredAccounts(category1Code, fromAccountCode, toAccountCode);
    if (missingAccounts.from) {
        showValidationError(fromAccountEl, i18n.t('transaction_mgmt.from_account_required'));
    }
    if (missingAccounts.to) {
        showValidationError(toAccountEl, i18n.t('transaction_mgmt.to_account_required'));
    }
    if (missingAccounts.from || missingAccounts.to) {
        throw new Error('Validation error: account required');
    }

    if (category1Code === 'TRANSFER' && fromAccountCode === toAccountCode) {
        showToast(i18n.t('transaction_mgmt.transfer_same_account'), { variant: 'error' });
        throw new Error('Validation error: transfer between the same account');
    }

    // Convert datetime-local format (YYYY-MM-DDTHH:mm) to SQLite DATETIME format (YYYY-MM-DD HH:MM:SS)
    const transactionDate = transactionDateInput.replace('T', ' ') + ':00';

    // Tax rounding value is already an integer (0, 1, or 2) from the select element
    const taxRoundingType = taxRoundingValue;
    const taxIncludedType = taxIncludedTypeValue;

    console.log('=== Transaction Data ===');
    console.log('shopId:', shopId);
    console.log('category1Code:', category1Code);
    console.log('fromAccountCode:', fromAccountCode);
    console.log('toAccountCode:', toAccountCode);
    console.log('transactionDate:', transactionDate);
    console.log('totalAmount:', totalAmount);
    console.log('taxRoundingType:', taxRoundingType);
    console.log('taxIncludedType:', taxIncludedType);
    console.log('memo:', memoText);
    
    try {
        if (editingTransactionId) {
            // Update existing transaction
            await invoke('update_transaction_header', {
                transactionId: editingTransactionId,
                shopId,
                category1Code,
                fromAccountCode,
                toAccountCode,
                transactionDate,
                totalAmount,
                taxRoundingType,
                taxIncludedType,
                memo: memoText,
                isScheduled: isScheduled
            });

            // After saving, the user might have changed the rounding type, the
            // tax-included type, or even the total itself. Any of those can put
            // the header out of sync with the details. Re-run the same prompt
            // the detail-edit flow uses; the user gets to confirm before we
            // overwrite the value they just typed.
            await applyHeaderRecalculationPrompt(editingTransactionId, totalAmount);
        } else {
            // Create new transaction
            await invoke('save_transaction_header', {
                shopId,
                category1Code,
                fromAccountCode,
                toAccountCode,
                transactionDate,
                totalAmount,
                taxRoundingType,
                taxIncludedType,
                memo: memoText,
                isScheduled: isScheduled
            });
        }
        
        // Close modal and reload list
        transactionModal.close();
        await reloadTransactions();
        
    } catch (error) {
        console.error('Failed to save transaction:', error);

        // Fable-5 #20 — the backend also enforces the FROM != TO
        // guard for TRANSFER (frontend catches it first, but a
        // caller that bypasses the frontend still lands here).
        // Route the typed `transfer_same_account` code to the same
        // localised toast the frontend guard uses so a ja-JP user
        // never sees the English fallback message.
        if (error && typeof error === 'object'
            && error.code === API_ERROR_CODES.TRANSFER_SAME_ACCOUNT) {
            showToast(i18n.t('transaction_mgmt.transfer_same_account'), { variant: 'error' });
            throw error;
        }

        if (error && typeof error === 'object'
            && error.code === API_ERROR_CODES.ACCOUNT_REQUIRED) {
            showToast(i18n.t('transaction_mgmt.account_required'), { variant: 'error' });
            throw error;
        }

        // A cancelled expense and its refund keep their amount, category,
        // accounts and scheduled setting, and the refund stays after the
        // expense.
        if (error && typeof error === 'object'
            && error.code === API_ERROR_CODES.CANCELLATION_LOCKED) {
            showToast(i18n.t('transaction_mgmt.cancellation_locked'), { variant: 'error' });
            throw error;
        }

        // Latent-audit M2 — the category1 of a transaction with details
        // cannot change (their category2/3 belong to it).
        if (error && typeof error === 'object'
            && error.code === API_ERROR_CODES.CATEGORY1_HAS_DETAILS) {
            showToast(i18n.t('transaction_mgmt.category1_has_details'), { variant: 'error' });
            throw error;
        }

        // Route bounded-field validation errors to the offending input.
        // Rust now emits a structured `ApiError { code: 'validation',
        // message: '...' }` (PR2b); the `code === 'validation'` gate
        // scopes the message-substring lookup so a generic database
        // error can never accidentally match the memo needle.
        const isValidation = error
            && typeof error === 'object'
            && error.code === API_ERROR_CODES.VALIDATION;
        if (isValidation) {
            const message = String(error.message || '');
            if (message.startsWith('Memo must be')) {
                showValidationError(memoInput, i18n.t('validation.max_length', {
                    field: i18n.t('transaction_mgmt.memo'),
                    max: MAX_MEMO_LEN,
                    actual: [...memoRaw].length,
                }));
                throw error;
            }
        }

        showToast(i18n.t('transaction_mgmt.failed_to_save') + ': ' + formatApiError(error), { variant: 'error' });
        throw error;
    }
}

async function loadTransactionData(transactionId) {
    try {
        const transaction = await invoke('get_transaction_header', {
            transactionId: transactionId
        });
        
        // Convert SQLite DATETIME format (YYYY-MM-DD HH:MM:SS) to datetime-local format (YYYY-MM-DDTHH:mm)
        const dateTimeParts = transaction.transaction_date.split(' ');
        const datePart = dateTimeParts[0];  // YYYY-MM-DD
        const timePart = dateTimeParts[1] ? dateTimeParts[1].substring(0, 5) : '00:00';  // HH:MM
        const dateTimeLocal = datePart + 'T' + timePart;
        
        // Populate form fields
        document.getElementById('transaction-date').value = dateTimeLocal;
        selectShop(transaction.shop_id);
        document.getElementById('category1').value = transaction.category1_code;
        selectAccount('from-account', transaction.from_account_code);
        selectAccount('to-account', transaction.to_account_code);
        document.getElementById('total-amount').value = transaction.total_amount;
        document.getElementById('tax-rounding').value = transaction.tax_rounding_type || 0;
        document.getElementById('tax-included-type').value = transaction.tax_included_type !== undefined ? transaction.tax_included_type : 1;
        document.getElementById('transaction-memo').value = transaction.memo || '';
        document.getElementById('is-scheduled').checked = transaction.is_scheduled === 1;

        // Trigger category1 change to update account visibility
        handleCategory1Change({ target: document.getElementById('category1') });

        loadedTransaction = transaction;
        applyCancellationState(transaction);

        // Update detail count
        await updateDetailCount(transactionId);
        
    } catch (error) {
        console.error('Failed to load transaction:', error);
        showToast(i18n.t('transaction_mgmt.failed_to_load') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

// Update detail count display
async function updateDetailCount(transactionId) {
    try {
        const details = await invoke('get_transaction_details', {
            transactionId: transactionId
        });
        
        const countElement = document.getElementById('detail-count-info');
        if (countElement) {
            const count = details.length;
            const itemsLabel = countElement.querySelector('[data-i18n="transaction_mgmt.detail_items"]');
            countElement.textContent = count + ' ';
            if (itemsLabel) {
                countElement.appendChild(itemsLabel);
            }
        }
    } catch (error) {
        console.error('Failed to load detail count:', error);
        // Don't show alert for count update failure, just log it
    }
}

// Modal state management functions
// The header fields of the transaction modal, as the draft stores them.
function collectModalFields() {
    return {
        transaction_date: document.getElementById('transaction-date')?.value,
        category1: document.getElementById('category1')?.value,
        shop_id: document.getElementById('shop')?.value,
        from_account: document.getElementById('from-account')?.value,
        to_account: document.getElementById('to-account')?.value,
        total_amount: document.getElementById('total-amount')?.value,
        tax_rounding: document.getElementById('tax-rounding')?.value,
        tax_included_type: document.getElementById('tax-included-type')?.value,
        memo: document.getElementById('transaction-memo')?.value,
        is_scheduled: document.getElementById('is-scheduled')?.checked
    };
}

async function saveModalState() {
    const modalData = {
        modal_open: true,
        editing_transaction_id: editingTransactionId,
        ...collectModalFields()
    };
    
    await setSessionModalState(JSON.stringify(modalData));
}

// Put every field of the draft back into the form, in new and edit mode
// alike (latent-scan2 T4). The edit restore used to put back only the date,
// shop, total and memo, so the category, accounts and tax settings came back
// from the DB while the total was the draft's; the scheduled flag was never
// saved at all. Category1 goes first because it decides which account
// fields are shown. A field the user cleared (e.g. the memo) is restored as
// empty rather than skipped.
function applyModalDraft(modalData, { allowDisabled }) {
    const setValue = (id, value) => {
        const el = document.getElementById(id);
        if (el && value !== undefined && value !== null) el.value = value;
    };

    setValue('transaction-date', modalData.transaction_date);
    // An empty category1 is one the user cleared, like the shop below.
    if (modalData.category1 !== undefined && modalData.category1 !== null) {
        const category1Select = document.getElementById('category1');
        category1Select.value = modalData.category1;
        handleCategory1Change({ target: category1Select });
    }
    // An empty shop_id is a shop the user cleared, not a missing value.
    if (modalData.shop_id !== undefined && modalData.shop_id !== null) {
        selectShop(modalData.shop_id === 'null' ? '' : modalData.shop_id, { allowDisabled });
    }
    if (modalData.from_account) {
        selectAccount('from-account', modalData.from_account, { allowDisabled });
    }
    if (modalData.to_account) {
        selectAccount('to-account', modalData.to_account, { allowDisabled });
    }
    if (modalData.tax_rounding) setValue('tax-rounding', modalData.tax_rounding);
    if (modalData.tax_included_type) setValue('tax-included-type', modalData.tax_included_type);
    setValue('total-amount', modalData.total_amount);
    setValue('transaction-memo', modalData.memo);
    if (typeof modalData.is_scheduled === 'boolean') {
        const scheduled = document.getElementById('is-scheduled');
        if (scheduled) scheduled.checked = modalData.is_scheduled;
    }
}

// While restoreModalState awaits (the modal's initialisation, the category
// lists) the user may close the modal or open it again; the saved draft then
// belongs to a form that is gone and must not be written into the new one.
// `session` is the modal session the restore opened.
function isStillRestoring(session) {
    const modal = document.getElementById('transaction-modal');
    return !!modal && !modal.classList.contains('hidden')
        && transactionModal.session === session;
}

async function restoreModalState() {
    const modalStateJson = await getSessionModalState();
    if (!modalStateJson) {
        return;
    }
    
    try {
        const modalData = JSON.parse(modalStateJson);
        
        // Clear session state
        await clearSessionModalState();
        
        // Open modal (open() bumps the session synchronously, so this is
        // the one it opens)
        const session = transactionModal.session + 1;
        if (modalData.editing_transaction_id) {
            await openTransactionModal(modalData.editing_transaction_id);
        } else {
            await openTransactionModal();
        }
        if (!isStillRestoring(session)) return;

        // Override with the values the user had before navigating away. A
        // disabled shop / account is only kept for an existing transaction.
        applyModalDraft(modalData, { allowDisabled: Boolean(modalData.editing_transaction_id) });
    } catch (error) {
        console.error('Failed to restore modal state:', error);
        await clearSessionModalState();
    }
}
