/**
 * Account master screen (res/js/account-management.js) — template names follow
 * the display language.
 *
 * The template names come from ACCOUNT_TEMPLATES (TEMPLATE_NAME_JA /
 * TEMPLATE_NAME_EN). The screen read the language once at start-up and built
 * the template drop-down once, so after switching to English from the
 * language menu the Add / Edit dialog (and the list's Template column) kept
 * the Japanese names until the screen was opened again.
 *
 * The real page module is booted against res/account-management.html via
 * ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush,
} from './_page-harness.js';

const BANK_ACCOUNT = {
    account_id: 1,
    user_id: 2,
    account_code: 'MAINBANK',
    account_name: 'Main Bank',
    template_code: 'BANK',
    initial_balance: 0,
    display_order: 1,
    is_disabled: 0,
};

const { i18n } = mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd) => {
        switch (cmd) {
            case 'get_account_templates':
                return [
                    { template_id: 1, template_code: 'CASH', template_name_ja: '現金',
                        template_name_en: 'Cash', display_order: 1, entry_dt: '' },
                    { template_id: 2, template_code: 'BANK', template_name_ja: '銀行',
                        template_name_en: 'Bank', display_order: 2, entry_dt: '' },
                ];
            case 'get_accounts':
                return [BANK_ACCOUNT];
            default:
                return null;
        }
    },
});

loadPageBody('account-management.html');
await import('../../../res/js/account-management.js');
await bootPage();
const languageMenu = await import('../../../res/js/language-menu.js');

let language = 'ja';
i18n.getCurrentLanguage = () => language;

// What the shared language menu runs after the language changed: the
// callback the screen handed to setupLanguageMenu.
async function changeLanguage(newLanguage) {
    language = newLanguage;
    const callbacks = languageMenu.setupLanguageMenu.mock.calls
        .map(([callback]) => callback).filter(Boolean);
    const onLanguageChanged = callbacks[callbacks.length - 1];
    if (onLanguageChanged) await onLanguageChanged();
    await flush(10);
}

const templateOptionNames = () =>
    Array.from(document.getElementById('template-code').options)
        .filter((option) => option.value !== '')
        .map((option) => option.textContent);

const templateCell = () => document.querySelector('#accounts-tbody tr').cells[2].textContent;

describe('account master screen — template names follow the display language', () => {
    test('should show Japanese template names when the screen opens in Japanese', () => {
        expect(templateOptionNames()).toEqual(['現金', '銀行']);
        expect(templateCell()).toBe('銀行');
    });

    test('should show English template names in the dialog when the language is changed to English', async () => {
        await changeLanguage('en');

        document.getElementById('add-account-btn').click();
        await flush(5);
        expect(templateOptionNames()).toEqual(['Cash', 'Bank']);
        expect(templateCell()).toBe('Bank');
        document.getElementById('cancel-btn').click();
        await flush(5);
    });

    test('should keep the chosen template when the language changes while the dialog is open', async () => {
        document.querySelector('#accounts-tbody tr .btn-edit').click();
        await flush(5);
        expect(document.getElementById('template-code').value).toBe('BANK');

        await changeLanguage('ja');

        expect(templateOptionNames()).toEqual(['現金', '銀行']);
        expect(document.getElementById('template-code').value).toBe('BANK');
        document.getElementById('cancel-btn').click();
        await flush(5);
    });
});
