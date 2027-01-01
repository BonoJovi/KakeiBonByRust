/**
 * Recurring rule screen (res/js/recurring-rule.js) — a language change
 * redraws the category choices and the rules list.
 *
 * The category drop-downs (names from the backend in the current language)
 * and the rules list (cycle labels) were built once when the screen opened,
 * and the screen gave the language menu no callback, so they stayed in the
 * old language until the screen was opened again.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush, callsOf,
} from './_page-harness.js';

const NAMES = {
    ja: { EXPENSE: '支出', INCOME: '収入', FOOD: '食費' },
    en: { EXPENSE: 'Expense', INCOME: 'Income', FOOD: 'Food' },
};
let language = 'ja';

const { invoke, i18n } = mockPageModules(jest, {
    invoke: (cmd) => {
        const names = NAMES[language];
        switch (cmd) {
            case 'get_category_tree_with_lang':
                return [
                    { category1: { category1_code: 'EXPENSE', category1_name_i18n: names.EXPENSE }, children: [
                        { category2: { category2_code: 'FOOD', category2_name_i18n: names.FOOD }, children: [] },
                    ] },
                    { category1: { category1_code: 'INCOME', category1_name_i18n: names.INCOME }, children: [] },
                ];
            case 'get_accounts':
                return [{ account_code: 'CASH', account_name: 'Cash', is_disabled: 0 }];
            case 'get_shops':
            case 'list_recurring_rules':
                return [];
            default:
                return null;
        }
    },
});

loadPageBody('recurring-rule.html');
await import('../../../res/js/recurring-rule.js');
await bootPage();
await flush(10);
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

describe('recurring rule screen — a language change redraws the choices', () => {
    test('should redraw the categories in English and keep the choices when the language is changed to English', async () => {
        expect(optionNames('category1')).toEqual(['支出', '収入']);
        const category1 = document.getElementById('category1');
        category1.value = 'EXPENSE';
        category1.dispatchEvent(new Event('change'));
        document.getElementById('category2').value = 'FOOD';
        document.getElementById('from-account').value = 'CASH';
        const listCallsBefore = callsOf(invoke, 'list_recurring_rules').length;

        await changeLanguage('en');

        expect(optionNames('category1')).toEqual(['Expense', 'Income']);
        expect(optionNames('category2')).toEqual(['Food']);
        expect(category1.value).toBe('EXPENSE');
        expect(document.getElementById('category2').value).toBe('FOOD');
        expect(document.getElementById('from-account').value).toBe('CASH');
        expect(callsOf(invoke, 'list_recurring_rules').length).toBe(listCallsBefore + 1);
    });
});
