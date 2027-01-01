/**
 * Logging in after upgrading from the single-database version
 * (res/js/menu.js on res/index.html):
 * - the administrator's first login creates the recovery code, which is
 *   shown once before the app continues
 * - logging out while the code is shown takes it off the screen
 * - a general user who logs in before the administrator is told that the
 *   administrator must log in first
 *
 * The real menu.js is booted against res/index.html via ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush, callsOf,
} from './_page-harness.js';

const VALID_PASSWORD = 'valid_password_123456';
const RECOVERY_CODE = '7K2M-QX9D-4HJN-PR8T-VW3Y-Z0AB';

let loginResult = null;

const { invoke } = mockPageModules(jest, {
    keepMenu: true,
    invoke: (cmd) => {
        switch (cmd) {
            case 'check_needs_setup':
                return false;
            case 'login_user':
                return loginResult();
            case 'check_needs_user_setup':
                return false;
            default:
                return null;
        }
    },
});

loadPageBody('index.html');
const { handleLogout } = await import('../../../res/js/menu.js');
await bootPage();

const isHidden = (id) => document.getElementById(id).classList.contains('hidden');

async function logIn(username) {
    document.getElementById('username').value = username;
    document.getElementById('password').value = VALID_PASSWORD;
    document.getElementById('login-form-element').dispatchEvent(
        new Event('submit', { cancelable: true, bubbles: true })
    );
    await flush(10);
}

describe('login after upgrading', () => {
    beforeEach(() => invoke.mockClear());

    test('should show the recovery code before going on when the administrator logs in the first time', async () => {
        loginResult = () => ({ user_id: 1, name: 'admin', role: 0, password_reset_dt: null, recovery_code: RECOVERY_CODE });
        await logIn('admin');

        expect(isHidden('recovery-code-panel')).toBe(false);
        expect(document.getElementById('recovery-code-value').textContent).toBe(RECOVERY_CODE);
        expect(callsOf(invoke, 'check_needs_user_setup')).toHaveLength(0);

        document.getElementById('recovery-code-done').click();
        await flush(10);

        expect(isHidden('recovery-code-panel')).toBe(true);
        expect(document.getElementById('recovery-code-value').textContent).toBe('');
        expect(callsOf(invoke, 'check_needs_user_setup')).toHaveLength(1);
    });

    test('should take the recovery code off the screen when logging out while it is shown', async () => {
        loginResult = () => ({ user_id: 1, name: 'admin', role: 0, password_reset_dt: null, recovery_code: RECOVERY_CODE });
        await logIn('admin');
        expect(isHidden('recovery-code-panel')).toBe(false);

        await handleLogout();

        expect(isHidden('recovery-code-panel')).toBe(true);
        expect(document.getElementById('recovery-code-value').textContent).toBe('');
    });

    test('should say the administrator must log in first when a general user logs in before them', async () => {
        loginResult = () => Promise.reject({ code: 'admin_login_required', message: 'The administrator must log in first' });
        await logIn('member');

        expect(document.getElementById('login-message').textContent).toBe('error.admin_login_required');
    });
});
