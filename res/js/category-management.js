import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { confirmDialog } from './confirm-dialog.js';
import { setupLanguageMenu, setupLanguageMenuHandlers } from './language-menu.js';
import { setupIndicators } from './indicators.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers } from './font-size.js';
import { fitWindowToScreen } from './window-fit.js';
import { Modal } from './modal.js';
import { HTML_FILES } from './html-files.js';
import { getCurrentSessionUser, isSessionAuthenticated } from './session.js';
import { createMenuBar, handleLogout, handleQuit } from './menu.js';
import { showValidationError, clearValidationError, showMaxLengthError, attachCharCounter } from './validation-display.js';
import { showToast } from './toast.js';
import { MAX_I18N_NAME_LEN } from './consts.js';
import { escapeHtml } from './escape-html.js';
import { mapMasterErrorCode, API_ERROR_CODES, formatApiError } from './master-crud.js';

// Category level constants
const LEVEL_CATEGORY1 = 1;
const LEVEL_CATEGORY2 = 2;
const LEVEL_CATEGORY3 = 3;

let categories = [];
let expandedCategories = new Set();
let currentUserId = null;
let currentUserRole = null;

// Modal instances
let category2Modal;
let category3Modal;

console.log('category-management.js loaded');

// Track if mouse is being used for interaction
let isMouseActive = false;

document.addEventListener('DOMContentLoaded', async function() {
    
    // Create menu bar
    createMenuBar('management');
    console.log('[DOMContentLoaded] DOM loaded');
    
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
    i18n.updateUI();
    
    // Setup menu handlers
    console.log('[DOMContentLoaded] Setting up menu handlers');
    setupMenuHandlers();
    
    // Setup language and font size menus
    console.log('[DOMContentLoaded] Setting up language menu');
    await setupLanguageMenu(loadCategories);
    setupLanguageMenuHandlers();
    
    console.log('[DOMContentLoaded] Setting up font size menu');
    setupFontSizeMenuHandlers();
    await setupFontSizeMenu();
    setupFontSizeModalHandlers();
    await applyFontSize();
    
    // Setup modal handlers
    console.log('[DOMContentLoaded] Setting up modal handlers');
    initModals();
    setupModalHandlers();
    
    // Setup form indicators
    setupIndicators();
    
    // Setup custom validation messages
    setupCustomValidationMessages();
    
    // Load categories
    console.log('[DOMContentLoaded] Loading categories');
    await loadCategories();
    
    // Wait for rendering to complete before adjusting window size
    await new Promise(resolve => {
        requestAnimationFrame(() => {
            requestAnimationFrame(resolve);
        });
    });
    
    console.log('[DOMContentLoaded] Fitting window to monitor');
    await fitWindowToScreen();
    
    // Setup hover/focus management
    setupFocusHoverManagement();
    
    console.log('[DOMContentLoaded] Initialization complete');
});

function initModals() {
    // Wire bounded-field counters + live error clearing for all 6 i18n name
    // inputs (cat1/cat2/cat3 × ja/en). Counters survive multiple modal
    // open/close cycles thanks to attachCharCounter's idempotent guard.
    setupCategoryNameCounters();

    // Initialize Category2 Modal
    category2Modal = new Modal('category2-modal', {
        formId: 'category2-form',
        closeButtonId: 'category2-modal-close',
        cancelButtonId: 'category2-cancel',
        saveButtonId: 'category2-save',
        onOpen: (mode, data) => {
            const title = document.getElementById('category2-modal-title');
            const parentNameField = document.getElementById('category2-parent-name');
            const nameJaField = document.getElementById('category2-name-ja');
            const nameEnField = document.getElementById('category2-name-en');

            // Set title
            title.textContent = mode === 'add' ?
                i18n.t('category_mgmt.add_category2') :
                i18n.t('category_mgmt.edit_category2');

            // Find parent category name
            const parentCategory = categories.find(cat => cat.category1.category1_code === data.category1Code);
            const parentName = parentCategory ? parentCategory.category1.category1_name_i18n : data.category1Code;
            parentNameField.value = parentName;

            // Set values for edit mode
            if (mode === 'edit') {
                nameJaField.value = data.nameJa || '';
                nameEnField.value = data.nameEn || '';
            } else {
                nameJaField.value = '';
                nameEnField.value = '';
            }

            // Clear validation errors and refresh counters after programmatic value changes.
            clearValidationError(nameJaField);
            clearValidationError(nameEnField);
            nameJaField.dispatchEvent(new Event('input'));
            nameEnField.dispatchEvent(new Event('input'));
        },
        onSave: async (formData) => {
            await handleCategory2Save(formData);
        }
    });
    
    // Initialize Category3 Modal
    category3Modal = new Modal('category3-modal', {
        formId: 'category3-form',
        closeButtonId: 'category3-modal-close',
        cancelButtonId: 'category3-cancel',
        saveButtonId: 'category3-save',
        onOpen: (mode, data) => {
            const title = document.getElementById('category3-modal-title');
            const parentNameField = document.getElementById('category3-parent-name');
            const nameJaField = document.getElementById('category3-name-ja');
            const nameEnField = document.getElementById('category3-name-en');

            // Set title
            title.textContent = mode === 'add' ?
                i18n.t('category_mgmt.add_category3') :
                i18n.t('category_mgmt.edit_category3');

            // Find parent category name
            let parentName = data.category2Code;
            const parentCategory1 = categories.find(cat => cat.category1.category1_code === data.category1Code);
            if (parentCategory1) {
                const parentCategory2 = parentCategory1.children.find(cat => cat.category2.category2_code === data.category2Code);
                if (parentCategory2) {
                    parentName = parentCategory2.category2.category2_name_i18n;
                }
            }
            parentNameField.value = parentName;

            // Set values for edit mode
            if (mode === 'edit') {
                nameJaField.value = data.nameJa || '';
                nameEnField.value = data.nameEn || '';
            } else {
                nameJaField.value = '';
                nameEnField.value = '';
            }

            // Clear validation errors and refresh counters after programmatic value changes.
            clearValidationError(nameJaField);
            clearValidationError(nameEnField);
            nameJaField.dispatchEvent(new Event('input'));
            nameEnField.dispatchEvent(new Event('input'));
        },
        onSave: async (formData) => {
            await handleCategory3Save(formData);
        }
    });
}

