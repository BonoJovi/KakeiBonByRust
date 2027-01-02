/**
 * menu.js — setupFileMenuHandlers, the File menu wiring every page except
 * the index page shares. Each page used to carry its own copy, and the
 * copies drifted (some did not close the other dropdowns, some never closed
 * on an outside click).
 */

import { jest } from '@jest/globals';
import { mockPageModules, flush } from './_page-harness.js';

mockPageModules(jest, { keepMenu: true });

const session = await import('../../../res/js/session.js');
const { createMenuBar, setupFileMenuHandlers } = await import('../../../res/js/menu.js');
const { MENU_ACTIONS } = await import('../../../res/js/consts.js');

function renderMenuBar(pageType) {
    document.body.innerHTML = '<div id="menu-bar"></div>';
    delete document.body.dataset.globalClickHandlerInitialized;
    createMenuBar(pageType);
}

const fileMenu = () => document.getElementById('file-menu');
const fileDropdown = () => document.getElementById('file-dropdown');
const adminDropdown = () => document.getElementById('admin-dropdown');
const menuItem = (action) => document.querySelector(`.dropdown-item[data-action="${action}"]`);

describe('setupFileMenuHandlers', () => {
    test('should close the other dropdowns when the File menu opens', () => {
        renderMenuBar('management');
        setupFileMenuHandlers();
        adminDropdown().classList.add('show');

        fileMenu().click();

        expect(fileDropdown().classList.contains('show')).toBe(true);
        expect(adminDropdown().classList.contains('show')).toBe(false);
    });

    test('should close every dropdown when the user clicks outside the menu bar', () => {
        renderMenuBar('management');
        setupFileMenuHandlers();
        fileMenu().click();

        document.body.click();

        expect(fileDropdown().classList.contains('show')).toBe(false);
    });

    test('should run beforeBack when the user chooses Back to Transactions', async () => {
        renderMenuBar('transaction-detail');
        const beforeBack = jest.fn(async () => {});
        setupFileMenuHandlers({ beforeBack });

        menuItem(MENU_ACTIONS.BACK_TO_TRANSACTIONS).click();
        await flush();

        expect(beforeBack).toHaveBeenCalledTimes(1);
    });

    test('should clear the session when the user chooses Logout', async () => {
        renderMenuBar('management');
        setupFileMenuHandlers();
        session.clearSession.mockClear();

        menuItem(MENU_ACTIONS.LOGOUT).click();
        await flush();

        expect(session.clearSession).toHaveBeenCalledTimes(1);
    });

    test('should wire the items only once when called twice', async () => {
        renderMenuBar('management');
        setupFileMenuHandlers();
        setupFileMenuHandlers();
        session.clearSession.mockClear();

        menuItem(MENU_ACTIONS.LOGOUT).click();
        await flush();

        expect(session.clearSession).toHaveBeenCalledTimes(1);
    });
});
