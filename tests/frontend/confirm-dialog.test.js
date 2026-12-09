// The in-app confirmation window that replaces the native confirm()
/**
 * res/js/confirm-dialog.js. Six confirmations (dashboard recalculation and
 * roll-back, account delete, category hide, scheduled transaction confirm,
 * transaction delete) used the native confirm(), which looks different
 * from the app's own windows.
 *
 * Expected: confirmDialog() opens an app window (the shared .modal markup)
 * and resolves true only when its confirm button is pressed.
 */

import { jest } from '@jest/globals';

jest.unstable_mockModule('../../res/js/i18n.js', () => ({
    default: { t: (key) => key },
}));

const { confirmDialog } = await import('../../res/js/confirm-dialog.js');

const dialog = () => document.getElementById('confirm-dialog');
const byId = (id) => document.getElementById(id);
const isOpen = () => !!dialog() && !dialog().classList.contains('hidden');

afterEach(() => {
    if (isOpen()) byId('confirm-dialog-cancel').click();
});

describe('confirmDialog', () => {
    test('should open an app window with the message, title and button labels when called', async () => {
        const answer = confirmDialog({ message: 'Line 1\nLine 2', confirmLabel: 'common.delete' });

        expect(isOpen()).toBe(true);
        expect(dialog().classList.contains('modal')).toBe(true);
        expect(byId('confirm-dialog-message').textContent).toBe('Line 1\nLine 2');
        expect(byId('confirm-dialog-title').textContent).toBe('common.confirm');
        expect(byId('confirm-dialog-ok').textContent).toBe('common.delete');
        expect(byId('confirm-dialog-cancel').textContent).toBe('common.cancel');

        byId('confirm-dialog-cancel').click();
        await answer;
    });

    test('should show markup in the message as plain text when a name contains it', async () => {
        const answer = confirmDialog({ message: 'Delete?\n\n<img src=x onerror="alert(1)">', confirmLabel: 'ok' });

        expect(byId('confirm-dialog-message').querySelector('img')).toBeNull();
        expect(byId('confirm-dialog-message').textContent).toContain('<img src=x');

        byId('confirm-dialog-cancel').click();
        await answer;
    });

    test('should resolve true and close when the confirm button is pressed', async () => {
        const answer = confirmDialog({ message: 'm', confirmLabel: 'ok' });
        byId('confirm-dialog-ok').click();

        await expect(answer).resolves.toBe(true);
        expect(isOpen()).toBe(false);
    });

    test.each([
        ['the Cancel button', () => byId('confirm-dialog-cancel').click()],
        ['the × button', () => byId('confirm-dialog-close').click()],
        ['Esc', () => document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))],
        ['a click outside the window', () => byId('confirm-dialog').click()],
    ])('should resolve false and close when it is closed with %s', async (_name, closeIt) => {
        const answer = confirmDialog({ message: 'm', confirmLabel: 'ok' });
        closeIt();

        await expect(answer).resolves.toBe(false);
        expect(isOpen()).toBe(false);
    });

    test('should move Tab and Shift+Tab between its buttons and put the focus on Cancel when it opens', async () => {
        const answer = confirmDialog({ message: 'm', confirmLabel: 'ok' });
        expect(document.activeElement.id).toBe('confirm-dialog-cancel');

        const tab = (shiftKey = false) => document.dispatchEvent(
            new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true }));
        tab();
        expect(document.activeElement.id).toBe('confirm-dialog-ok');
        tab();
        expect(document.activeElement.id).toBe('confirm-dialog-close');
        tab(true);
        expect(document.activeElement.id).toBe('confirm-dialog-ok');

        byId('confirm-dialog-cancel').click();
        await answer;
    });

    test('should use the danger color when the action deletes', async () => {
        const answer = confirmDialog({ message: 'm', confirmLabel: 'del', danger: true });
        expect(byId('confirm-dialog-ok').className).toBe('btn-danger');
        byId('confirm-dialog-cancel').click();
        await answer;

        const next = confirmDialog({ message: 'm', confirmLabel: 'ok' });
        expect(byId('confirm-dialog-ok').className).toBe('btn-primary');
        byId('confirm-dialog-cancel').click();
        await next;
    });

    test('should answer an earlier, still open question with false when a new one is asked', async () => {
        const first = confirmDialog({ message: 'first', confirmLabel: 'ok' });
        const second = confirmDialog({ message: 'second', confirmLabel: 'ok' });

        await expect(first).resolves.toBe(false);
        expect(byId('confirm-dialog-message').textContent).toBe('second');
        byId('confirm-dialog-ok').click();
        await expect(second).resolves.toBe(true);
    });
});
