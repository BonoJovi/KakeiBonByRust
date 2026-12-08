// Detail modal -> product master side trip returns to the detail modal on Cancel and on Save
/**
 * Product master screen (res/js/product-management.js).
 *
 * The detail modal's "Open in product master" button saves the detail form as
 * a draft and opens product-management.html?return_to=<transaction id>, adding
 * &prefill_name=<item name> when an item name was typed. The Add window opened
 * by itself only when there was a prefill name, and closing it, by Cancel or
 * by a successful Save, left the user on the product list; only the "Back to
 * detail entry" button at the top went back to the detail modal.
 *
 * Expected:
 * - The Add window opens by itself on every side trip, with or without a
 *   prefill name.
 * - Cancel on the side-trip Add window goes back to the detail modal at once,
 *   leaving the draft as it was.
 * - Save goes back too, after the new product is linked into the draft.
 * - Without the side trip, closing the Add window stays on the page.
 *
 * jsdom cannot navigate; it reports each location.href assignment as a
 * "Not implemented: navigation" error, which tells us the page tried to move.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush, callsOf, isHiddenOrAbsent,
} from './_page-harness.js';

const DETAIL_DRAFT_KEY = 'kakeibon.detail_draft.v1';
const NEW_PRODUCT = { product_id: 100, product_name: 'Oat milk' };

// While set, add_product waits until the test calls release().
let heldAdd = null;
const holdAdd = () => {
    let release;
    heldAdd = new Promise((resolve) => { release = resolve; });
    return () => { heldAdd = null; release(); };
};

const { invoke } = mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd) => {
        switch (cmd) {
            case 'get_manufacturers':
                return [];
            case 'get_products':
                return [];
            case 'add_product':
                return heldAdd ? heldAdd.then(() => NEW_PRODUCT.product_id) : NEW_PRODUCT.product_id;
            case 'search_products_by_name':
                return [NEW_PRODUCT];
            default:
                return null;
        }
    },
});

window.confirm = () => true;
window.alert = () => {};

const consoleError = jest.spyOn(console, 'error').mockImplementation(() => {});
const isNavigation = (args) => args.some((a) => String(a?.message ?? a).includes('navigation'));
const navigated = () => consoleError.mock.calls.some(isNavigation);
const navigations = () => consoleError.mock.calls.filter(isNavigation).length;

const draft = () => JSON.parse(sessionStorage.getItem(DETAIL_DRAFT_KEY));
const modal = () => document.getElementById('product-modal');

// Arrive from the detail modal: the detail draft is already in sessionStorage.
sessionStorage.setItem(DETAIL_DRAFT_KEY, JSON.stringify({
    item_name: 'Oat milk',
    selected_product_id: null,
    amount: '300',
}));
window.history.replaceState(null, '', '/?return_to=42&prefill_name=Oat%20milk');

loadPageBody('product-management.html');
await import('../../../res/js/product-management.js');
await bootPage();

describe('product side trip from the detail modal', () => {
    beforeEach(() => {
        consoleError.mockClear();
        invoke.mockClear();
    });

    test('should go back to the detail window and keep the draft when Cancel is pressed on the side-trip Add window', async () => {
        // Precondition: the Add window opened by itself with the item name.
        expect(isHiddenOrAbsent(modal())).toBe(false);
        expect(document.getElementById('product-name').value).toBe('Oat milk');

        document.getElementById('cancel-btn').click();
        await flush(5);

        expect(navigated()).toBe(true);
        expect(draft().selected_product_id).toBeNull();
        expect(draft().amount).toBe('300');
    });

    test('should link the new product and go back when Save succeeds on the side-trip Add window', async () => {
        document.getElementById('add-product-btn').click();
        await flush(5);
        document.getElementById('product-name').value = 'Oat milk';
        document.getElementById('product-form').dispatchEvent(
            new Event('submit', { cancelable: true, bubbles: true })
        );
        await flush(10);

        expect(callsOf(invoke, 'add_product')).toHaveLength(1);
        expect(draft().selected_product_id).toBe(NEW_PRODUCT.product_id);
        expect(navigated()).toBe(true);
    });

    test('should go back only after the save has linked the product when Cancel is pressed during the save', async () => {
        sessionStorage.setItem(DETAIL_DRAFT_KEY, JSON.stringify({
            item_name: 'Oat milk', selected_product_id: null, amount: '300',
        }));
        document.getElementById('add-product-btn').click();
        await flush(5);
        document.getElementById('product-name').value = 'Oat milk';
        const release = holdAdd();
        document.getElementById('product-form').dispatchEvent(
            new Event('submit', { cancelable: true, bubbles: true })
        );
        await flush(5);

        document.getElementById('cancel-btn').click();
        await flush(5);
        expect(navigated()).toBe(false);

        release();
        await flush(10);
        expect(draft().selected_product_id).toBe(NEW_PRODUCT.product_id);
        expect(navigations()).toBe(1);
    });

    test('should open the Add window by itself when the side trip has no item name', async () => {
        window.history.replaceState(null, '', '/?return_to=42');
        await bootPage();

        expect(isHiddenOrAbsent(modal())).toBe(false);
        expect(document.getElementById('product-name').value).toBe('');
    });

    test('should stay on the page when the Add window is closed without a side trip', async () => {
        document.getElementById('cancel-btn').click();
        await flush(5);
        window.history.replaceState(null, '', '/');
        await bootPage();
        consoleError.mockClear();

        document.getElementById('add-product-btn').click();
        await flush(5);
        document.getElementById('cancel-btn').click();
        await flush(5);

        expect(navigated()).toBe(false);
    });
});