function setupCategoryNameCounters() {
    const ids = [
        'category1-name-ja', 'category1-name-en',
        'category2-name-ja', 'category2-name-en',
        'category3-name-ja', 'category3-name-en',
    ];
    for (const id of ids) {
        const el = document.getElementById(id);
        if (!el) continue;
        attachCharCounter(el, MAX_I18N_NAME_LEN);
        el.addEventListener('input', () => clearValidationError(el));
    }
}


function setupMenuHandlers() {
    const fileMenu = document.getElementById('file-menu');
    const fileDropdown = document.getElementById('file-dropdown');
    
    if (fileMenu && fileDropdown) {
        // The toggle may already be wired by menu.js; the items are only wired here
        if (fileMenu.dataset.initialized !== 'true') {
            fileMenu.addEventListener('click', function(e) {
                e.stopPropagation();
                const isShown = fileDropdown.classList.contains('show');

                document.querySelectorAll('.dropdown').forEach(d => {
                    if (d !== fileDropdown) {
                        d.classList.remove('show');
                    }
                });

                fileDropdown.classList.toggle('show', !isShown);
            });

            fileDropdown.addEventListener('click', function(e) {
                e.stopPropagation();
            });

            fileMenu.dataset.initialized = 'true';
        }
        
        // Back to main
        const backToMainItem = fileDropdown.querySelector('.dropdown-item:nth-child(1)');
        if (backToMainItem) {
            backToMainItem.addEventListener('click', function() {
                window.location.href = HTML_FILES.INDEX;
            });
        }
        
        // Logout
        const logoutItem = fileDropdown.querySelector('.dropdown-item:nth-child(3)');
        if (logoutItem) {
            logoutItem.addEventListener('click', function() {
                fileDropdown.classList.remove('show');
                handleLogout();
            });
        }
        
        // Quit
        const quitItem = fileDropdown.querySelector('.dropdown-item:nth-child(4)');
        if (quitItem) {
            quitItem.addEventListener('click', function() {
                fileDropdown.classList.remove('show');
                handleQuit();
            });
        }
    }
    
    // Global click handler to close dropdowns
    if (!document.body.dataset.globalClickHandlerInitialized) {
        document.addEventListener('click', function() {
            document.querySelectorAll('.dropdown').forEach(d => {
                d.classList.remove('show');
            });
        });
        document.body.dataset.globalClickHandlerInitialized = 'true';
    }
}


function setupModalHandlers() {
    // Category1 modal handlers (not yet migrated to Modal class)
    setupCategory1ModalHandlers();
    
    // Note: Category2 and Category3 modals now use Modal class instances
    // initialized in initModals()
    
    // Add category1 button (if exists)
    const addCategory1Btn = document.getElementById('add-category1-btn');
    if (addCategory1Btn) {
        addCategory1Btn.addEventListener('click', () => openCategory1Modal());
    }
}

function setupCategory1ModalHandlers() {
    const modal = document.getElementById('category1-modal');
    const closeBtn = document.getElementById('category1-modal-close');
    const cancelBtn = document.getElementById('category1-cancel');
    const saveBtn = document.getElementById('category1-save');
    
    const closeModal = () => {
        modal.classList.add('hidden');
    };
    
    if (closeBtn) closeBtn.addEventListener('click', closeModal);
    if (cancelBtn) cancelBtn.addEventListener('click', closeModal);
    if (saveBtn) saveBtn.addEventListener('click', handleCategory1Save);
}

async function loadCategories() {
    try {
        const treeContainer = document.getElementById('category-tree');
        treeContainer.innerHTML = '<div class="loading" data-i18n="common.loading">Loading...</div>';
        i18n.updateUI();

        // Get current language
        const currentLang = i18n.getCurrentLanguage();

        console.log('Loading categories with params:', { langCode: currentLang });

        // Fetch categories from backend
        categories = await invoke('get_category_tree_all_with_lang', {
            langCode: currentLang
        });

        console.log('Loaded categories:', categories);

        renderCategoryTree();
    } catch (error) {
        console.error('Failed to load categories:', error);
        const treeContainer = document.getElementById('category-tree');
        treeContainer.innerHTML = '<div class="error">Failed to load categories: ' + escapeHtml(formatApiError(error)) + '</div>';
    }
}


