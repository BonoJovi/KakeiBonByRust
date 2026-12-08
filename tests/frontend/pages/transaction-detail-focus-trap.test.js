// Tab stays inside the detail add/edit window and the detail delete window
/**
 * Transaction detail screen (res/js/transaction-detail-management.js).
 *
 * The detail add/edit window and the delete confirmation window do not use
 * the Modal class and had no focus trap: Tab moved on to the buttons behind
 * the window ("Add detail", "Back", the row buttons), and Enter pressed them
 * while the window was open.
 *
 * Expected: while a window is open, Tab from its last usable button wraps to
 * its first one, Shift+Tab from the first wraps to the last, and Tab while
 * focus is behind the window brings it back inside. The hidden inputs at the
 * top of the detail form are not stops.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush,
} from './_page-harness.js';

const TRANSACTION_ID = 10;

const HEADER = {
    transaction_id: TRANSACTION_ID,
    transaction_date: '2026-09-01 10:00:00',
    category1_code: 'EXPENSE',
    from_account_code: 'CASH',
    from_account_name: 'Cash',
    to_account_code: 'NONE',
    to_account_name: '指定なし',
    shop_name: 'Shop',
    total_amount: 1100,
    tax_rounding_type: 0,
};

const DETAIL = {
    detail_id: 1,
    transaction_id: TRANSACTION_ID,
    category1_code: 'EXPENSE',
    category2_code: 'C2_E_1',
    category2_name: 'Food',
    category3_code: 'C3_1',
    category3_name: 'Veg',
    item_name: 'Carrot',
    amount: 1000,
    tax_rate: 10,
    tax_amount: 100,
    amount_including_tax: 1100,
    product_id: null,
    memo_text: null,
};

mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd) => {
        switch (cmd) {
            case 'get_transaction_header_with_info':
                return HEADER;
            case 'get_transaction_details':
                return [DETAIL];
            case 'get_category_tree_with_lang':
            case 'get_category_tree_all_with_lang':
                return [];
            case 'search_products_by_name':
                return [];
            case 'compute_recommended_transaction_total':
                return HEADER.total_amount; // equal -> no recalc prompt
            default:
                return null;
        }
    },
});

window.confirm = () => false;
window.history.replaceState(null, '', `/?transaction_id=${TRANSACTION_ID}`);
loadPageBody('transaction-detail-management.html');
await import('../../../res/js/transaction-detail-management.js');
await bootPage();

const tab = (shiftKey = false) => {
    const event = new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true });
    (document.activeElement || document.body).dispatchEvent(event);
    return event;
};
const byId = (id) => document.getElementById(id);

describe('detail add/edit window focus trap', () => {
    beforeAll(async () => {
        byId('add-detail-btn').click();
        await flush(10);
        expect(byId('detail-modal').classList.contains('hidden')).toBe(false);
    });

    test('should wrap to the close button when Tab is pressed on Save', () => {
        byId('save-btn').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('close-modal');
    });

    test('should wrap to Save when Shift+Tab is pressed on the close button (hidden inputs are not stops)', () => {
        byId('close-modal').focus();
        const event = tab(true);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('save-btn');
    });

    test('should bring focus back inside when Tab is pressed while focus is behind the window', () => {
        byId('add-detail-btn').focus();
        tab();
        expect(byId('detail-modal').contains(document.activeElement)).toBe(true);
    });

    afterAll(async () => {
        byId('cancel-btn').click();
        await flush(5);
    });
});

describe('detail delete window focus trap', () => {
    beforeAll(async () => {
        const deleteBtn = document.querySelector('.delete-detail-btn');
        expect(deleteBtn).not.toBeNull();
        deleteBtn.click();
        await flush(5);
        expect(byId('delete-modal').classList.contains('hidden')).toBe(false);
    });

    test('should wrap to the close button when Tab is pressed on Delete', () => {
        byId('confirm-delete-btn').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('close-delete-modal');
    });

    test('should wrap to Delete when Shift+Tab is pressed on the close button', () => {
        byId('close-delete-modal').focus();
        const event = tab(true);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('confirm-delete-btn');
    });

    test('should bring focus back inside when Tab is pressed while focus is behind the window', () => {
        byId('back-btn').focus();
        tab();
        expect(byId('delete-modal').contains(document.activeElement)).toBe(true);
    });
});
