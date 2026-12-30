import { invoke } from '@tauri-apps/api/core';
import { HTML_FILES } from './html-files.js';
import i18n from './i18n.js';
import { confirmDialog } from './confirm-dialog.js';
import { setupLanguageMenu, setupLanguageMenuHandlers } from './language-menu.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers } from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { ROLE_ADMIN, ROLE_USER, MAX_NAME_LEN, MAX_ACCOUNT_CODE_LEN, API_ERROR_CODES, MENU_ACTIONS } from './consts.js';
import { Modal } from './modal.js';
import { setupIndicators } from './indicators.js';
import { getCurrentSessionUser, isSessionAuthenticated } from './session.js';
import { createMenuBar, handleLogout, handleQuit, getMenuItem } from './menu.js';
import { showValidationError, clearValidationError, showMaxLengthError, attachCharCounter } from './validation-display.js';
import { showToast } from './toast.js';
import { escapeHtml } from './escape-html.js';
import { mapMasterErrorCode, formatApiError } from './master-crud.js';

console.log('=== ACCOUNT-MANAGEMENT.JS LOADED - ALL imports enabled ===');
console.log('invoke:', typeof invoke);
console.log('i18n:', i18n);

let currentUserId = null;
let currentUserRole = null;

let templates = [];
let accounts = [];
let editingAccountCode = null;
let accountModal = null;
let showDisabledItems = false;
// Bumped per loadAccounts() call so a slower, older response (e.g. from a
// quick double toggle of "show disabled") cannot overwrite a newer list.
let loadAccountsToken = 0;

// Initialize
document.addEventListener('DOMContentLoaded', async () => {
    
    // Create menu bar
    createMenuBar('management');
    console.log('DOMContentLoaded fired');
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
        
        await i18n.init();
        console.log('i18n initialized:', i18n.initialized);
        i18n.updateUI();
        
        // Setup menu handlers
        setupMenuHandlers();
        
        // Setup language and font size menus
        await setupLanguageMenu(handleLanguageChanged);
        setupLanguageMenuHandlers();
        
        setupFontSizeMenuHandlers();
        await setupFontSizeMenu();
        setupFontSizeModalHandlers();
        await applyFontSize();
        
        initAccountModal();
        setupIndicators();
        setupEventListeners();
        await loadTemplates();
        await loadAccounts();
        
        // Fit + center the window on this monitor
        await fitWindowToScreen();
    } catch (error) {
        console.error('Initialization error:', error);
        showToast(i18n.t('account_mgmt.failed_to_initialize') + ': ' + formatApiError(error), { variant: 'error' });
    }
});

function initAccountModal() {
    accountModal = new Modal('account-modal', {
        formId: 'account-form',
        closeButtonId: 'close-modal',
        cancelButtonId: 'cancel-btn',
        onOpen: (mode, data) => {
            const modalTitle = document.getElementById('modal-title');
            const form = document.getElementById('account-form');
            const accountCodeInput = document.getElementById('account-code');
            const accountNameInput = document.getElementById('account-name');

            // Clear form and errors
            form.reset();
            clearErrors();
            clearValidationError(accountNameInput);

            if (mode === 'add') {
                modalTitle.setAttribute('data-i18n', 'account_mgmt.modal_title_add');
                modalTitle.textContent = i18n.t('account_mgmt.modal_title_add');
                accountCodeInput.removeAttribute('readonly');
                editingAccountCode = null;
                document.getElementById('account-is-disabled').checked = false;

                // Live character counter for the code (kept in sync with
                // backend chars().count()). Add only: attached here, after
                // form.reset(), so it starts from the empty value.
                attachCharCounter(accountCodeInput, MAX_ACCOUNT_CODE_LEN);

                // Focus on account code input after modal opens
                setTimeout(() => accountCodeInput.focus(), 0);
            } else if (mode === 'edit') {
                modalTitle.setAttribute('data-i18n', 'account_mgmt.modal_title_edit');
                modalTitle.textContent = i18n.t('account_mgmt.modal_title_edit');

                // The code is read-only here. Remove the add-mode counter
                // before filling it in: the counter cuts the value at the
                // limit, and a code saved before the limit existed must be
                // sent to update_account unchanged.
                accountCodeInput.__charCounterDetach?.();

                // Populate form
                accountCodeInput.value = data.account_code;
                accountCodeInput.setAttribute('readonly', 'true');
                accountNameInput.value = data.account_name;
                document.getElementById('template-code').value = data.template_code;
                document.getElementById('initial-balance').value = data.initial_balance;
                document.getElementById('account-is-disabled').checked = data.is_disabled === 1;

                editingAccountCode = data.account_code;
            }

            // Refresh character counter after programmatic value changes
            // (form.reset() / direct .value assignments do not fire 'input').
            accountNameInput?.dispatchEvent(new Event('input'));
        },
        onSave: async (formData) => {
            await saveAccount();
        },
        onClose: () => {
            editingAccountCode = null;
        }
    });
}