function renderCategoryTree() {
    const treeContainer = document.getElementById('category-tree');
    treeContainer.innerHTML = '';
    
    if (categories.length === 0) {
        treeContainer.innerHTML = '<div class="empty-message" data-i18n="category_mgmt.no_categories">No categories found.</div>';
        i18n.updateUI();
        return;
    }
    
    categories.forEach((cat1, index) => {
        const element = renderCategory1(cat1, index, categories.length);
        treeContainer.appendChild(element);
    });
}

function renderCategory1(categoryTree, index, total) {
    const category = categoryTree.category1;
    const isExpanded = expandedCategories.has(`cat1-${category.category1_code}`);
    const hasChildren = categoryTree.children && categoryTree.children.length > 0;
    
    const div = document.createElement('div');
    div.className = 'category-item category-level-1';
    div.dataset.categoryCode = category.category1_code;
    div.dataset.level = '1';
    
    // Use i18n name if available, fallback to base name
    const categoryName = category.category1_name_i18n || category.category1_name;
    
    div.innerHTML = `
        <div class="category-header">
            <span class="expand-icon ${hasChildren ? (isExpanded ? 'expanded expandable' : 'collapsed expandable') : 'empty'}" data-category-code="${escapeHtml(category.category1_code)}"></span>
            <span class="category-name ${hasChildren ? 'expandable' : ''}">${escapeHtml(categoryName)}</span>
            <span class="category-order">${i18n.t('category_mgmt.order')}: ${category.display_order}</span>
            <div class="category-actions">
                <button class="btn-icon btn-add" data-action="add-child" data-category-code="${escapeHtml(category.category1_code)}" data-category1-code="${escapeHtml(category.category1_code)}" data-level="1">
                    ${i18n.t('category_mgmt.add_sub')}
                </button>
            </div>
        </div>
    `;
    
    // Add event listeners
    const expandIcon = div.querySelector('.expand-icon');
    const categoryNameElem = div.querySelector('.category-name');
    
    if (expandIcon && hasChildren) {
        expandIcon.addEventListener('click', () => toggleCategory(`cat1-${category.category1_code}`));
    }
    
    if (categoryNameElem && hasChildren) {
        categoryNameElem.addEventListener('dblclick', () => toggleCategory(`cat1-${category.category1_code}`));
    }
    
    // Add action button event listeners
    addActionListeners(div);
    
    // Render children
    if (hasChildren) {
        const childrenDiv = document.createElement('div');
        childrenDiv.className = `category-children ${isExpanded ? '' : 'collapsed'}`;
        childrenDiv.id = `cat1-${category.category1_code}-children`;
        
        const visible = visibleSiblings(categoryTree.children, (c) => c.category2);
        categoryTree.children.forEach((cat2Tree) => {
            const childElement = renderCategory2(cat2Tree, category.category1_code, visible.indexOf(cat2Tree), visible.length);
            childrenDiv.appendChild(childElement);
        });
        
        div.appendChild(childrenDiv);
    }
    
    return div;
}

// ↑/↓ only move among visible siblings (the backend skips hidden ones), so
// the first / last visible row gets its button disabled (scan2-M5).
function visibleSiblings(children, categoryOf) {
    return children.filter((c) => categoryOf(c).is_disabled !== 1);
}

