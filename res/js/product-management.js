import { invoke } from '@tauri-apps/api/core';
import { HTML_FILES } from './html-files.js';
import i18n from './i18n.js';
import { setupLanguageMenu, setupLanguageMenuHandlers } from './language-menu.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers } from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { Modal } from './modal.js';
import { setupIndicators } from './indicators.js';
import { getCurrentSessionUser } from './session.js';
import { createMenuBar, handleLogout, handleQuit } from './menu.js';
import { clearValidationError, attachCharCounter } from './validation-display.js';
import { showToast } from './toast.js';
import { MAX_NAME_LEN, MAX_MEMO_LEN } from './consts.js';
import { escapeHtml } from './escape-html.js';
import { saveMasterEntry, API_ERROR_CODES, formatApiError } from './master-crud.js';

console.log('=== PRODUCT-MANAGEMENT.JS LOADED ===');

let currentUserId = null;
let currentUserRole = null;

let currentLanguage = 'ja';
let products = [];
let manufacturers = [];
let editingProductId = null;
let productModal = null;
let deleteModal = null;
let productToDelete = null;
let showDisabledItems = false;

// When the user lands here via the "Open in product master" jump from the
// transaction detail modal, the URL carries `return_to=<transaction_id>` and
// optionally `prefill_name=<typed text>`. We keep the return target on a
// module-level variable so saveProduct() can update the persisted detail
// draft with the newly created product id.
let returnToTransactionId = null;
// Side-trip return while a save is running (see the modal's onSave / onClose).
let saveInFlight = false;
let returnAfterSave = false;
const DETAIL_DRAFT_KEY = 'kakeibon.detail_draft.v1';

// Holds the in-flight product-modal state while the user side-jumps to
// manufacturer-management to register a new manufacturer. The return trip
// (manufacturer save → "Back to product entry") lands on
// product-management.html?restore_product=1, which consumes this draft to
// re-open the product modal in its original state — including the
// just-registered manufacturer pre-selected and the original
// "Back to detail entry" target if the user originally came from the
// detail modal.
const PRODUCT_DRAFT_KEY = 'kakeibon.product_draft.v1';

// Initialize
document.addEventListener('DOMContentLoaded', async () => {
    
    // Create menu bar
    createMenuBar('management');
    console.log('DOMContentLoaded fired');
    try {
        // Check session authentication and get user info in a single call
        const user = await getCurrentSessionUser();
        if (!user) {
            console.error('Not authenticated, redirecting to login');
            window.location.href = HTML_FILES.INDEX;
            return;
        }
        
        currentUserId = user.user_id;
        currentUserRole = user.role;
        console.log(`Logged in as: ${user.name} (ID: ${currentUserId}, Role: ${currentUserRole})`);
        
        await i18n.init();
        console.log('i18n initialized:', i18n.initialized);
        currentLanguage = i18n.getCurrentLanguage();
        i18n.updateUI();

        // Setup menu handlers
        setupMenuHandlers();
        
        // Setup language and font size menus
        await setupLanguageMenu(loadProducts);
        setupLanguageMenuHandlers();
        
        setupFontSizeMenuHandlers();
        await setupFontSizeMenu();
        setupFontSizeModalHandlers();
        await applyFontSize();

        initProductModal();
        initDeleteModal();
        setupIndicators();
        setupEventListeners();
        await loadManufacturers();
        await loadProducts();

        // Handle the cross-page round-trips that arrive at product-management:
        //  - From detail modal: ?prefill_name=...&return_to=<tid>
        //  - From manufacturer modal: ?restore_product=1 (consume product_draft)
        // When restoring from the manufacturer side trip, return_to_transaction_id
        // inside the draft is what re-wires the "Back to detail entry" button.
        const urlParams = new URLSearchParams(window.location.search);
        const shouldRestoreProduct = urlParams.get('restore_product') === '1';

        if (shouldRestoreProduct) {
            const draft = consumeProductDraft();
            if (draft) {
                returnToTransactionId = draft.return_to_transaction_id || null;
                await reopenProductModalForDraft(draft);
                document.getElementById('product-name').value = draft.product_name || '';
                document.getElementById('product-manufacturer').value = draft.manufacturer_id || '';
                document.getElementById('product-memo').value = draft.memo || '';
                document.getElementById('product-is-disabled').checked = !!draft.is_disabled;
                clearProductDraft();
            }
        } else {
            returnToTransactionId = urlParams.get('return_to') || null;
        }

        if (returnToTransactionId) {
            const backBtn = document.getElementById('back-to-detail-btn');
            if (backBtn) {
                backBtn.style.display = '';
                backBtn.addEventListener('click', goBackToDetail);
            }
        }

        // On the side trip from the detail modal the Add window opens by
        // itself, with the typed item name when there is one.
        const prefillName = urlParams.get('prefill_name') || '';
        if ((prefillName || returnToTransactionId) && !shouldRestoreProduct) {
            openModal('add');
            const productNameInput = document.getElementById('product-name');
            if (productNameInput) {
                productNameInput.value = prefillName;
            }
        }

        // Fit + center the window on this monitor
        await fitWindowToScreen();
    } catch (error) {
        console.error('Initialization error:', error);
        showToast(i18n.t('product_mgmt.failed_to_initialize'), { variant: 'error' });
    }
});

