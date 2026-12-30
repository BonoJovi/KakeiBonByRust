/**
 * Transaction window (res/js/transaction-management-modal.js) — which
 * From/To account fields a category shows.
 *
 * The window decided this by looking for "支出 / expense", "収入 / income"
 * or "振替 / transfer" in the category's display name. A renamed category,
 * or a name in a language without those words, showed both fields. The
 * category code (EXPENSE / INCOME / TRANSFER) decides it instead.
 *
 * The real page module is booted against res/transaction-management.html
 * via ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush,
} from './_page-harness.js';

mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd, args) => {
        switch (cmd) {
            case 'get_category_tree_with_lang':
                // Names that do not contain the words the old check looked for
                return [
                    { category1: { category1_code: 'EXPENSE', category1_name_i18n: '生活費' }, children: [] },
                    { category1: { category1_code: 'INCOME', category1_name_i18n: 'Salary' }, children: [] },
                    { category1: { category1_code: 'TRANSFER', category1_name_i18n: '口座間移動' }, children: [] },
                ];
            case 'get_transactions':
                return { transactions: [], total_count: 0, page: args.page, per_page: 50, total_pages: 0 };
            case 'get_accounts':
                return [{ account_code: 'CASH', account_name: 'Cash', is_disabled: 0 }];
            case 'get_shops':
                return [];
            default:
                return null;
        }
    },
});

window.alert = () => {};

loadPageBody('transaction-management.html');
await import('../../../res/js/transaction-management.js');
await bootPage();

const field = (id) => document.getElementById(id);
const shown = (id) => field(id).style.display !== 'none';

async function chooseCategory1(code) {
    field('category1').value = code;
    field('category1').dispatchEvent(new Event('change', { bubbles: true }));
    await flush(5);
}

describe('transaction window — account fields follow the category code', () => {
    beforeAll(async () => {
        field('add-transaction-btn').click();
        await flush(10);
    });

    test('should show only the From account when the category code is EXPENSE', async () => {
        await chooseCategory1('EXPENSE');
        expect(shown('from-account-group')).toBe(true);
        expect(shown('to-account-group')).toBe(false);
    });

    test('should show only the To account when the category code is INCOME', async () => {
        await chooseCategory1('INCOME');
        expect(shown('from-account-group')).toBe(false);
        expect(shown('to-account-group')).toBe(true);
    });

    test('should show both accounts when the category code is TRANSFER', async () => {
        await chooseCategory1('TRANSFER');
        expect(shown('from-account-group')).toBe(true);
        expect(shown('to-account-group')).toBe(true);
    });
});
