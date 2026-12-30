import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { confirmDialog } from './confirm-dialog.js';
import { showToast } from './toast.js';
import { LEVEL_CATEGORY2, LEVEL_CATEGORY3, API_ERROR_CODES } from './consts.js';
import { formatApiError } from './master-crud.js';

export async function moveCategoryUp(categoryCode, category1Code, category2Code, level, reloadCategories) {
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
        await reloadCategories();
        
        // Scroll to the moved item
        scrollToCategory(categoryCode, level);
    } catch (error) {
        console.error('Failed to move category up:', error);
        if (!(await handleCategoryNotFound(error, reloadCategories))) {
            showToast(i18n.t('error.category_move_failed') + ': ' + formatApiError(error), { variant: 'error' });
        }
        
        // Re-enable button on error
        if (button) {
            button.disabled = false;
        }
    }
}

export async function moveCategoryDown(categoryCode, category1Code, category2Code, level, reloadCategories) {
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
        await reloadCategories();
        
        // Scroll to the moved item
        scrollToCategory(categoryCode, level);
    } catch (error) {
        console.error('Failed to move category down:', error);
        if (!(await handleCategoryNotFound(error, reloadCategories))) {
            showToast(i18n.t('error.category_move_failed') + ': ' + formatApiError(error), { variant: 'error' });
        }
        
        // Re-enable button on error
        if (button) {
            button.disabled = false;
        }
    }
}

export async function hideCategory(category1Code, category2Code, category3Code, level, hasChildren, reloadCategories) {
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
        await reloadCategories();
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
            await reloadCategories();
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
 * @param {() => Promise<void>} reloadCategories
 * @returns {Promise<boolean>}
 */
async function handleCategoryNotFound(error, reloadCategories) {
    const isNotFound = error !== null
        && typeof error === 'object'
        && error.code === API_ERROR_CODES.NOT_FOUND;
    if (!isNotFound) return false;
    showToast(i18n.t('category_mgmt.not_found'), { variant: 'error' });
    await reloadCategories();
    return true;
}

export async function showCategory(category1Code, category2Code, category3Code, level, reloadCategories) {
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
        await reloadCategories();
    } catch (error) {
        console.error('Failed to show category:', error);
        if (await handleCategoryNotFound(error, reloadCategories)) return;
        showToast(i18n.t('category_mgmt.failed_to_show') + ': ' + formatApiError(error), { variant: 'error' });
    }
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