function initProductModal() {
    productModal = new Modal('product-modal', {
        formId: 'product-form',
        closeButtonId: 'close-modal',
        cancelButtonId: 'cancel-btn',
        onOpen: (mode, data) => {
            const modalTitle = document.getElementById('modal-title');
            const form = document.getElementById('product-form');
            const productNameInput = document.getElementById('product-name');
            const productMemoInput = document.getElementById('product-memo');

            // Clear form and errors
            form.reset();
            clearErrors();
            clearValidationError(productNameInput);
            clearValidationError(productMemoInput);
            populateManufacturerDropdown();

            if (mode === 'add') {
                modalTitle.setAttribute('data-i18n', 'product_mgmt.add');
                modalTitle.textContent = i18n.t('product_mgmt.add');
                editingProductId = null;
                document.getElementById('product-is-disabled').checked = false;
            } else if (mode === 'edit') {
                modalTitle.setAttribute('data-i18n', 'product_mgmt.edit');
                modalTitle.textContent = i18n.t('product_mgmt.edit');

                // Populate form
                productNameInput.value = data.product_name;
                const manufacturerSelect = document.getElementById('product-manufacturer');
                // The dropdown lists enabled manufacturers only. A product
                // linked to a disabled one would otherwise land on "none" and
                // saving it (even unchanged) would drop the link
                // (latent-audit M5), so keep its manufacturer selectable.
                if (data.manufacturer_id != null
                    && !manufacturers.some(m => m.manufacturer_id === data.manufacturer_id)) {
                    const option = document.createElement('option');
                    option.value = data.manufacturer_id;
                    option.textContent = `${data.manufacturer_name || ''} ${i18n.t('common.disabled_label')}`.trim();
                    manufacturerSelect.appendChild(option);
                }
                manufacturerSelect.value = data.manufacturer_id || '';
                productMemoInput.value = data.memo || '';
                document.getElementById('product-is-disabled').checked = data.is_disabled === 1;

                editingProductId = data.product_id;
            }

            // Refresh character counters after programmatic value changes
            // (form.reset() / direct .value assignments do not fire 'input').
            productNameInput?.dispatchEvent(new Event('input'));
            productMemoInput?.dispatchEvent(new Event('input'));
        },
        onSave: async (formData) => {
            saveInFlight = true;
            try {
                await saveProduct();
            } catch (error) {
                // Closed while this save was running and the save failed:
                // the Modal stays as it is, so go back from here.
                if (returnAfterSave) goBackToDetail();
                throw error;
            } finally {
                saveInFlight = false;
            }
            // On success the Modal closes the window again, and onClose
            // goes back.
        },
        onClose: () => {
            const wasAdd = editingProductId === null;
            editingProductId = null;
            // On the side trip from the detail modal, closing the Add window
            // goes straight back to the detail modal: after Save (the new
            // product is already linked into the draft by saveProduct) and
            // after Cancel (the draft is unchanged).
            // Closed while a save is running: wait for it, so the new entry
            // is linked into the draft before the page is left.
            if (returnToTransactionId && wasAdd) {
                if (saveInFlight) {
                    returnAfterSave = true;
                } else {
                    returnAfterSave = false;
                    goBackToDetail();
                }
            }
        }
    });
}