function renderCategory2(cat2Tree, parent1Code, index, total) {
    const category = cat2Tree.category2;
    const isExpanded = expandedCategories.has(`cat2-${category.category2_code}`);
    const hasChildren = cat2Tree.children && cat2Tree.children.length > 0;
    const isDisabled = category.is_disabled === 1;

    const div = document.createElement('div');
    div.className = `category-item category-level-2${isDisabled ? ' category-disabled' : ''}`;
    div.dataset.categoryCode = category.category2_code;
    div.dataset.category1Code = category.category1_code;
    div.dataset.level = '2';

    const categoryName = category.category2_name_i18n || category.category2_name;

    if (isDisabled) {
        div.innerHTML = `
            <div class="category-header">
                <span class="expand-icon empty"></span>
                <span class="category-name disabled-name">${escapeHtml(categoryName)}</span>
                <span class="category-badge-hidden">${i18n.t('category_mgmt.hidden')}</span>
                <div class="category-actions">
                    <button class="btn-icon btn-show" data-action="show" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(category.category2_code)}" data-level="2">
                        ${i18n.t('common.show')}
                    </button>
                </div>
            </div>
        `;
    } else {
        div.innerHTML = `
            <div class="category-header">
                <span class="expand-icon ${hasChildren ? (isExpanded ? 'expanded expandable' : 'collapsed expandable') : 'empty'}" data-category-code="${escapeHtml(category.category2_code)}"></span>
                <span class="category-name ${hasChildren ? 'expandable' : ''}">${escapeHtml(categoryName)}</span>
                <span class="category-order">${i18n.t('category_mgmt.order')}: ${category.display_order}</span>
                <div class="category-actions">
                    <button class="btn-icon btn-add" data-action="add-child" data-category-code="${escapeHtml(category.category2_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(category.category2_code)}" data-level="2">
                        ${i18n.t('category_mgmt.add_sub')}
                    </button>
                    <button class="btn-icon btn-edit" data-action="edit" data-category-code="${escapeHtml(category.category2_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(category.category2_code)}" data-level="2">
                        ${i18n.t('common.edit')}
                    </button>
                    <button class="btn-icon btn-up" data-action="move-up" data-category-code="${escapeHtml(category.category2_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(category.category2_code)}" data-level="2" ${index === 0 ? 'disabled' : ''}>
                        ↑
                    </button>
                    <button class="btn-icon btn-down" data-action="move-down" data-category-code="${escapeHtml(category.category2_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(category.category2_code)}" data-level="2" ${index === total - 1 ? 'disabled' : ''}>
                        ↓
                    </button>
                    <button class="btn-icon btn-hide" data-action="hide" data-category-code="${escapeHtml(category.category2_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(category.category2_code)}" data-level="2" data-has-children="${hasChildren}">
                        ${i18n.t('common.hide')}
                    </button>
                </div>
            </div>
        `;
    }
    
    // Add event listeners
    const expandIcon = div.querySelector('.expand-icon');
    const categoryNameElem = div.querySelector('.category-name');
    
    if (expandIcon && hasChildren) {
        expandIcon.addEventListener('click', () => toggleCategory(`cat2-${category.category2_code}`));
    }
    
    if (categoryNameElem && hasChildren) {
        categoryNameElem.addEventListener('dblclick', () => toggleCategory(`cat2-${category.category2_code}`));
    }
    
    addActionListeners(div);
    
    // Render children (skip for disabled categories)
    if (hasChildren && !isDisabled) {
        const childrenDiv = document.createElement('div');
        childrenDiv.className = `category-children ${isExpanded ? '' : 'collapsed'}`;
        childrenDiv.id = `cat2-${category.category2_code}-children`;

        const visible = visibleSiblings(cat2Tree.children, (c) => c);
        cat2Tree.children.forEach((cat3) => {
            const childElement = renderCategory3(cat3, parent1Code, category.category2_code, visible.indexOf(cat3), visible.length);
            childrenDiv.appendChild(childElement);
        });

        div.appendChild(childrenDiv);
    }

    return div;
}

function renderCategory3(category, parent1Code, parent2Code, index, total) {
    const isDisabled = category.is_disabled === 1;

    const div = document.createElement('div');
    div.className = `category-item category-level-3${isDisabled ? ' category-disabled' : ''}`;
    div.dataset.categoryCode = category.category3_code;
    div.dataset.category1Code = parent1Code;
    div.dataset.category2Code = parent2Code;
    div.dataset.level = '3';

    const categoryName = category.category3_name_i18n || category.category3_name;

    if (isDisabled) {
        div.innerHTML = `
            <div class="category-header">
                <span class="expand-icon empty"></span>
                <span class="category-name disabled-name">${escapeHtml(categoryName)}</span>
                <span class="category-badge-hidden">${i18n.t('category_mgmt.hidden')}</span>
                <div class="category-actions">
                    <button class="btn-icon btn-show" data-action="show" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(parent2Code)}" data-category3-code="${escapeHtml(category.category3_code)}" data-level="3">
                        ${i18n.t('common.show')}
                    </button>
                </div>
            </div>
        `;
    } else {
        div.innerHTML = `
            <div class="category-header">
                <span class="expand-icon empty"></span>
                <span class="category-name">${escapeHtml(categoryName)}</span>
                <span class="category-order">${i18n.t('category_mgmt.order')}: ${category.display_order}</span>
                <div class="category-actions">
                    <button class="btn-icon btn-edit" data-action="edit" data-category-code="${escapeHtml(category.category3_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(parent2Code)}" data-category3-code="${escapeHtml(category.category3_code)}" data-level="3">
                        ${i18n.t('common.edit')}
                    </button>
                    <button class="btn-icon btn-up" data-action="move-up" data-category-code="${escapeHtml(category.category3_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(parent2Code)}" data-category3-code="${escapeHtml(category.category3_code)}" data-level="3" ${index === 0 ? 'disabled' : ''}>
                        ↑
                    </button>
                    <button class="btn-icon btn-down" data-action="move-down" data-category-code="${escapeHtml(category.category3_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(parent2Code)}" data-category3-code="${escapeHtml(category.category3_code)}" data-level="3" ${index === total - 1 ? 'disabled' : ''}>
                        ↓
                    </button>
                    <button class="btn-icon btn-hide" data-action="hide" data-category-code="${escapeHtml(category.category3_code)}" data-category1-code="${escapeHtml(parent1Code)}" data-category2-code="${escapeHtml(parent2Code)}" data-category3-code="${escapeHtml(category.category3_code)}" data-level="3">
                        ${i18n.t('common.hide')}
                    </button>
                </div>
            </div>
        `;
    }

    addActionListeners(div);

    return div;
}

