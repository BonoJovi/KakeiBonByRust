import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { confirmDialog } from './confirm-dialog.js';
import { setupIndicators } from './indicators.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers } from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { setupLanguageMenuHandlers, setupLanguageMenu, handleLogout, handleQuit } from './menu.js';
import { HTML_FILES } from './html-files.js';
import { ROLE_ADMIN, MAX_MEMO_LEN, SUMMARY_MAX_CHARS, API_ERROR_CODES } from './consts.js';
import { getCurrentSessionUser, isSessionAuthenticated } from './session.js';
import { createMenuBar } from './menu.js';
import { clearValidationError, attachCharCounter } from './validation-display.js';
import { showToast } from './toast.js';
import { escapeHtml } from './escape-html.js';
import { formatApiError } from './master-crud.js';
import { missingRequiredAccounts } from './required-accounts.js';
import { restoreModalState, openTransactionModal, initializeTransactionModal } from './transaction-management-modal.js';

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
        
        categoryTree.forEach((category1) => {
            const option = document.createElement('option');
            option.value = category1.category1.category1_code;
            option.textContent = category1.category1.category1_name_i18n;
            category1Select.appendChild(option);
        });
        
        // Handle Category1 change to populate Category2
        category1Select.addEventListener('change', () => {
            const selectedCategory1 = category1Select.value;
            const category2Select = document.getElementById('filter-category2');
            const category3Select = document.getElementById('filter-category3');
            
            // Reset Category2 and Category3
            category2Select.innerHTML = '<option value="">' + i18n.t('common.all') + '</option>';
            category3Select.innerHTML = '<option value="">' + i18n.t('common.all') + '</option>';
            
            if (selectedCategory1) {
                const category1Data = categoryTree.find(c => c.category1.category1_code === selectedCategory1);
                if (category1Data && category1Data.children) {
                    category1Data.children.forEach(category2 => {
                        const option = document.createElement('option');
                        option.value = category2.category2.category2_code;
                        option.textContent = filterLabel(category2.category2.category2_name_i18n, category2.category2.is_disabled);
                        category2Select.appendChild(option);
                    });
                }
            }
        });
        
        // Handle Category2 change to populate Category3
        const category2Select = document.getElementById('filter-category2');
        category2Select.addEventListener('change', () => {
            const selectedCategory1 = category1Select.value;
            const selectedCategory2 = category2Select.value;
            const category3Select = document.getElementById('filter-category3');
            
            // Reset Category3
            category3Select.innerHTML = '<option value="">' + i18n.t('common.all') + '</option>';
            
            if (selectedCategory1 && selectedCategory2) {
                const category1Data = categoryTree.find(c => c.category1.category1_code === selectedCategory1);
                if (category1Data && category1Data.children) {
                    const category2Data = category1Data.children.find(c => c.category2.category2_code === selectedCategory2);
                    if (category2Data && category2Data.children) {
                        category2Data.children.forEach(category3 => {
                            const option = document.createElement('option');
                            option.value = category3.category3_code;
                            option.textContent = filterLabel(category3.category3_name_i18n, category3.is_disabled);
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
    
    contentWrapper.appendChild(createAccountCell(transaction));
    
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

// Accounts (FROM -> TO) - Display account names, fallback to codes if names not available.
// The NONE account is stored as 指定なし, so it gets the localized label
// like the form's NONE option (latent-scan2 M8).
function createAccountCell(transaction) {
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
    return accountDiv;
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