// Return from the side trip to the detail modal, which is restored from the
// draft in sessionStorage.
function goBackToDetail() {
    const params = new URLSearchParams();
    params.set('transaction_id', returnToTransactionId);
    params.set('restore', '1');
    window.location.href = HTML_FILES.TRANSACTION_DETAIL_MANAGEMENT + '?' + params.toString();
}

function initDeleteModal() {
    deleteModal = new Modal('delete-modal', {
        closeButtonId: 'close-delete-modal',
        cancelButtonId: 'cancel-delete-btn',
        onOpen: (mode, product) => {
            const productNameDisplay = document.getElementById('delete-product-name');
            productNameDisplay.textContent = product.product_name;
            productToDelete = product;
        },
        onClose: () => {
            productToDelete = null;
        }
    });

    // Confirm delete button
    // PR13 (Fable-5 D8/D9): `deleteProduct` now returns a boolean so
    // the success/failure contract lives in one place. The old shape
    // was throw-to-swallow + `confirmDeleteBtn.disabled` re-check as
    // a synthetic re-entry guard — but `disabled = true` is set
    // synchronously before the first await, so a disabled button
    // never dispatches click and the re-check was unreachable.
    const confirmDeleteBtn = document.getElementById('confirm-delete-btn');
    confirmDeleteBtn.addEventListener('click', async () => {
        if (!productToDelete) return;
        confirmDeleteBtn.disabled = true;
        const ok = await deleteProduct(productToDelete.product_id);
        confirmDeleteBtn.disabled = false;
        if (ok) deleteModal.close();
        // else: keep the confirmation modal open so the user can retry
    });
}

function setupEventListeners() {
    // Add product button
    document.getElementById('add-product-btn').addEventListener('click', () => {
        openModal('add');
    });

    // "Open in manufacturer master" jump from inside the product modal.
    // Persists the current product form to sessionStorage and navigates to
    // manufacturer-management. The user comes back via the "Back to product
    // entry" button on that page, which lands on ?restore_product=1 here.
    const openManufacturerBtn = document.getElementById('open-manufacturer-master-btn');
    if (openManufacturerBtn) {
        openManufacturerBtn.addEventListener('click', () => {
            const draft = buildProductDraftFromForm();
            persistProductDraft(draft);
            window.location.href = HTML_FILES.MANUFACTURER_MANAGEMENT + '?return_to_product=1';
        });
    }

    // Toggle disabled items button
    document.getElementById('toggle-disabled-btn').addEventListener('click', () => {
        showDisabledItems = !showDisabledItems;
        updateToggleButton();
        loadProducts();
    });

    // Live-clear validation errors as the user edits
    const productNameInput = document.getElementById('product-name');
    const productMemoInput = document.getElementById('product-memo');
    productNameInput?.addEventListener('input', () => clearValidationError(productNameInput));
    productMemoInput?.addEventListener('input', () => clearValidationError(productMemoInput));

    // Live character counters (kept in sync with backend chars().count())
    if (productNameInput) attachCharCounter(productNameInput, MAX_NAME_LEN);
    if (productMemoInput) attachCharCounter(productMemoInput, MAX_MEMO_LEN);
}

function openModal(mode, data = null) {
    productModal.open(mode, data);
}

function openDeleteModal(product) {
    deleteModal.open('delete', product);
}

function clearErrors() {
    document.querySelectorAll('.error-message').forEach(el => {
        el.textContent = '';
    });
}