function addActionListeners(element) {
    const buttons = element.querySelectorAll('[data-action]');
    buttons.forEach(btn => {
        btn.addEventListener('click', async (e) => {
            e.stopPropagation();
            const action = btn.dataset.action;
            const level = parseInt(btn.dataset.level);
            const category1Code = btn.dataset.category1Code;
            const category2Code = btn.dataset.category2Code;
            const category3Code = btn.dataset.category3Code;
            
            // Get the appropriate category code based on level
            const categoryCode = level === LEVEL_CATEGORY3 ? category3Code : (level === LEVEL_CATEGORY2 ? category2Code : btn.dataset.categoryCode);
            
            switch (action) {
                case 'add-child':
                    openAddChildModal(categoryCode, category1Code, category2Code, level);
                    break;
                case 'edit':
                    openEditModal(categoryCode, category1Code, category2Code, level);
                    break;
                case 'move-up':
                    await moveCategoryUp(categoryCode, category1Code, category2Code, level);
                    break;
                case 'move-down':
                    await moveCategoryDown(categoryCode, category1Code, category2Code, level);
                    break;
                case 'hide':
                    await hideCategory(category1Code, category2Code, category3Code, level, btn.dataset.hasChildren === 'true');
                    break;
                case 'show':
                    await showCategory(category1Code, category2Code, category3Code, level);
                    break;
            }
        });
    });
}

function toggleCategory(categoryKey) {
    if (expandedCategories.has(categoryKey)) {
        expandedCategories.delete(categoryKey);
    } else {
        expandedCategories.add(categoryKey);
    }
    renderCategoryTree();
}

function openCategory1Modal(category = null) {
    const modal = document.getElementById('category1-modal');
    const title = document.getElementById('category1-modal-title');
    const form = document.getElementById('category1-form');
    
    if (category) {
        title.textContent = i18n.t('category_mgmt.edit_category1');
        document.getElementById('category1-id').value = category.id;
        document.getElementById('category1-name-ja').value = category.name_ja;
        document.getElementById('category1-name-en').value = category.name_en;
        document.getElementById('category1-order').value = category.display_order;
    } else {
        title.textContent = i18n.t('category_mgmt.add_category1');
        form.reset();
        document.getElementById('category1-id').value = '';
        document.getElementById('category1-order').value = categories.length + 1;
    }
    
    modal.classList.remove('hidden');
}

function openAddChildModal(parentCategoryCode, category1Code, category2Code, parentLevel) {
    console.log('Open add child modal', {parentCategoryCode, category1Code, category2Code, parentLevel});
    
    if (parentLevel === LEVEL_CATEGORY1) {
        // Add category2 under category1
        openCategory2Modal('add', category1Code || parentCategoryCode);
    } else if (parentLevel === LEVEL_CATEGORY2) {
        // Add category3 under category2
        openCategory3Modal('add', category1Code, category2Code || parentCategoryCode);
    }
}

function openCategory2Modal(mode, category1Code) {
    category2Modal.open(mode, { category1Code });
}

function openCategory3Modal(mode, category1Code, category2Code) {
    category3Modal.open(mode, { category1Code, category2Code });
}

async function openEditModal(categoryCode, category1Code, category2Code, level) {
    console.log('Open edit modal for category:', categoryCode, 'level:', level);
    
    try {
        if (level === LEVEL_CATEGORY2) {
            // Fetch category2 data from backend
            const categoryData = await invoke('get_category2_for_edit', {
                category1Code: category1Code,
                category2Code: categoryCode
            });
            
            console.log('Category2 data from backend:', categoryData);
            
            // Open modal with data
            category2Modal.open('edit', {
                category1Code: category1Code,
                category2Code: categoryCode,
                nameJa: categoryData.name_ja || '',
                nameEn: categoryData.name_en || ''
            });
        } else if (level === LEVEL_CATEGORY3) {
            // Fetch category3 data from backend
            const categoryData = await invoke('get_category3_for_edit', {
                category1Code: category1Code,
                category2Code: category2Code,
                category3Code: categoryCode
            });
            
            console.log('Category3 data from backend:', categoryData);
            
            // Open modal with data
            category3Modal.open('edit', {
                category1Code: category1Code,
                category2Code: category2Code,
                category3Code: categoryCode,
                nameJa: categoryData.name_ja || '',
                nameEn: categoryData.name_en || ''
            });
        }
    } catch (error) {
        console.error('Failed to load category data for edit:', error);

        // Concurrent removal from another window: show the dedicated
        // not_found toast and refresh the tree so the stale row disappears.
        // Matches the Shop/Product/Manufacturer master-audit contract.
        // Keys off the stable `err.code` returned by ApiError; the legacy
        // substring inspection is retained as a fallback for any Tauri
        // path not yet migrated to Result<T, ApiError>.
        const isBackendNotFound = error !== null
            && typeof error === 'object'
            && error.code === API_ERROR_CODES.NOT_FOUND;
        if (isBackendNotFound || String(error).includes('not found')) {
            showToast(i18n.t('category_mgmt.not_found'), { variant: 'error' });
            await loadCategories();
            return;
        }

        const errorMsg = i18n.t('category_mgmt.error_load_category');
        const errorElement = document.getElementById('error-message');
        if (errorElement) {
            errorElement.textContent = errorMsg + ': ' + formatApiError(error);
            errorElement.style.display = 'block';
        }
    }
}

async function handleCategory1Save() {
    // TODO: Implement save logic
    console.log('Save category1');
}

