// Weekly / yearly cycle labels go through i18n (latent-audit L16)
/**
 * Recurring rules list (res/js/recurring-rule.js).
 *
 * L16  formatCycle() translated the DAY and MONTH labels but wrote
 *      'Weekly' and 'Yearly' as fixed English text, so a WEEK or YEAR
 *      rule showed English on the Japanese screen. The current window
 *      cannot create such rules, but the backend accepts them.
 *
 * Expected: every cycle label comes from i18n.t(), and the keys are
 * seeded in dbaccess.sql for both ja and en.
 */

import fs from 'fs';
import path from 'path';
import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush, RES_DIR,
} from './_page-harness.js';

const rule = (id, unit) => ({
    rule_id: id,
    rule_name: `rule-${unit}`,
    period_unit: unit,
    period_interval: 2,
    holiday_shift_type: 0,
    start_date: '2026-01-01',
    end_date: '2026-12-31',
    total_amount: 1000,
    occurrence_count: 3,
});

mockPageModules(jest, {
    invoke: (cmd) => {
        switch (cmd) {
            case 'list_recurring_rules':
                return [rule(1, 'DAY'), rule(2, 'WEEK'), rule(3, 'MONTH'), rule(4, 'YEAR')];
            case 'get_category_tree_with_lang':
            case 'get_accounts':
            case 'get_shops':
                return [];
            default:
                return null;
        }
    },
});

/** RESOURCE_KEY -> Set of LANG_CODEs seeded in res/sql/dbaccess.sql. */
function seededLanguages() {
    const sql = fs.readFileSync(path.join(RES_DIR, 'sql', 'dbaccess.sql'), 'utf8');
    const map = new Map();
    const re = /\(\s*\d+\s*,\s*'([a-z0-9_.]+)'\s*,\s*'(ja|en)'/gi;
    let m;
    while ((m = re.exec(sql)) !== null) {
        if (!map.has(m[1])) map.set(m[1], new Set());
        map.get(m[1]).add(m[2]);
    }
    return map;
}

const CYCLE_KEYS = [
    'recurring_rule.cycle_daily',
    'recurring_rule.cycle_weekly',
    'recurring_rule.cycle_monthly',
    'recurring_rule.cycle_yearly',
];

describe('recurring rule cycle labels (latent-audit L16)', () => {
    test('should show every cycle label through i18n when the rules list has DAY / WEEK / MONTH / YEAR rules', async () => {
        loadPageBody('recurring-rule.html');
        await import('../../../res/js/recurring-rule.js');
        await bootPage();
        await flush(10);

        const cycleCells = [...document.querySelectorAll('#rules-tbody tr')]
            .map((tr) => tr.children[1].textContent);
        expect(cycleCells).toHaveLength(4);
        cycleCells.forEach((text, i) => {
            expect(text.startsWith(`${CYCLE_KEYS[i]} × 2`)).toBe(true);
        });
        expect(cycleCells.join(' ')).not.toMatch(/Weekly|Yearly/);
    });

    test('should seed every cycle label key for ja and en when the i18n SQL is read', () => {
        const seeded = seededLanguages();
        const missing = CYCLE_KEYS.filter((k) => {
            const langs = seeded.get(k);
            return !langs || !langs.has('ja') || !langs.has('en');
        });
        expect(missing).toEqual([]);
    });
});
