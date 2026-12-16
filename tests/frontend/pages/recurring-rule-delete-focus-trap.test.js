// Tab stays inside the recurring-rule delete window
/**
 * Recurring rule screen (res/js/recurring-rule.js).
 *
 * The delete confirmation window does not use the Modal class and had no
 * focus trap: Tab moved on to the buttons behind it (the rule form and list),
 * and Enter pressed them while the window was open.
 *
 * Expected: while the window is open, Tab from the last button wraps to the
 * first one, and Tab while focus is behind the window brings it back inside.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush,
} from './_page-harness.js';

const RULE = {
    rule_id: 7,
    rule_name: 'Rent',
    period_unit: 'MONTH',
    period_interval: 1,
    holiday_shift_type: 0,
    start_date: '2026-01-01',
    end_date: '2026-12-31',
    total_amount: 80000,
    occurrence_count: 12,
};

mockPageModules(jest, {
    invoke: (cmd) => {
        switch (cmd) {
            case 'get_category_tree_with_lang':
                return [];
            case 'get_accounts':
                return [{ account_code: 'CASH', account_name: 'Cash' }];
            case 'get_shops':
                return [];
            case 'list_recurring_rules':
                return [RULE];
            default:
                return null;
        }
    },
});

loadPageBody('recurring-rule.html');
await import('../../../res/js/recurring-rule.js');
await bootPage();

const modal = () => document.getElementById('delete-rule-modal');
const openModal = async () => {
    const deleteBtn = document.querySelector('#rules-table .btn-danger, .btn-danger');
    expect(deleteBtn).not.toBeNull();
    deleteBtn.click();
    await flush(5);
    expect(modal().classList.contains('hidden')).toBe(false);
};
const tab = (shiftKey = false) => {
    const event = new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true });
    (document.activeElement || document.body).dispatchEvent(event);
    return event;
};

describe('recurring-rule delete window focus trap', () => {
    beforeAll(openModal);

    test('should wrap to the first button when Tab is pressed on the last one', () => {
        document.getElementById('delete-cascade-btn').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('delete-modal-close');
    });

    test('should bring focus back inside when Tab is pressed while focus is behind the window', () => {
        document.getElementById('rule-name').focus();
        tab();
        expect(modal().contains(document.activeElement)).toBe(true);
    });
});

describe('recurring-rule delete window keys', () => {
    beforeEach(async () => {
        if (modal().classList.contains('hidden')) await openModal();
    });

    test('should move to the previous button when Shift+Tab is pressed on the last one', () => {
        document.getElementById('delete-cascade-btn').focus();
        const event = tab(true);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('delete-detach-btn');
    });

    test('should close the window without deleting when Esc is pressed', async () => {
        const { invoke } = await import('@tauri-apps/api/core');
        const before = invoke.mock.calls.length;
        document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
        await flush(5);
        expect(modal().classList.contains('hidden')).toBe(true);
        const deleteCalls = invoke.mock.calls.slice(before).filter(([cmd]) => /delete/.test(cmd));
        expect(deleteCalls).toHaveLength(0);
    });
});
