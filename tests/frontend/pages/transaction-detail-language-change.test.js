/**
 * Transaction detail screen (res/js/transaction-detail-management.js) — a
 * language change redraws the detail list.
 *
 * The category names in the detail list come from the backend in the
 * current language, but the screen gave the language menu no callback, so
 * they stayed in the old language until the screen was opened again.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush,
} from './_page-harness.js';

const TRANSACTION_ID = 10;
const NAMES = {
    ja: { category2: '食費', category3: '外食' },
    en: { category2: 'Food', category3: 'Eating out' },
};
let language = 'ja';

mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd) => {
        switch (cmd) {
            case 'get_transaction_header_with_info':
                return {
                    transaction_id: TRANSACTION_ID, transaction_date: '2026-09-01 10:00:00',
                    category1_code: 'EXPENSE', from_account_code: 'CASH', from_account_name: 'Cash',
                    to_account_code: 'NONE', to_account_name: '指定なし', shop_name: 'Shop',
                    total_amount: 1000, tax_rounding_type: 0,
                };
            case 'get_transaction_details':
                return [{
                    detail_id: 1, item_name: 'Lunch', category2_code: 'FOOD', category3_code: 'OUT',
                    category2_name: NAMES[language].category2, category3_name: NAMES[language].category3,
                    amount: 1000, amount_including_tax: 1000, tax_amount: 0,
                }];
            case 'compute_recommended_transaction_total':
                return 1000;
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
const menu = await import('../../../res/js/menu.js');

async function changeLanguage(newLanguage) {
    language = newLanguage;
    const callbacks = menu.setupLanguageMenu.mock.calls.map(([callback]) => callback).filter(Boolean);
    const onLanguageChanged = callbacks[callbacks.length - 1];
    if (onLanguageChanged) await onLanguageChanged();
    await flush(10);
}

const categoryCell = () => document.querySelector('#detail-list tr').cells[1].textContent;

describe('transaction detail screen — detail list follows the display language', () => {
    test('should redraw the category names in English when the language is changed to English', async () => {
        expect(categoryCell()).toBe('食費 / 外食');
        await changeLanguage('en');
        expect(categoryCell()).toBe('Food / Eating out');
    });
});
