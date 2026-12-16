// Product modal -> manufacturer master side trip returns to the product modal on Cancel and on Save
/**
 * Manufacturer master screen (res/js/manufacturer-management.js).
 *
 * The product modal's "Open in manufacturer master" button saves the product
 * form as a draft and opens manufacturer-management.html?return_to_product=1,
 * where the Add window opens by itself. Closing that window, by Cancel or by a
 * successful Save, left the user on the manufacturer list; only the "Back to
 * product entry" button at the top went back to the product modal.
 *
 * Expected:
 * - Cancel on the side-trip Add window goes back to the product modal at once
 *   (product-management.html?restore_product=1), leaving the draft as it was.
 * - Save goes back too, after the new manufacturer is linked into the draft.
 * - Without the side trip, closing the Add window stays on the page.
 *
 * jsdom cannot navigate; it reports each location.href assignment as a
 * "Not implemented: navigation" error, which tells us the page tried to move.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush, callsOf, isHiddenOrAbsent,
} from './_page-harness.js';

const PRODUCT_DRAFT_KEY = 'kakeibon.product_draft.v1';
const DAIRY = { manufacturer_id: 1, manufacturer_name: 'DairyCo', memo: null, display_order: 1, is_disabled: 0 };
const NEWCO = { manufacturer_id: 7, manufacturer_name: 'NewCo', memo: null, display_order: 2, is_disabled: 0 };

const OTHERCO = { manufacturer_id: 8, manufacturer_name: 'OtherCo', memo: null, display_order: 3, is_disabled: 0 };

let manufacturers = [DAIRY];

// While set, add_manufacturer waits until the test calls release().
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
                return manufacturers;
            case 'add_manufacturer':
                if (heldAdd) {
                    return heldAdd.then(() => {
                        manufacturers = [...manufacturers, OTHERCO];
                        return OTHERCO.manufacturer_id;
                    });
                }
                manufacturers = [DAIRY, NEWCO];
                return NEWCO.manufacturer_id;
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

const draft = () => JSON.parse(sessionStorage.getItem(PRODUCT_DRAFT_KEY));
const modal = () => document.getElementById('manufacturer-modal');

// Arrive from the product modal: the draft is already in sessionStorage.
sessionStorage.setItem(PRODUCT_DRAFT_KEY, JSON.stringify({
    editing_product_id: null,
    product_name: 'Oat milk',
    manufacturer_id: '',
    memo: '',
    is_disabled: false,
    return_to_transaction_id: null,
}));
window.history.replaceState(null, '', '/?return_to_product=1');

loadPageBody('manufacturer-management.html');
await import('../../../res/js/manufacturer-management.js');
await bootPage();

describe('manufacturer side trip from the product modal', () => {
    beforeEach(() => {
        consoleError.mockClear();
        invoke.mockClear();
    });

    test('should go back to the product window and keep the draft when Cancel is pressed on the side-trip Add window', async () => {
        // Precondition: the Add window opened by itself.
        expect(isHiddenOrAbsent(modal())).toBe(false);

        document.getElementById('cancel-btn').click();
        await flush(5);

        expect(navigated()).toBe(true);
        expect(draft().product_name).toBe('Oat milk');
        expect(draft().manufacturer_id).toBe('');
    });

    test('should link the new manufacturer and go back when Save succeeds on the side-trip Add window', async () => {
        document.getElementById('add-manufacturer-btn').click();
        await flush(5);
        document.getElementById('manufacturer-name').value = 'NewCo';
        document.getElementById('manufacturer-form').dispatchEvent(
            new Event('submit', { cancelable: true, bubbles: true })
        );
        await flush(10);

        expect(callsOf(invoke, 'add_manufacturer')).toHaveLength(1);
        expect(draft().manufacturer_id).toBe(String(NEWCO.manufacturer_id));
        expect(navigated()).toBe(true);
    });

    test('should go back only after the save has linked the manufacturer when Cancel is pressed during the save', async () => {
        sessionStorage.setItem(PRODUCT_DRAFT_KEY, JSON.stringify({ ...draft(), manufacturer_id: '' }));
        document.getElementById('add-manufacturer-btn').click();
        await flush(5);
        document.getElementById('manufacturer-name').value = 'OtherCo';
        const release = holdAdd();
        document.getElementById('manufacturer-form').dispatchEvent(
            new Event('submit', { cancelable: true, bubbles: true })
        );
        await flush(5);

        document.getElementById('cancel-btn').click();
        await flush(5);
        expect(navigated()).toBe(false);

        release();
        await flush(10);
        expect(draft().manufacturer_id).toBe(String(OTHERCO.manufacturer_id));
        expect(navigations()).toBe(1);
    });

    test('should stay on the page when the Add window is closed without a side trip', async () => {
        window.history.replaceState(null, '', '/');
        await bootPage();
        consoleError.mockClear();

        document.getElementById('add-manufacturer-btn').click();
        await flush(5);
        document.getElementById('cancel-btn').click();
        await flush(5);

        expect(navigated()).toBe(false);
    });
});
