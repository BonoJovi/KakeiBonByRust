/**
 * Transaction list / header screen (res/js/transaction-management.js) —
 * cancellation of a whole expense.
 *
 * An actual expense can be cancelled from its edit window: the app creates
 * a refund of the same total into the paying account and links the two
 * (`cancel_transaction`). Both are left out of the totals. The list marks
 * them, the edit window explains the pair and locks the fields it cannot
 * change, and the delete confirmation says what deleting either one does.
 *
 * The real page module is booted against res/transaction-management.html via
 * ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush, callsOf,
} from './_page-harness.js';

const BASE = {
    shop_id: null,
    category1_code: 'EXPENSE',
    from_account_code: 'CASH',
    to_account_code: 'NONE',
    tax_rounding_type: 0,
    tax_included_type: 1,
    memo: null,
    is_scheduled: 0,
    cancel_role: null,
    cancel_partner_date: null,
};
const PLAIN = { ...BASE, transaction_id: 1, transaction_date: '2026-12-01 10:00:00', total_amount: 5000 };
const CANCELLED = {
    ...BASE, transaction_id: 2, transaction_date: '2026-12-02 10:00:00', total_amount: 3000,
    cancel_role: 'expense', cancel_partner_date: '2026-12-05 09:00:00',
};
const REFUND = {
    ...BASE, transaction_id: 3, transaction_date: '2026-12-05 09:00:00', total_amount: 3000,
    category1_code: 'INCOME', from_account_code: 'NONE', to_account_code: 'CASH',
    cancel_role: 'refund', cancel_partner_date: '2026-12-02 10:00:00',
};
const HEADERS = { 1: PLAIN, 2: CANCELLED, 3: REFUND };

let cancelResult = () => 4;

const { invoke, showToast } = mockPageModules(jest, {
    user: { user_id: 2, name: 'alice', role: 1 },
    invoke: (cmd, args) => {
        switch (cmd) {
            case 'get_category_tree_with_lang':
                return [
                    { category1: { category1_code: 'EXPENSE', category1_name_i18n: 'Expense' }, children: [] },
                    { category1: { category1_code: 'INCOME', category1_name_i18n: 'Income' }, children: [] },
                ];
            case 'get_transactions':
                return {
                    transactions: [PLAIN, CANCELLED, REFUND].map((t) => ({
                        ...t, category1_name: t.category1_code,
                    })),
                    total_count: 3,
                    page: args.page,
                    per_page: 50,
                    total_pages: 1,
                };
            case 'get_accounts':
                return [{ account_code: 'CASH', account_name: 'Cash', is_disabled: 0 }];
            case 'get_shops':
                return [];
            case 'get_transaction_header':
                return HEADERS[args.transactionId];
            case 'get_transaction_details':
                // The cancelled expense has a detail whose recomputed total
                // (105 + 10% tax = 115 / 116) differs from its locked 3000.
                return args.transactionId === 2
                    ? [{ amount: 105, tax_rate: 10, tax_amount: 10, amount_including_tax: null }]
                    : [];
            case 'cancel_transaction':
                return cancelResult();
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

function rowOf(transactionId) {
    // Rows are in list order: PLAIN, CANCELLED, REFUND.
    const index = [1, 2, 3].indexOf(transactionId);
    return document.querySelectorAll('#transaction-list .transaction-item')[index];
}

function buttonOf(transactionId, i18nKey) {
    return Array.from(rowOf(transactionId).querySelectorAll('button'))
        .find((b) => b.getAttribute('data-i18n') === i18nKey);
}

async function openEdit(transactionId) {
    buttonOf(transactionId, 'common.edit').click();
    await flush(10);
}

function closeWindows() {
    document.getElementById('close-cancellation-modal').click();
    document.getElementById('close-transaction-modal').click();
}

const isShown = (id) => document.getElementById(id).style.display !== 'none';

describe('transaction management screen — cancellation of a whole expense', () => {
    afterEach(() => {
        closeWindows();
        invoke.mockClear();
        showToast.mockClear();
        cancelResult = () => 4;
    });

    test('should mark the cancelled expense and its refund when the list shows a cancelled pair', () => {
        expect(rowOf(1).querySelector('.cancelled-badge, .refund-badge')).toBeNull();
        expect(rowOf(2).querySelector('.cancelled-badge').getAttribute('data-i18n'))
            .toBe('transaction_mgmt.cancelled_label');
        expect(rowOf(3).querySelector('.refund-badge').getAttribute('data-i18n'))
            .toBe('transaction_mgmt.refund_label');
    });

    test('should offer the cancellation and keep the fields editable when an actual expense is edited', async () => {
        await openEdit(1);

        expect(isShown('cancellation-section')).toBe(true);
        expect(isShown('register-cancellation-btn')).toBe(true);
        expect(isShown('cancellation-status')).toBe(false);
        expect(document.getElementById('total-amount').disabled).toBe(false);
    });

    test('should register the cancellation with the refund date and close the windows when the dialog is submitted', async () => {
        await openEdit(1);
        document.getElementById('register-cancellation-btn').click();
        await flush(5);
        expect(document.getElementById('cancellation-modal').classList.contains('hidden')).toBe(false);

        document.getElementById('cancellation-refund-date').value = '2026-12-10T09:30';
        document.getElementById('cancellation-form').dispatchEvent(
            new Event('submit', { cancelable: true, bubbles: true })
        );
        await flush(10);

        const calls = callsOf(invoke, 'cancel_transaction');
        expect(calls).toHaveLength(1);
        expect(calls[0]).toEqual({ transactionId: 1, refundDate: '2026-12-10 09:30:00' });
        expect(showToast).toHaveBeenCalledWith('transaction_mgmt.cancel_success', { variant: 'success' });
        expect(document.getElementById('cancellation-modal').classList.contains('hidden')).toBe(true);
        expect(document.getElementById('transaction-modal').classList.contains('hidden')).toBe(true);
    });

    test('should explain the refusal and keep the dialog open when the refund date is before the expense', async () => {
        cancelResult = () => Promise.reject({
            code: 'cancellation_date_before_expense',
            message: 'The refund date cannot be before the expense',
        });
        await openEdit(1);
        document.getElementById('register-cancellation-btn').click();
        await flush(5);
        document.getElementById('cancellation-refund-date').value = '2026-11-30T09:00';
        document.getElementById('cancellation-form').dispatchEvent(
            new Event('submit', { cancelable: true, bubbles: true })
        );
        await flush(10);

        expect(showToast).toHaveBeenCalledWith(
            'transaction_mgmt.cancellation_date_before_expense', { variant: 'error' });
        expect(document.getElementById('cancellation-modal').classList.contains('hidden')).toBe(false);
    });

    test('should ask to save first and not open the dialog when the edit window has unsaved changes', async () => {
        await openEdit(1);
        document.getElementById('transaction-memo').value = 'typed but not saved';
        document.getElementById('register-cancellation-btn').click();
        await flush(5);

        expect(showToast).toHaveBeenCalledWith('transaction_mgmt.cancel_save_first', { variant: 'error' });
        expect(document.getElementById('cancellation-modal').classList.contains('hidden')).toBe(true);
    });

    test('should explain the pair and lock its amount, category and accounts when a cancelled expense is edited', async () => {
        await openEdit(2);

        expect(isShown('cancellation-status')).toBe(true);
        expect(document.getElementById('cancellation-status').textContent)
            .toBe('transaction_mgmt.cancelled_status(date=2026-12-05 09:00)');
        expect(isShown('register-cancellation-btn')).toBe(false);
        for (const id of ['category1', 'from-account', 'to-account', 'total-amount', 'is-scheduled']) {
            expect(document.getElementById(id).disabled).toBe(true);
        }
        expect(document.getElementById('transaction-memo').disabled).toBe(false);
        expect(document.getElementById('transaction-date').disabled).toBe(false);
    });

    test('should keep the locked total when the tax settings of a cancelled expense are changed', async () => {
        await openEdit(2);
        const rounding = document.getElementById('tax-rounding');
        rounding.value = '2';
        rounding.dispatchEvent(new Event('change'));
        await flush(10);

        expect(document.getElementById('total-amount').value).toBe('3000');
        expect(rounding.disabled).toBe(false);
    });

    test('should start the refund date at the current minute when the expense is in the past', async () => {
        await openEdit(1);
        document.getElementById('register-cancellation-btn').click();
        await flush(5);

        const now = new Date();
        const pad = (n) => String(n).padStart(2, '0');
        const expected = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`
            + `T${pad(now.getHours())}:${pad(now.getMinutes())}`;
        expect(document.getElementById('cancellation-refund-date').value).toBe(expected);
    });

    test('should start the refund date at the expense when the expense is later than now', async () => {
        const saved = PLAIN.transaction_date;
        PLAIN.transaction_date = '2099-01-01 10:25:00';
        try {
            await openEdit(1);
            document.getElementById('register-cancellation-btn').click();
            await flush(5);

            expect(document.getElementById('cancellation-refund-date').value).toBe('2099-01-01T10:25');
        } finally {
            PLAIN.transaction_date = saved;
        }
    });

    test('should unlock the fields again when an ordinary transaction is edited after a refund', async () => {
        await openEdit(3);
        expect(document.getElementById('cancellation-status').textContent)
            .toBe('transaction_mgmt.refund_status(date=2026-12-02 10:00)');
        closeWindows();

        await openEdit(1);
        expect(document.getElementById('total-amount').disabled).toBe(false);
        expect(isShown('cancellation-status')).toBe(false);
    });

    test('should say the refund goes too when a cancelled expense is deleted', async () => {
        buttonOf(2, 'common.delete').click();
        await flush(5);

        expect(document.getElementById('confirm-dialog').textContent)
            .toContain('transaction_mgmt.delete_cancelled_confirm');
        document.getElementById('confirm-dialog-cancel').click();
        await flush(5);
        expect(callsOf(invoke, 'delete_transaction')).toHaveLength(0);
    });

    test('should say the cancellation is undone when a refund is deleted', async () => {
        buttonOf(3, 'common.delete').click();
        await flush(5);

        expect(document.getElementById('confirm-dialog').textContent)
            .toContain('transaction_mgmt.delete_refund_confirm');
        document.getElementById('confirm-dialog-ok').click();
        await flush(10);
        expect(callsOf(invoke, 'delete_transaction')[0]).toEqual({ transactionId: 3 });
    });
});
