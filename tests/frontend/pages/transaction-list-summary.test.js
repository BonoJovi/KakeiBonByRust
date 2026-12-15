/**
 * Transaction list (res/js/transaction-management.js) — the description
 * (摘要) column.
 *
 * The second line of a list row used to show the header memo, which is
 * rarely written, so rows could only be told apart by date, category and
 * amount. It now shows the item name of the first detail, followed by
 * "etc." when the transaction has more than one detail. A transaction
 * without details falls back to its memo.
 *
 * The real page module is booted against res/transaction-management.html via
 * ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage,
} from './_page-harness.js';

const BASE = {
    shop_id: null,
    transaction_date: '2026-12-01 10:00:00',
    category1_code: 'EXPENSE',
    category1_name: 'Expense',
    from_account_code: 'CASH',
    to_account_code: 'NONE',
    total_amount: 1000,
    tax_rounding_type: 0,
    is_scheduled: 0,
    memo_text: null,
    first_item_name: null,
    detail_count: 0,
};
const ROWS = [
    { ...BASE, transaction_id: 1, first_item_name: 'Milk', detail_count: 1 },
    { ...BASE, transaction_id: 2, first_item_name: 'Milk', detail_count: 3 },
    { ...BASE, transaction_id: 3, memo_text: 'Rent for December' },
    { ...BASE, transaction_id: 4 },
    { ...BASE, transaction_id: 5, first_item_name: 'ABCDEFGHIJKLMNOPQRSTUVWXYZ', detail_count: 2 },
    { ...BASE, transaction_id: 6, first_item_name: 'Bread', detail_count: 1, memo_text: 'Header memo' },
];

mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd, args) => {
        switch (cmd) {
            case 'get_category_tree_with_lang':
                return [{ category1: { category1_code: 'EXPENSE', category1_name_i18n: 'Expense' }, children: [] }];
            case 'get_transactions':
                return { transactions: ROWS, total_count: ROWS.length, page: args.page, per_page: 50, total_pages: 1 };
            case 'get_accounts':
                return [{ account_code: 'CASH', account_name: 'Cash', is_disabled: 0 }];
            case 'get_shops':
                return [];
            default:
                return null;
        }
    },
});

window.confirm = () => true;
window.alert = () => {};

loadPageBody('transaction-management.html');
await import('../../../res/js/transaction-management.js');
await bootPage();

function summaryOf(transactionId) {
    const index = ROWS.findIndex((r) => r.transaction_id === transactionId);
    return document.querySelectorAll('#transaction-list .transaction-item')[index]
        .querySelector('.transaction-memo');
}

describe('transaction list — description column', () => {
    test('should label the column as the description when the list is shown', () => {
        expect(document.querySelector('.transaction-header-row .transaction-memo').getAttribute('data-i18n'))
            .toBe('transaction_mgmt.summary_label');
    });

    test('should show the item name alone when the transaction has one detail', () => {
        expect(summaryOf(1).textContent).toBe('Milk');
        expect(summaryOf(1).title).toBe('Milk');
    });

    test('should add etc. after the first item name when the transaction has several details', () => {
        expect(summaryOf(2).textContent).toBe('Milk transaction_mgmt.summary_etc');
    });

    test('should show the memo when the transaction has no details', () => {
        expect(summaryOf(3).textContent).toBe('Rent for December');
    });

    test('should show a dash when the transaction has neither details nor a memo', () => {
        expect(summaryOf(4).textContent).toBe('-');
    });

    test('should cut a long item name to 20 characters and keep etc. when it is long', () => {
        expect(summaryOf(5).textContent).toBe('ABCDEFGHIJKLMNOPQRST... transaction_mgmt.summary_etc');
        expect(summaryOf(5).title).toBe('ABCDEFGHIJKLMNOPQRSTUVWXYZ transaction_mgmt.summary_etc');
    });

    test('should prefer the item name over the memo when the transaction has both', () => {
        expect(summaryOf(6).textContent).toBe('Bread');
    });
});
