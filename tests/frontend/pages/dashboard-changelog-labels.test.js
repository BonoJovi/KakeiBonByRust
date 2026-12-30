// The dashboard's recalculation change log names the tax settings through i18n
/**
 * The change log written after "Recalculate all header totals" showed the
 * tax rounding and tax-included settings with ja/en words written in
 * dashboard.js instead of the i18n resources.
 *
 * Expected: the labels come from the shared i18n keys
 * (common.tax_round_* / common.tax_included / common.tax_excluded), by the
 * codes in consts.js (rounding 0 down, 1 half up, 2 up; 0 included, 1 excluded).
 */

import { jest } from '@jest/globals';
import { mockPageModules, loadPageBody, bootPage, flush } from './_page-harness.js';

class FakeChart {
    destroy() {}
}
jest.mock('chart.js', () => ({ Chart: FakeChart }), { virtual: true });
jest.unstable_mockModule('chart.js', () => ({ Chart: FakeChart }), { virtual: true });

const change = {
    transaction_date: '2026-09-01',
    change_type: 'SETTINGS_CORRECTED',
    detail_amounts: [1000],
    total_amount_before: 1100,
    total_amount_after: 1100,
    tax_rounding_type_before: 0,
    tax_rounding_type_after: 2,
    tax_included_type_before: 0,
    tax_included_type_after: 1,
};

mockPageModules(jest, {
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
                return { backup_path: '/tmp/backup', settings_corrected: 1, total_overwritten: 0, skipped: 0, total_headers: 1, changes: [change] };
            default:
                return null;
        }
    },
});

loadPageBody('dashboard.html');
await import('../../../res/js/dashboard.js');
await bootPage();

describe('dashboard recalculation change log labels', () => {
    test('should name the tax settings with i18n keys when a header setting was corrected', async () => {
        document.getElementById('recalc-totals-btn').click();
        await flush(5);
        document.getElementById('confirm-dialog-ok').click();
        await flush(10);

        const log = document.getElementById('maintenance-changelog').value;
        expect(log).toContain('common.tax_round_down → common.tax_round_up');
        expect(log).toContain('common.tax_included → common.tax_excluded');
    });
});
