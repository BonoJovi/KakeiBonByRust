/**
 * User management screen (res/js/user-management.js) — the password reset
 * record (res/js/user-management-reset-log.js). The administrator sees who
 * set whose password and when, newest first as the backend returns it,
 * with the time in local time; an empty record says so.
 *
 * The real page module is booted against res/user-management.html via
 * ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage,
} from './_page-harness.js';
import { formatUtcAsLocalDateTime } from '../../../res/js/format-local-date.js';

const ADMIN = { user_id: 1, name: 'admin', role: 0 };
const RESET_DT = '2027-01-01 01:00:00';

let resetLog = [];

const { invoke } = mockPageModules(jest, {
    user: ADMIN,
    invoke: (cmd) => {
        switch (cmd) {
            case 'list_users':
                return [{ user_id: 1, name: 'admin', role: 0, entry_dt: RESET_DT, update_dt: null }];
            case 'list_password_reset_log':
                return resetLog;
            default:
                return null;
        }
    },
});

loadPageBody('user-management.html');
await import('../../../res/js/user-management.js');

async function bootWith(log) {
    resetLog = log;
    invoke.mockClear();
    loadPageBody('user-management.html');
    await bootPage();
}

const section = () => document.getElementById('password-reset-log-section');

describe('password reset record', () => {
    test('should list who reset whose password and when for the administrator', async () => {
        await bootWith([
            { log_id: 2, admin_user_id: 1, admin_name: 'admin', target_user_id: 3, target_name: 'carol', reset_dt: RESET_DT },
            { log_id: 1, admin_user_id: 1, admin_name: 'admin', target_user_id: 2, target_name: 'bob', reset_dt: RESET_DT },
        ]);

        expect(section().classList.contains('hidden')).toBe(false);
        const rows = [...document.querySelectorAll('#password-reset-log tr')]
            .map((row) => [...row.cells].map((cell) => cell.textContent));
        const localTime = formatUtcAsLocalDateTime(RESET_DT);
        expect(rows).toEqual([[localTime, 'admin', 'carol'], [localTime, 'admin', 'bob']]);
        expect(document.getElementById('password-reset-log-empty').classList.contains('hidden')).toBe(true);
    });

    test('should say so when no password has been reset', async () => {
        await bootWith([]);

        expect(section().classList.contains('hidden')).toBe(false);
        expect(document.getElementById('password-reset-log-empty').classList.contains('hidden')).toBe(false);
    });
});
