/**
 * Transaction list (res/js/transaction-management.js) — a language change
 * redraws the category names.
 *
 * The list's category (category1) names and the filter drop-downs were
 * built once when the screen opened. Switching the language from the menu
 * redrew only the data-i18n labels, so 支出 / 収入 / 振替 stayed in the old
 * language until the screen was opened again.
 *
 * The real page module is booted against res/transaction-management.html
 * via ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush,
} from './_page-harness.js';

const NAMES = {
    ja: { EXPENSE: '支出', INCOME: '収入', FOOD: '食費' },
    en: { EXPENSE: 'Expense', INCOME: 'Income', FOOD: 'Food' },
};
let language = 'ja';

const { i18n } = mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd, args) => {
        const names = NAMES[language];
        switch (cmd) {
            case 'get_category_tree_all_with_lang':
            case 'get_category_tree_with_lang':
                return [
                    { category1: { category1_code: 'EXPENSE', category1_name_i18n: names.EXPENSE }, children: [
                        { category2: { category2_code: 'FOOD', category2_name_i18n: names.FOOD, is_disabled: 0 }, children: [] },
                    ] },
                    { category1: { category1_code: 'INCOME', category1_name_i18n: names.INCOME }, children: [] },
                ];
            case 'get_transactions':
                return {
                    transactions: [{
                        transaction_id: 1, transaction_date: '2026-09-01 10:30:00', shop_id: null,
                        category1_code: 'EXPENSE', category1_name: names.EXPENSE,
                        from_account_code: 'CASH', to_account_code: 'NONE', total_amount: 800,
                        tax_rounding_type: 0, tax_included_type: 1, memo: null, is_scheduled: 0,
                    }],
                    total_count: 1, page: args.page, per_page: 50, total_pages: 1,
                };
            case 'get_accounts':
                return [{ account_code: 'CASH', account_name: 'Cash', is_disabled: 0 }];
            case 'get_shops':
                return [];
            default:
                return null;
        }
    },
});

loadPageBody('transaction-management.html');
await import('../../../res/js/transaction-management.js');
await bootPage();
const menu = await import('../../../res/js/menu.js');

async function changeLanguage(newLanguage) {
    language = newLanguage;
    i18n.currentLanguage = newLanguage;
    const callbacks = menu.setupLanguageMenu.mock.calls.map(([callback]) => callback).filter(Boolean);
    const onLanguageChanged = callbacks[callbacks.length - 1];
    if (onLanguageChanged) await onLanguageChanged();
    await flush(10);
}

const optionNames = (id) =>
    Array.from(document.getElementById(id).options)
        .filter((option) => option.value !== '')
        .map((option) => option.textContent);
const listedCategory = () => document.querySelector('#transaction-list .transaction-item').textContent;

describe('transaction list — category names follow the display language', () => {
    test('should show Japanese category names when the screen opens in Japanese', () => {
        expect(optionNames('filter-category1')).toEqual(['支出', '収入']);
        expect(listedCategory()).toContain('支出');
    });

    test('should redraw the list and the filter in English when the language is changed to English', async () => {
        const category1Select = document.getElementById('filter-category1');
        category1Select.value = 'EXPENSE';
        category1Select.dispatchEvent(new Event('change'));
        await flush(5);
        document.getElementById('filter-category2').value = 'FOOD';

        await changeLanguage('en');

        expect(optionNames('filter-category1')).toEqual(['Expense', 'Income']);
        expect(listedCategory()).toContain('Expense');
        expect(listedCategory()).not.toContain('支出');
        // The chosen filter stays chosen, in the new language
        expect(category1Select.value).toBe('EXPENSE');
        expect(document.getElementById('filter-category2').value).toBe('FOOD');
        expect(optionNames('filter-category2')).toEqual(['Food']);
    });

});