/**
 * Route a backend save error from cat2/cat3 modals into inline field
 * messages or a toast. Tree view has TWO name inputs (ja + en), so
 * classifier `nameMessage` output is shown on BOTH fields — matching
 * the pre-existing "both empty" pattern (single-field targeting is
 * ambiguous in the tree). Also handles the backend `not_found` case by
 * reloading the tree and closing the modal, matching account /
 * shop / manufacturer / product master-audit contract (PR #99).
 *
 * Returns `true` when the error was handled as not_found (caller
 * should skip re-throw so the Modal auto-closes); `false` otherwise
 * (caller should re-throw to keep the Modal open with inline errors).
 */
async function handleCategoryModalError(error, modal, nameJaField, nameEnField, ctx) {
    const isBackendNotFound = error !== null
        && typeof error === 'object'
        && error.code === API_ERROR_CODES.NOT_FOUND;
    if (isBackendNotFound) {
        showToast(i18n.t('category_mgmt.not_found'), { variant: 'error' });
        await loadCategories();
        modal.close();
        return true;
    }

    const mapped = mapMasterErrorCode(error, {
        i18nPrefix: 'category_mgmt',
        // Category has two name fields (ja+en). The classifier only tracks
        // a single nameFieldI18nKey/nameMaxLen, so its VALIDATION-branch
        // "characters or less" wording is not routed here — we surface it
        // as a toast fallback instead. Empty-name and duplicate-name paths
        // are unaffected: both produce a nameMessage that we place on
        // both ja/en fields.
        nameFieldI18nKey: 'category_mgmt.name_ja',
        memoFieldI18nKey: 'category_mgmt.name_ja',
        nameMaxLen: MAX_I18N_NAME_LEN,
        memoMaxLen: MAX_I18N_NAME_LEN,
        actualNameLen: ctx.actualNameLen,
        actualMemoLen: 0,
    });

    if (mapped.toastMessage) {
        showToast(mapped.toastMessage, { variant: 'error' });
    }
    if (mapped.nameMessage) {
        // Tree view makes single-field inline errors ambiguous — show on both.
        showValidationError(nameJaField, mapped.nameMessage);
        showValidationError(nameEnField, mapped.nameMessage);
    }
    return false;
}

async function handleCategory2Save(formData) {
    const mode = formData.mode;
    const category1Code = formData.category1Code;
    const category2Code = formData.category2Code;

    const nameJaField = document.getElementById('category2-name-ja');
    const nameEnField = document.getElementById('category2-name-en');
    let nameJa = nameJaField.value.trim();
    let nameEn = nameEnField.value.trim();

    clearValidationError(nameJaField);
    clearValidationError(nameEnField);

    // If one is empty, copy from the other
    if (!nameJa && !nameEn) {
        // Inline display on both name fields — tree view makes toast
        // ambiguous about which row triggered the error.
        showValidationError(nameJaField, i18n.t('error.category_name_required'));
        showValidationError(nameEnField, i18n.t('error.category_name_required'));
        throw new Error('Name is required');
    }
    if (!nameJa) nameJa = nameEn;
    if (!nameEn) nameEn = nameJa;

    // Bounded-field max-length checks (mirror Rust defense in src/services/category.rs).
    if ([...nameJa].length > MAX_I18N_NAME_LEN) {
        showMaxLengthError(nameJaField, i18n.t('category_mgmt.name_ja'), MAX_I18N_NAME_LEN);
        throw new Error('Validation error: category name (ja) too long');
    }
    if ([...nameEn].length > MAX_I18N_NAME_LEN) {
        showMaxLengthError(nameEnField, i18n.t('category_mgmt.name_en'), MAX_I18N_NAME_LEN);
        throw new Error('Validation error: category name (en) too long');
    }
    
    // Disable save button and show loading state
    const saveButton = document.querySelector('#category2-modal .btn-primary');
    const originalButtonText = saveButton.textContent;
    saveButton.disabled = true;
    saveButton.textContent = await i18n.t('common.saving');
    
    try {
        if (mode === 'add') {
            await invoke('add_category2', {
                category1Code: category1Code,
                nameJa: nameJa,
                nameEn: nameEn
            });
        } else if (mode === 'edit') {
            await invoke('update_category2', {
                category1Code: category1Code,
                category2Code: category2Code,
                nameJa: nameJa,
                nameEn: nameEn
            });
        }

        // Reload categories
        await loadCategories();
    } catch (error) {
        console.error('Failed to save category2:', error);

        const handledAsNotFound = await handleCategoryModalError(
            error, category2Modal, nameJaField, nameEnField,
            { actualNameLen: Math.max([...nameJa].length, [...nameEn].length) }
        );
        if (handledAsNotFound) return;
        throw error; // Re-throw to prevent modal from closing
    } finally {
        // Always restore button state
        saveButton.disabled = false;
        saveButton.textContent = originalButtonText;
    }
}