function updateToggleButton() {
    const btn = document.getElementById('toggle-disabled-btn');
    if (showDisabledItems) {
        btn.setAttribute('data-i18n', 'common.hide_disabled');
        btn.textContent = i18n.t('common.hide_disabled');
    } else {
        btn.setAttribute('data-i18n', 'common.show_disabled');
        btn.textContent = i18n.t('common.show_disabled');
    }
}

async function loadManufacturers() {
    try {
        console.log('Loading manufacturers');
        manufacturers = await invoke('get_manufacturers', {
            includeDisabled: false
        });
        console.log('Loaded manufacturers:', manufacturers);
    } catch (error) {
        console.error('Failed to load manufacturers:', error);
        // Don't block the page, but show warning
        console.warn('Manufacturer list will be empty');
        manufacturers = [];
    }
}

function populateManufacturerDropdown() {
    const select = document.getElementById('product-manufacturer');
    select.innerHTML = '';

    // Add empty option
    const emptyOption = document.createElement('option');
    emptyOption.value = '';
    emptyOption.textContent = i18n.t('product_mgmt.manufacturer_none');
    select.appendChild(emptyOption);

    // Add manufacturer options
    manufacturers.forEach(manufacturer => {
        const option = document.createElement('option');
        option.value = manufacturer.manufacturer_id;
        option.textContent = manufacturer.manufacturer_name;
        select.appendChild(option);
    });
}

async function loadProducts() {
    const loading = document.getElementById('loading');
    const table = document.getElementById('products-table');

    try {
        loading.style.display = 'block';
        table.style.display = 'none';

        console.log('Loading products, includeDisabled:', showDisabledItems);
        products = await invoke('get_products', {
            includeDisabled: showDisabledItems
        });
        console.log('Loaded products:', products);

        renderProducts();

        loading.style.display = 'none';
        table.style.display = 'table';
    } catch (error) {
        console.error('Failed to load products:', error);
        loading.textContent = i18n.t('product_mgmt.failed_to_load');
    }
}

function renderProducts() {
    const tbody = document.getElementById('products-tbody');
    tbody.innerHTML = '';

    if (products.length === 0) {
        const row = tbody.insertRow();
        const cell = row.insertCell();
        cell.colSpan = 4;
        cell.style.textAlign = 'center';
        cell.style.padding = '20px';
        cell.style.color = '#999';
        cell.setAttribute('data-i18n', 'product_mgmt.no_data');
        cell.textContent = i18n.t('product_mgmt.no_data');
        return;
    }

    products.forEach(product => {
        const row = tbody.insertRow();

        // Apply styling for disabled items
        const isDisabled = product.is_disabled === 1;
        if (isDisabled) {
            row.style.backgroundColor = '#6c757d';  // Medium gray background
            // Note: No opacity - keeps buttons clearly visible
        }

        // Product Name
        const nameCell = row.insertCell();
        if (isDisabled) {
            // Add [非表示] badge for disabled items
            const badge = `<span style="color: #ffc107; font-weight: bold; margin-left: 8px;">[${i18n.t('common.disabled_label')}]</span>`;
            nameCell.innerHTML = `<span style="color: #ffffff;">${escapeHtml(product.product_name)}</span>${badge}`;
        } else {
            nameCell.textContent = product.product_name;
        }

        // Manufacturer
        const manufacturerCell = row.insertCell();
        manufacturerCell.textContent = product.manufacturer_name || i18n.t('product_mgmt.manufacturer_none');
        if (isDisabled) {
            manufacturerCell.style.color = '#ffffff';  // White text for disabled items
        } else {
            manufacturerCell.style.color = product.manufacturer_name ? '#212529' : '#999';
        }

        // Memo
        const memoCell = row.insertCell();
        memoCell.textContent = product.memo || '-';
        if (isDisabled) {
            memoCell.style.color = '#ffffff';  // White text for disabled items
        } else {
            memoCell.style.color = product.memo ? '#212529' : '#999';
        }

        // Actions
        const actionsCell = row.insertCell();
        const actionsDiv = document.createElement('div');
        actionsDiv.className = 'action-buttons';

        // Edit button
        const editBtn = document.createElement('button');
        editBtn.className = 'btn-small btn-edit';
        editBtn.setAttribute('data-i18n', 'common.edit');
        editBtn.textContent = i18n.t('common.edit');
        editBtn.addEventListener('click', () => {
            openModal('edit', product);
        });
        actionsDiv.appendChild(editBtn);

        // Delete button
        const deleteBtn = document.createElement('button');
        deleteBtn.className = 'btn-small btn-delete';
        deleteBtn.setAttribute('data-i18n', 'common.delete');
        deleteBtn.textContent = i18n.t('common.delete');
        deleteBtn.addEventListener('click', () => {
            openDeleteModal(product);
        });
        actionsDiv.appendChild(deleteBtn);
        
        actionsCell.appendChild(actionsDiv);
    });
}

