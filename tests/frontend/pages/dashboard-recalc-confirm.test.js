// The dashboard asks for the header recalculation in an app window, not the native confirm()
/**
 * Pressing "Recalculate all header totals" opened the native confirm(),
 * which looks different from the app's own windows.
 *
 * Expected: the app's confirmation window opens; the recalculation runs
 * only after its confirm button is pressed, and Cancel runs nothing.
 */

import { jest } from '@jest/globals';
import { mockPageModules, loadPageBody, bootPage, flush } from './_page-harness.js';

class FakeChart {
    destroy() {}
}
// chart.js is only resolvable through the page's import map. Jest 29 checks
// ESM virtual mocks against the CJS virtual-mock table, so register both
// (as dashboard-bar-top10.test.js does).
jest.mock('chart.js', () => ({ Chart: FakeChart }), { virtual: true });
jest.unstable_mockModule('chart.js', () => ({ Chart: FakeChart }), { virtual: true });

const { invoke } = mockPageModules(jest, {
    invoke: (cmd) => {
        switch (cmd) {
            case 'get_monthly_aggregation':
            case 'get_account_balances_as_of':
            case 'get_language_names':
                return [];
            case 'get_user_period_settings':
                return { month_period_start_day: 1, year_period_start_month: 1, year_period_start_day: 1, month_period_holiday_shift: 0 };
            case 'get_monthly_period_bounds':
                return { start: '2026-09-01', end: '2026-09-30' };
            case 'recalculate_all_transaction_totals':
                return { backup_path: '/tmp/backup', settings_corrected: 0, total_overwritten: 0, skipped: 0, total_headers: 0, changes: [] };
            default:
                return null;
        }
    },
});

loadPageBody('dashboard.html');
await import('../../../res/js/dashboard.js');
await bootPage();

const recalculationCalls = () => invoke.mock.calls.filter(([cmd]) => cmd === 'recalculate_all_transaction_totals').length;
const dialog = () => document.getElementById('confirm-dialog');
const isOpen = () => !!dialog() && !dialog().classList.contains('hidden');

describe('dashboard header recalculation confirmation', () => {
    test('should not recalculate when the app confirmation window is cancelled', async () => {
        document.getElementById('recalc-totals-btn').click();
        await flush(5);

        expect(isOpen()).toBe(true);
        expect(document.getElementById('confirm-dialog-message').textContent).toBe('maintenance.recalc_confirm');

        document.getElementById('confirm-dialog-cancel').click();
        await flush(10);
        expect(recalculationCalls()).toBe(0);
    });

    test('should recalculate when the confirm button of the app window is pressed', async () => {
        document.getElementById('recalc-totals-btn').click();
        await flush(5);
        expect(document.getElementById('confirm-dialog-ok').textContent).toBe('maintenance.recalc_button');

        document.getElementById('confirm-dialog-ok').click();
        await flush(10);
        expect(recalculationCalls()).toBe(1);
    });
});
