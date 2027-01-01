/**
 * Starting with the common database missing (res/js/menu.js on
 * res/index.html): when no user is registered but users' data files exist,
 * the app explains how to restore the backup instead of offering first-run
 * setup, which would start over next to data that can no longer be opened.
 *
 * The real menu.js is booted against res/index.html via ./_page-harness.js.
 */

import { jest } from '@jest/globals';
import { mockPageModules, loadPageBody, bootPage, callsOf, flush } from './_page-harness.js';

const { invoke } = mockPageModules(jest, {
    keepMenu: true,
    invoke: (cmd) => {
        switch (cmd) {
            case 'check_needs_setup':
                return true;
            case 'check_common_database_missing':
                return true;
            default:
                return null;
        }
    },
});

loadPageBody('index.html');
const { handleLogout } = await import('../../../res/js/menu.js');
await bootPage();

const isHidden = (id) => document.getElementById(id).classList.contains('hidden');

describe('start with the common database missing', () => {
    test('should explain how to restore the backup instead of setup when user files exist without users', () => {
        expect(callsOf(invoke, 'check_common_database_missing')).toHaveLength(1);
        expect(isHidden('common-database-missing')).toBe(false);
        expect(isHidden('admin-setup')).toBe(true);
        expect(isHidden('login-form')).toBe(true);
        expect(isHidden('app-content')).toBe(true);
    });

    test('should keep only the restore guidance when File > Logout is chosen', async () => {
        await handleLogout();
        await flush();

        expect(isHidden('common-database-missing')).toBe(false);
        expect(isHidden('login-form')).toBe(true);
        expect(isHidden('admin-setup')).toBe(true);
    });
});
