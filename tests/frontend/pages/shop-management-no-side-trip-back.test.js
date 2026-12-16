// Shop master opened directly (no side trip) hides the "back to transaction" button
/**
 * Shop master screen (res/js/shop-management.js).
 *
 * The "Back to transaction entry" button belongs to the side trip from the
 * transaction window (shop-management-side-trip-back.test.js). Opened from
 * the menu, there is nothing to go back to, so the button stays hidden.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, isHiddenOrAbsent,
} from './_page-harness.js';

mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd) => (cmd === 'get_shops' ? [] : null),
});

loadPageBody('shop-management.html');
await import('../../../res/js/shop-management.js');
await bootPage();

describe('shop master screen — opened without the side trip', () => {
    test('should hide the back button when the page is not opened from the transaction window', () => {
        expect(isHiddenOrAbsent(document.getElementById('back-to-transaction-btn'))).toBe(true);
    });
});