async function handleCategory3Save(formData) {
    const mode = formData.mode;
    const category1Code = formData.category1Code;
    const category2Code = formData.category2Code;
    const category3Code = formData.category3Code;

    const nameJaField = document.getElementById('category3-name-ja');
    const nameEnField = document.getElementById('category3-name-en');
    let nameJa = nameJaField.value.trim();
    let nameEn = nameEnField.value.trim();

    clearValidationError(nameJaField);
    clearValidationError(nameEnField);

    // If one is empty, copy from the other
    if (!nameJa && !nameEn) {
        // Inline display on both name fields — tree view makes toast
        // ambiguous about which row triggered the error.
        showValidationError(nameJaField, i18n.t('error.category_name_required'));
        showValidationError(nameEnField, i18n.t('error.category_name_required'));
        throw new Error('Name is required');
    }
    if (!nameJa) nameJa = nameEn;
    if (!nameEn) nameEn = nameJa;

    // Bounded-field max-length checks (mirror Rust defense in src/services/category.rs).
    if ([...nameJa].length > MAX_I18N_NAME_LEN) {
        showMaxLengthError(nameJaField, i18n.t('category_mgmt.name_ja'), MAX_I18N_NAME_LEN);
        throw new Error('Validation error: category name (ja) too long');
    }
    if ([...nameEn].length > MAX_I18N_NAME_LEN) {
        showMaxLengthError(nameEnField, i18n.t('category_mgmt.name_en'), MAX_I18N_NAME_LEN);
        throw new Error('Validation error: category name (en) too long');
    }
    
    // Disable save button and show loading state
    const saveButton = document.querySelector('#category3-modal .btn-primary');
    const originalButtonText = saveButton.textContent;
    saveButton.disabled = true;
    saveButton.textContent = await i18n.t('common.saving');
    
    try {
        if (mode === 'add') {
            await invoke('add_category3', {
                category1Code: category1Code,
                category2Code: category2Code,
                nameJa: nameJa,
                nameEn: nameEn
            });
        } else if (mode === 'edit') {
            await invoke('update_category3', {
                category1Code: category1Code,
                category2Code: category2Code,
                category3Code: category3Code,
                nameJa: nameJa,
                nameEn: nameEn
            });
        }

        // Reload categories
        await loadCategories();
    } catch (error) {
        console.error('Failed to save category3:', error);

        const handledAsNotFound = await handleCategoryModalError(
            error, category3Modal, nameJaField, nameEnField,
            { actualNameLen: Math.max([...nameJa].length, [...nameEn].length) }
        );
        if (handledAsNotFound) return;
        throw error; // Re-throw to prevent modal from closing
    } finally {
        // Always restore button state
        saveButton.disabled = false;
        saveButton.textContent = originalButtonText;
    }
}

async function moveCategoryUp(categoryCode, category1Code, category2Code, level) {
    // Disable the button to prevent double-click
    const button = event ? event.target.closest('.btn-up') : null;
    if (button) {
        button.disabled = true;
    }
    
    try {
        if (level === LEVEL_CATEGORY2) {
            await invoke('move_category2_up', {
                category1Code: category1Code,
                category2Code: categoryCode
            });
        } else if (level === LEVEL_CATEGORY3) {
            await invoke('move_category3_up', {
                category1Code: category1Code,
                category2Code: category2Code,
                category3Code: categoryCode
            });
        }
        
        // Reload categories to reflect changes
        await loadCategories();
        
        // Scroll to the moved item
        scrollToCategory(categoryCode, level);
    } catch (error) {
        console.error('Failed to move category up:', error);
        if (!(await handleCategoryNotFound(error))) {
            showToast(i18n.t('error.category_move_failed') + ': ' + formatApiError(error), { variant: 'error' });
        }
        
        // Re-enable button on error
        if (button) {
            button.disabled = false;
        }
    }
}

async function moveCategoryDown(categoryCode, category1Code, category2Code, level) {
    // Disable the button to prevent double-click
    const button = event ? event.target.closest('.btn-down') : null;
    if (button) {
        button.disabled = true;
    }
    
    try {
        if (level === LEVEL_CATEGORY2) {
            await invoke('move_category2_down', {
                category1Code: category1Code,
                category2Code: categoryCode
            });
        } else if (level === LEVEL_CATEGORY3) {
            await invoke('move_category3_down', {
                category1Code: category1Code,
                category2Code: category2Code,
                category3Code: categoryCode
            });
        }
        
        // Reload categories to reflect changes
        await loadCategories();
        
        // Scroll to the moved item
        scrollToCategory(categoryCode, level);
    } catch (error) {
        console.error('Failed to move category down:', error);
        if (!(await handleCategoryNotFound(error))) {
            showToast(i18n.t('error.category_move_failed') + ': ' + formatApiError(error), { variant: 'error' });
        }
        
        // Re-enable button on error
        if (button) {
            button.disabled = false;
        }
    }
}