async function saveProduct() {
    clearErrors();

    const productNameInput = document.getElementById('product-name');
    const productMemoInput = document.getElementById('product-memo');
    const manufacturerIdValue = document.getElementById('product-manufacturer').value;
    const manufacturerId = manufacturerIdValue ? parseInt(manufacturerIdValue) : null;
    const isDisabled = document.getElementById('product-is-disabled').checked ? 1 : 0;
    // Read before the save: closing the window while it runs resets the form.
    const savedName = productNameInput.value.trim();

    const result = await saveMasterEntry({
        nameInput: productNameInput,
        memoInput: productMemoInput,
        editingId: editingProductId,
        findInCacheById: (id) => products.find(p => p.product_id === id) || null,
        invokeAdd: (name, memo) => invoke('add_product', {
            productName: name,
            manufacturerId,
            memo,
            isDisabled: isDisabled === 1 ? isDisabled : null,
        }),
        invokeUpdate: (target, name, memo) => invoke('update_product', {
            productId: editingProductId,
            productName: name,
            manufacturerId,
            memo,
            displayOrder: target.display_order,
            isDisabled,
        }),
        i18nPrefix: 'product_mgmt',
        nameFieldI18nKey: 'product_mgmt.name',
        memoFieldI18nKey: 'product_mgmt.memo',
        nameMaxLen: MAX_NAME_LEN,
        memoMaxLen: MAX_MEMO_LEN,
        onNotFoundBeforeInvoke: async () => {
            showToast(i18n.t('product_mgmt.not_found'), { variant: 'error' });
            await loadProducts();
        },
    });

    if (result.mode === 'skip') {
        return;
    }

    // Save succeeded: failures past this point (detail-draft link, list
    // reload) must not be reported as a failed save.
    // PR13 (Fable-5 D10): `linkNewProductToDraft` (sessionStorage +
    // read-only search_products_by_name) and `loadProducts` (products
    // array reassignment) are independent and each self-handles its
    // errors — running them concurrently halves the wait before the
    // Modal auto-close without any behavioural change.
    const tasks = [loadProducts()];
    if (result.mode === 'add' && returnToTransactionId) {
        // If this add was triggered by the detail-jump flow, look up the
        // new product by name and stamp its id into the persisted draft
        // so the user returns to the detail modal with the new master
        // entry already selected (canonicalizing the item name too).
        tasks.push(linkNewProductToDraft(savedName));
    }
    await Promise.all(tasks);
}