function setupEventListeners() {
    // Add account button
    document.getElementById('add-account-btn').addEventListener('click', () => {
        openModal('add');
    });

    // Toggle disabled items button
    document.getElementById('toggle-disabled-btn').addEventListener('click', () => {
        showDisabledItems = !showDisabledItems;
        updateToggleButton();
        loadAccounts();
    });

    // Account code auto-uppercase
    document.getElementById('account-code').addEventListener('input', (e) => {
        e.target.value = e.target.value.toUpperCase();
    });

    // Live-clear validation errors as the user edits
    const accountNameInput = document.getElementById('account-name');
    accountNameInput?.addEventListener('input', () => clearValidationError(accountNameInput));

    // Live character counter (kept in sync with backend chars().count())
    if (accountNameInput) attachCharCounter(accountNameInput, MAX_NAME_LEN);
}

// Load account templates
async function loadTemplates() {
    try {
        templates = await invoke('get_account_templates');
        populateTemplateDropdown();
    } catch (error) {
        console.error('Failed to load templates:', error);
        showToast(i18n.t('account_mgmt.failed_to_load_templates') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

// Template names are master data with one column per language
// (TEMPLATE_NAME_JA / TEMPLATE_NAME_EN). Read the language at draw time: it
// can change from the language menu while this screen is open.
function getTemplateName(template) {
    return i18n.getCurrentLanguage() === 'ja'
        ? template.template_name_ja
        : template.template_name_en;
}

function populateTemplateDropdown() {
    const select = document.getElementById('template-code');
    const selectedTemplateCode = select.value;

    // Clear existing options except the first one
    while (select.options.length > 1) {
        select.remove(1);
    }

    // Add template options
    templates.forEach(template => {
        const option = document.createElement('option');
        option.value = template.template_code;
        option.textContent = getTemplateName(template);
        select.appendChild(option);
    });

    // Redrawing must not lose the choice in an open Add / Edit dialog
    select.value = selectedTemplateCode;
}

// After a language change: redraw what is not covered by data-i18n
async function handleLanguageChanged() {
    populateTemplateDropdown();
    await loadAccounts();
}

function updateToggleButton() {
    const button = document.getElementById('toggle-disabled-btn');
    if (showDisabledItems) {
        button.setAttribute('data-i18n', 'common.hide_disabled');
        button.textContent = i18n.t('common.hide_disabled');
    } else {
        button.setAttribute('data-i18n', 'common.show_disabled');
        button.textContent = i18n.t('common.show_disabled');
    }
}

// Load accounts
async function loadAccounts() {
    const token = ++loadAccountsToken;
    const loading = document.getElementById('loading');
    const tbody = document.getElementById('accounts-tbody');

    loading.style.display = 'block';
    tbody.innerHTML = '';

    try {
        const loaded = await invoke('get_accounts', { includeDisabled: showDisabledItems });
        if (token !== loadAccountsToken) return;
        accounts = loaded;
        tbody.innerHTML = '';
        
        // Filter out NONE account (internal use only, not user-editable)
        const displayAccounts = accounts.filter(a => a.account_code !== 'NONE');

        if (displayAccounts.length === 0) {
            tbody.innerHTML = `<tr><td colspan="5" style="text-align: center; color: #999;">${i18n.t('account_mgmt.no_accounts')}</td></tr>`;
        } else {
            displayAccounts.forEach(account => {
                const row = createAccountRow(account);
                tbody.appendChild(row);
            });
        }
    } catch (error) {
        if (token !== loadAccountsToken) return;
        console.error('Failed to load accounts:', error);
        tbody.innerHTML = `<tr><td colspan="5" style="text-align: center; color: #dc3545;">${escapeHtml(i18n.t('account_mgmt.failed_to_load'))}</td></tr>`;
    } finally {
        if (token === loadAccountsToken) {
            loading.style.display = 'none';
        }
    }
}

function createAccountRow(account) {
    const row = document.createElement('tr');
    
    // Find template name
    const template = templates.find(t => t.template_code === account.template_code);
    const templateName = template
        ? getTemplateName(template)
        : account.template_code;

    // NONE account cannot be deleted
    const isNoneAccount = account.account_code === 'NONE';
    const deleteButtonHtml = isNoneAccount 
        ? `<button class="btn-small btn-delete" disabled style="opacity: 0.5; cursor: not-allowed;" data-i18n="common.delete">${i18n.t('common.delete')}</button>`
        : `<button class="btn-small btn-delete" data-code="${escapeHtml(account.account_code)}" data-i18n="common.delete">${i18n.t('common.delete')}</button>`;

    // Disabled accounts: same grey row and label as the other master lists
    const isDisabled = account.is_disabled === 1;
    const disabledBadge = isDisabled
        ? `<span style="color: #ffc107; font-weight: bold; margin-left: 8px;">[${escapeHtml(i18n.t('common.disabled_label'))}]</span>`
        : '';
    if (isDisabled) {
        row.style.backgroundColor = '#6c757d';
        row.style.color = '#ffffff';
    }

    row.innerHTML = `
        <td>${escapeHtml(account.account_code)}</td>
        <td>${escapeHtml(account.account_name)}${disabledBadge}</td>
        <td>${escapeHtml(templateName)}</td>
        <td style="text-align: right;">${account.initial_balance.toLocaleString()}</td>
        <td class="actions">
            <button class="btn-small btn-edit" data-code="${escapeHtml(account.account_code)}" data-i18n="common.edit">${i18n.t('common.edit')}</button>
            ${deleteButtonHtml}
        </td>
    `;

    // Edit button
    row.querySelector('.btn-edit').addEventListener('click', () => {
        openModal('edit', account);
    });

    // Delete button (only if not NONE account)
    if (!isNoneAccount) {
        row.querySelector('.btn-delete').addEventListener('click', () => {
            deleteAccount(account.account_code, account.account_name);
        });
    }

    return row;
}

function openModal(mode, account = null) {
    if (mode === 'add') {
        accountModal.open('add', {});
    } else if (mode === 'edit') {
        accountModal.open('edit', account);
    }
}

async function saveAccount() {
    clearErrors();

    const accountCode = document.getElementById('account-code').value.trim();
    const accountNameInput = document.getElementById('account-name');
    const accountName = accountNameInput.value.trim();
    const templateCode = document.getElementById('template-code').value;
    const initialBalance = parseInt(document.getElementById('initial-balance').value);
    const isDisabled = document.getElementById('account-is-disabled').checked ? 1 : 0;

    clearValidationError(accountNameInput);

    // Validation. A rejected save throws so Modal keeps the form open; a
    // resolved onSave closes it and resets the input (latent-scan2 M4), as
    // the other masters already do. Modal's handlers catch the error.
    if (!accountCode) {
        showValidationError(document.getElementById('account-code'), i18n.t('validation.required'));
        throw new Error('Validation error: account code required');
    }

    // Validation — code max length on add only (mirrors Rust defense in
    // src/services/account.rs); the code cannot be changed when editing.
    if (!editingAccountCode && [...accountCode].length > MAX_ACCOUNT_CODE_LEN) {
        showMaxLengthError(document.getElementById('account-code'), i18n.t('account_mgmt.account_code'), MAX_ACCOUNT_CODE_LEN);
        throw new Error('Validation error: account code too long');
    }

    if (!accountName) {
        showValidationError(accountNameInput, i18n.t('validation.required'));
        throw new Error('Validation error: account name required');
    }

    // Validation — max length (mirrors Rust defense in src/services/account.rs)
    if ([...accountName].length > MAX_NAME_LEN) {
        showMaxLengthError(accountNameInput, i18n.t('account_mgmt.account_name'), MAX_NAME_LEN);
        throw new Error('Validation error: account name too long');
    }

    if (!templateCode) {
        showValidationError(document.getElementById('template-code'), i18n.t('validation.required'));
        throw new Error('Validation error: template required');
    }

    if (isNaN(initialBalance)) {
        showValidationError(document.getElementById('initial-balance'), i18n.t('common.error_amount_not_integer'));
        throw new Error('Validation error: initial balance is not a number');
    }

    // Resolve the edit target from the local cache BEFORE invoke so a
    // concurrent delete lands on the dedicated not_found path (toast +
    // reload + modal close) rather than the generic save-error branch.
    let accountForUpdate = null;
    if (editingAccountCode) {
        accountForUpdate = accounts.find(a => a.account_code === editingAccountCode);
        if (!accountForUpdate) {
            showToast(i18n.t('account_mgmt.not_found'), { variant: 'error' });
            await loadAccounts();
            accountModal.close();
            return;
        }
    }

    try {
        if (editingAccountCode) {
            await invoke('update_account', {
                accountCode: accountCode,
                accountName: accountName,
                templateCode: templateCode,
                initialBalance: initialBalance,
                displayOrder: accountForUpdate.display_order,
                isDisabled
            });
            showToast(i18n.t('account_mgmt.update_success'), { variant: 'success' });
        } else {
            await invoke('add_account', {
                accountCode: accountCode,
                accountName: accountName,
                templateCode: templateCode,
                initialBalance: initialBalance,
                isDisabled: isDisabled === 1 ? isDisabled : null
            });
            showToast(i18n.t('account_mgmt.add_success'), { variant: 'success' });
        }

        accountModal.close();
        await loadAccounts();
    } catch (error) {
        console.error('Failed to save account:', error);

        // Backend not_found (invoke-after case): reload list + close
        // modal to match the "list has been reloaded" toast wording,
        // rather than staying open on top of a stale row.
        if (error && typeof error === 'object' && error.code === API_ERROR_CODES.NOT_FOUND) {
            showToast(i18n.t('account_mgmt.not_found'), { variant: 'error' });
            await loadAccounts();
            accountModal.close();
            return;
        }

        // All other backend errors (duplicate_code, validation trip,
        // database) get classified through the shared helper. Account's
        // duplicate is on the CODE column so `mapMasterErrorCode`
        // returns it as `toastMessage`, not an inline `nameMessage`,
        // because the code input is not the `nameInput` the helper
        // tracks. Validation trips still route to the name field inline.
        const mapped = mapMasterErrorCode(error, {
            i18nPrefix: 'account_mgmt',
            nameFieldI18nKey: 'account_mgmt.account_name',
            memoFieldI18nKey: 'account_mgmt.account_name',
            nameMaxLen: MAX_NAME_LEN,
            memoMaxLen: MAX_NAME_LEN,
            actualNameLen: [...accountName].length,
            actualMemoLen: 0,
        });

        if (mapped.toastMessage) {
            showToast(mapped.toastMessage, { variant: 'error' });
        }
        if (mapped.nameMessage) showValidationError(accountNameInput, mapped.nameMessage);
        throw error;
    }
}

async function deleteAccount(accountCode, accountName) {
    const confirmMessage = i18n.t('account_mgmt.delete_confirm') || 
        'Are you sure you want to delete this account?';
    const confirmed = await confirmDialog({
        message: `${confirmMessage}\n\n${accountName} (${accountCode})`,
        confirmLabel: i18n.t('common.delete'),
        danger: true,
    });

    if (!confirmed) return;

    try {
        await invoke('delete_account', { 
            accountCode: accountCode 
        });
        showToast(i18n.t('account_mgmt.delete_success'), { variant: 'success' });
        await loadAccounts();
    } catch (error) {
        console.error('Failed to delete account:', error);
        // Delete-lock (master-delete-lock PR): reject-with-guidance when
        // any transaction or recurring rule still names this account on
        // either side (FROM / TO).
        if (error?.code === API_ERROR_CODES.IN_USE) {
            showToast(i18n.t('account_mgmt.delete_in_use'), { variant: 'error' });
        } else {
            showToast(i18n.t('account_mgmt.failed_to_delete') + ': ' + formatApiError(error), { variant: 'error' });
        }
    }
}

// Clear the inline messages of every checked input (the account name is
// also cleared by its own input listener).
function clearErrors() {
    ['account-code', 'account-name', 'template-code', 'initial-balance'].forEach((id) => {
        clearValidationError(document.getElementById(id));
    });
}

// Menu handlers
function setupMenuHandlers() {
    const fileMenu = document.getElementById('file-menu');
    const fileDropdown = document.getElementById('file-dropdown');
    
    if (fileMenu && fileDropdown) {
        if (fileMenu.dataset.initialized !== 'true') {
            fileMenu.addEventListener('click', function(e) {
                e.stopPropagation();
                const isShown = fileDropdown.classList.contains('show');
                document.querySelectorAll('.dropdown').forEach(d => {
                    if (d !== fileDropdown) d.classList.remove('show');
                });
                fileDropdown.classList.toggle('show', !isShown);
            });

            fileDropdown.addEventListener('click', function(e) {
                e.stopPropagation();
            });

            fileMenu.dataset.initialized = 'true';
        }

        if (fileDropdown.dataset.itemsInitialized === 'true') {
            return;
        }
        fileDropdown.dataset.itemsInitialized = 'true';

        getMenuItem(fileDropdown, MENU_ACTIONS.BACK_TO_MAIN)?.addEventListener('click', () => {
            window.location.href = HTML_FILES.INDEX;
            fileDropdown.classList.remove('show');
        });
        getMenuItem(fileDropdown, MENU_ACTIONS.LOGOUT)?.addEventListener('click', () => {
            fileDropdown.classList.remove('show');
            handleLogout();
        });
        getMenuItem(fileDropdown, MENU_ACTIONS.QUIT)?.addEventListener('click', () => {
            fileDropdown.classList.remove('show');
            handleQuit();
        });
    }
    
    if (!document.body.dataset.globalClickHandlerInitialized) {
        document.addEventListener('click', function(e) {
            if (e.target.closest('.menu-item') || e.target.closest('.dropdown')) {
                return;
            }
            document.querySelectorAll('.dropdown').forEach(dropdown => {
                dropdown.classList.remove('show');
            });
        });
        document.body.dataset.globalClickHandlerInitialized = 'true';
    }
}


