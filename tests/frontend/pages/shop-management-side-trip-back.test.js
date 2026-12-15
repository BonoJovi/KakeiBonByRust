// Transaction window -> shop master side trip shows a button that goes back
/**
 * Shop master screen (res/js/shop-management.js).
 *
 * The transaction window's "Manage shops" button saves the window as modal
 * state, marks the session source screen as the transaction page and opens
 * shop-management.html. The shop page had no way back: only a successful
 * Save, or the menu's Management -> Transactions, returned to the
 * transaction window (which restores itself from the saved modal state).
 *
 * Expected:
 * - On the side trip, a "Back to transaction entry" button is shown, and
 *   clicking it moves to the transaction page.
 * - Without the side trip the button stays hidden
 *   (shop-management-no-side-trip-back.test.js).
 *
 * jsdom cannot navigate; it reports each location.href assignment as a
 * "Not implemented: navigation" error, which tells us the page tried to move.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, isHiddenOrAbsent,
} from './_page-harness.js';

mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd) => (cmd === 'get_shops' ? [] : null),
});

const session = await import('../../../res/js/session.js');
const { SOURCE_SCREEN_TRANSACTION_MGMT } = await import('../../../res/js/consts.js');

const consoleError = jest.spyOn(console, 'error').mockImplementation(() => {});
const navigated = () => consoleError.mock.calls.some(
    (args) => args.some((a) => String(a?.message ?? a).includes('navigation'))
);

// Arrive from the transaction window's "Manage shops" button.
session.getSessionSourceScreen.mockResolvedValue(SOURCE_SCREEN_TRANSACTION_MGMT);
loadPageBody('shop-management.html');
await import('../../../res/js/shop-management.js');
await bootPage();

describe('shop master screen — back to the transaction window', () => {
    test('should show the back button and go to the transaction page when it is clicked on the side trip', () => {
        const backBtn = document.getElementById('back-to-transaction-btn');
        expect(isHiddenOrAbsent(backBtn)).toBe(false);
        expect(backBtn.getAttribute('data-i18n')).toBe('shop_mgmt.back_to_transaction');

        expect(navigated()).toBe(false);
        backBtn.click();
        expect(navigated()).toBe(true);
    });
});