async function hideCategory(category1Code, category2Code, category3Code, level, hasChildren) {
    // Show confirmation dialog
    let confirmMessage;
    if (level === LEVEL_CATEGORY2 && hasChildren) {
        confirmMessage = i18n.t('category_mgmt.hide_confirm_with_children') ||
            'Are you sure you want to hide this category? All sub-categories will also be hidden.';
    } else {
        confirmMessage = i18n.t('category_mgmt.hide_confirm') ||
            'Are you sure you want to hide this category? It will no longer appear in selection lists.';
    }

    const confirmed = await confirmDialog({
        message: confirmMessage,
        confirmLabel: i18n.t('common.hide'),
    });
    if (!confirmed) return;

    try {
        if (level === LEVEL_CATEGORY2) {
            await invoke('disable_category2', {
                category1Code: category1Code,
                category2Code: category2Code
            });
        } else if (level === LEVEL_CATEGORY3) {
            await invoke('disable_category3', {
                category1Code: category1Code,
                category2Code: category2Code,
                category3Code: category3Code
            });
        }

        // Reload categories to reflect changes
        await loadCategories();
    } catch (error) {
        console.error('Failed to hide category:', error);

        // Target was already disabled/deleted in another window: show the
        // dedicated not_found toast and refresh the tree instead of the
        // generic hide-failure message. Keys off the stable ApiError code
        // with a legacy substring fallback for any unmigrated path.
        const isBackendNotFound = error !== null
            && typeof error === 'object'
            && error.code === API_ERROR_CODES.NOT_FOUND;
        if (isBackendNotFound || String(error).includes('not found')) {
            showToast(i18n.t('category_mgmt.not_found'), { variant: 'error' });
            await loadCategories();
            return;
        }

        showToast(i18n.t('category_mgmt.failed_to_hide') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

/**
 * Show the dedicated not_found toast and reload the tree when a category
 * action targeted a row that no longer exists (e.g. changed in another
 * window). Returns true when it handled the error. Move / show now receive
 * a structured `not_found` from the backend instead of a raw database error
 * (latent-audit L19), matching the hide flow.
 * @param {unknown} error
 * @returns {Promise<boolean>}
 */
async function handleCategoryNotFound(error) {
    const isNotFound = error !== null
        && typeof error === 'object'
        && error.code === API_ERROR_CODES.NOT_FOUND;
    if (!isNotFound) return false;
    showToast(i18n.t('category_mgmt.not_found'), { variant: 'error' });
    await loadCategories();
    return true;
}

async function showCategory(category1Code, category2Code, category3Code, level) {
    try {
        if (level === LEVEL_CATEGORY2) {
            await invoke('enable_category2', {
                category1Code: category1Code,
                category2Code: category2Code
            });
        } else if (level === LEVEL_CATEGORY3) {
            await invoke('enable_category3', {
                category1Code: category1Code,
                category2Code: category2Code,
                category3Code: category3Code
            });
        }

        // Reload categories to reflect changes
        await loadCategories();
    } catch (error) {
        console.error('Failed to show category:', error);
        if (await handleCategoryNotFound(error)) return;
        showToast(i18n.t('category_mgmt.failed_to_show') + ': ' + formatApiError(error), { variant: 'error' });
    }
}

function setupFocusHoverManagement() {
    // Add hover listeners to all interactive elements after they're rendered
    document.addEventListener('mouseover', (e) => {
        const target = e.target.closest('.btn-icon, .expand-icon.expandable');
        if (target) {
            // Only add mouse-active if hovering over a non-focused element
            const focusedElement = document.activeElement;
            if (target !== focusedElement) {
                document.body.classList.add('mouse-active');
            }
        }
    }, true);
    
    document.addEventListener('mouseout', (e) => {
        const target = e.target.closest('.btn-icon, .expand-icon.expandable');
        if (target) {
            // Check if we're not moving to another interactive element
            const relatedTarget = e.relatedTarget?.closest('.btn-icon, .expand-icon.expandable');
            if (!relatedTarget) {
                document.body.classList.remove('mouse-active');
            }
        }
    }, true);
    
    // Remove mouse-active class when using keyboard
    document.addEventListener('keydown', (e) => {
        if (e.key === 'Tab') {
            document.body.classList.remove('mouse-active');
        }
    });
}

function setupCustomValidationMessages() {
    // Set custom validation messages for required fields
    const requiredInputs = document.querySelectorAll('input[required], select[required], textarea[required]');
    
    requiredInputs.forEach(input => {
        input.addEventListener('invalid', function(e) {
            if (this.validity.valueMissing) {
                this.setCustomValidity(i18n.t('validation.required'));
            }
        });
        
        // Clear custom validity on input
        input.addEventListener('input', function() {
            this.setCustomValidity('');
        });
    });
}

function scrollToCategory(categoryCode, level) {
    // Find the category element based on level
    let selector;
    if (level === LEVEL_CATEGORY2) {
        selector = `.category-item.category-level-2[data-category-code="${categoryCode}"]`;
    } else if (level === LEVEL_CATEGORY3) {
        selector = `.category-item.category-level-3[data-category-code="${categoryCode}"]`;
    } else {
        return; // Level 1 doesn't need scrolling
    }
    
    // Wait for rendering to complete
    setTimeout(() => {
        const element = document.querySelector(selector);
        if (element) {
            // Scroll to element with smooth animation
            element.scrollIntoView({ behavior: 'smooth', block: 'center' });
            
            // Highlight the element with a gentle fade
            element.style.transition = 'background-color 0.5s ease-in-out';
            element.style.backgroundColor = '#ffffcc';
            
            // Remove highlight after 3 seconds with fade out
            setTimeout(() => {
                element.style.transition = 'background-color 1s ease-in-out';
                element.style.backgroundColor = '';
                
                // Clear transition after fade out completes to prevent re-triggering
                setTimeout(() => {
                    element.style.transition = '';
                }, 1000);
            }, 3000);
        } else {
            console.warn('Could not find element with selector:', selector);
        }
    }, 200);
}
