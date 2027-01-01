/**
 * Administrator recovery on the login page (res/js/admin-recovery.js via
 * res/js/menu.js on res/index.html):
 * - after first-run setup the recovery code is shown once, before the
 *   login form, and removed from the page when confirmed
 * - "Forgot the administrator password?" opens a form that sends the name,
 *   the code and the new password, and a wrong name or code shows one
 *   message for both
 * - a login whose password the administrator set shows a notice
 *
 * The real menu.js is booted against res/index.html via ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import {
    mockPageModules, loadPageBody, bootPage, flush, callsOf,
} from './_page-harness.js';

const VALID_PASSWORD = 'valid_password_123456';
const RECOVERY_CODE = '7K2M-QX9D-4HJN-PR8T-VW3Y-Z0AB';
const RIGHT_CODE_TYPED = 'right-code';

const { invoke, showToast } = mockPageModules(jest, {
    keepMenu: true,
    invoke: (cmd, args) => {
        switch (cmd) {
            case 'check_needs_setup':
                return true;
            case 'register_admin':
                return { recovery_code: RECOVERY_CODE };
            case 'reset_admin_password_with_recovery_code':
                if (args.recoveryCode !== RIGHT_CODE_TYPED) {
                    return Promise.reject({ code: 'auth_invalid_credentials', message: 'Invalid name or recovery code' });
                }
                return null;
            case 'login_user':
                return { user_id: 2, name: 'member', role: 1, password_reset_dt: '2027-01-01 01:00:00' };
            case 'check_needs_user_setup':
                return false;
            default:
                return null;
        }
    },
});

loadPageBody('index.html');
await import('../../../res/js/menu.js');
await bootPage();

const isHidden = (id) => document.getElementById(id).classList.contains('hidden');
const submit = (id) => document.getElementById(id).dispatchEvent(
    new Event('submit', { cancelable: true, bubbles: true })
);

function fillRecoveryForm(code) {
    document.getElementById('recovery-username').value = 'admin';
    document.getElementById('recovery-code').value = code;
    document.getElementById('recovery-password').value = VALID_PASSWORD;
    document.getElementById('recovery-password-confirm').value = VALID_PASSWORD;
}

describe('administrator recovery', () => {
    beforeEach(() => invoke.mockClear());

    test('should show the recovery code once before the login form when setup succeeds', async () => {
        document.getElementById('admin-username').value = 'admin';
        document.getElementById('admin-password').value = VALID_PASSWORD;
        document.getElementById('admin-password-confirm').value = VALID_PASSWORD;
        submit('admin-setup-form');
        await flush(10);

        expect(isHidden('recovery-code-panel')).toBe(false);
        expect(isHidden('login-form')).toBe(true);
        expect(document.getElementById('recovery-code-value').textContent).toBe(RECOVERY_CODE);

        document.getElementById('recovery-code-done').click();
        expect(isHidden('recovery-code-panel')).toBe(true);
        expect(isHidden('login-form')).toBe(false);
        expect(document.getElementById('recovery-code-value').textContent).toBe('');
    });

    test('should show one message for a wrong name or code when the recovery is refused', async () => {
        document.getElementById('forgot-admin-password').click();
        expect(isHidden('admin-recovery')).toBe(false);
        expect(isHidden('login-form')).toBe(true);

        fillRecoveryForm('wrong-code');
        submit('admin-recovery-form');
        await flush(10);

        expect(callsOf(invoke, 'reset_admin_password_with_recovery_code')).toHaveLength(1);
        expect(document.getElementById('admin-recovery-message').textContent).toBe('recovery.invalid');
        expect(isHidden('admin-recovery')).toBe(false);
    });

    test('should not send the form when the recovery code is empty', async () => {
        fillRecoveryForm('  ');
        submit('admin-recovery-form');
        await flush(10);

        expect(callsOf(invoke, 'reset_admin_password_with_recovery_code')).toHaveLength(0);
        expect(document.getElementById('admin-recovery-message').textContent).toBe('recovery.code_required');
    });

    test('should return to the login form with a success message when the code is right', async () => {
        fillRecoveryForm(RIGHT_CODE_TYPED);
        submit('admin-recovery-form');
        await flush(10);

        const [args] = callsOf(invoke, 'reset_admin_password_with_recovery_code');
        expect(args).toEqual({ username: 'admin', recoveryCode: RIGHT_CODE_TYPED, newPassword: VALID_PASSWORD });
        expect(isHidden('admin-recovery')).toBe(true);
        expect(isHidden('login-form')).toBe(false);
        expect(document.getElementById('login-message').textContent).toBe('recovery.success');
    });

    test('should show the reset notice when the administrator set the password', async () => {
        document.getElementById('username').value = 'member';
        document.getElementById('password').value = VALID_PASSWORD;
        submit('login-form-element');
        await flush(10);

        const notices = showToast.mock.calls.filter(([message]) => message.startsWith('login.password_reset_notice('));
        expect(notices).toHaveLength(1);
        expect(notices[0][1]).toEqual({ variant: 'warning', duration: 0 });
    });
});