// Snapshot the product modal's current inputs so the user can step out to
// manufacturer-management and come back to a pre-filled product modal. We
// carry return_to_transaction_id forward so the eventual "Back to detail
// entry" path still works two hops down.
// Reopen the modal the draft came from: an edit goes back to editing the
// same product. It used to always reopen as "Add", so saving re-added the
// edited product (a duplicate-name error, or a second master row when it had
// been renamed) (latent-scan2 M2). A disabled product is not in the list
// cache unless disabled items are shown, so it is fetched again.
async function reopenProductModalForDraft(draft) {
    const id = draft.editing_product_id;
    if (id == null) {
        openModal('add');
        return;
    }
    let product = products.find(p => p.product_id === id);
    if (!product) {
        const all = await invoke('get_products', { includeDisabled: true });
        product = (all || []).find(p => p.product_id === id);
        if (product) products.push(product);
    }
    if (product) {
        openModal('edit', product);
    } else {
        // Deleted meanwhile: keep the user's input as a new product.
        showToast(i18n.t('product_mgmt.not_found'), { variant: 'error' });
        openModal('add');
    }
}

function buildProductDraftFromForm() {
    return {
        editing_product_id: editingProductId,
        product_name: document.getElementById('product-name')?.value || '',
        manufacturer_id: document.getElementById('product-manufacturer')?.value || '',
        memo: document.getElementById('product-memo')?.value || '',
        is_disabled: !!document.getElementById('product-is-disabled')?.checked,
        return_to_transaction_id: returnToTransactionId,
    };
}

function persistProductDraft(draft) {
    sessionStorage.setItem(PRODUCT_DRAFT_KEY, JSON.stringify(draft));
}

function consumeProductDraft() {
    const raw = sessionStorage.getItem(PRODUCT_DRAFT_KEY);
    if (!raw) return null;
    try {
        return JSON.parse(raw);
    } catch (e) {
        console.error('Failed to parse product draft, discarding', e);
        sessionStorage.removeItem(PRODUCT_DRAFT_KEY);
        return null;
    }
}

function clearProductDraft() {
    sessionStorage.removeItem(PRODUCT_DRAFT_KEY);
}

// Update the in-flight detail draft so the user resumes with the newly
// registered product selected. Best-effort: any error here just leaves the
// draft as-is — the user can still come back and pick the product manually
// from the autocomplete.
async function linkNewProductToDraft(productName) {
    try {
        const raw = sessionStorage.getItem(DETAIL_DRAFT_KEY);
        if (!raw) return;
        const candidates = await invoke('search_products_by_name', { query: productName });
        // Link only the product just saved. The search is a partial match,
        // so any other candidate is a different product (latent-audit L17).
        const match = (candidates || []).find(c => c.product_name === productName);
        if (!match) return;
        const draft = JSON.parse(raw);
        draft.selected_product_id = match.product_id;
        draft.item_name = match.product_name;
        sessionStorage.setItem(DETAIL_DRAFT_KEY, JSON.stringify(draft));
    } catch (e) {
        console.warn('Could not link new product to detail draft:', e);
    }
}

/// Delete a product. Returns `true` on success (the confirmation
/// modal should close) or `false` on failure (the modal stays open
/// so the user can retry). PR13 (Fable-5 D8) replaced the old
/// throw-into-empty-catch pattern with an explicit boolean return
/// so the caller reads as `if (await deleteProduct(id)) modal.close()`.
async function deleteProduct(productId) {
    try {
        await invoke('delete_product', {
            productId: productId
        });
        console.log('Product deleted successfully');
        await loadProducts();
        return true;
    } catch (error) {
        console.error('Failed to delete product:', error);
        // Delete-lock (master-delete-lock PR): reject-with-guidance when
        // any transaction detail still names this product.
        if (error?.code === API_ERROR_CODES.IN_USE) {
            showToast(i18n.t('product_mgmt.delete_in_use'), { variant: 'error' });
        } else {
            showToast(i18n.t('product_mgmt.failed_to_delete') + ': ' + formatApiError(error), { variant: 'error' });
        }
        return false;
    }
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

        const dropdownItems = fileDropdown.querySelectorAll('.dropdown-item');
        dropdownItems[0]?.addEventListener('click', () => {
            window.location.href = HTML_FILES.INDEX;
            fileDropdown.classList.remove('show');
        });
        dropdownItems[1]?.addEventListener('click', () => {
            fileDropdown.classList.remove('show');
            handleLogout();
        });
        dropdownItems[2]?.addEventListener('click', () => {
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


