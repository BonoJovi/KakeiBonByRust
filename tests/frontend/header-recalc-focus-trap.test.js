/**
 * header-recalc — Tab stays inside the total recalculation prompt
 *
 * The prompt that offers to replace the header total with the sum of the
 * details (res/js/header-recalc.js) does not use the Modal class and had no
 * focus trap: Tab moved on to the buttons behind it, and Enter pressed them
 * while the prompt was waiting for an answer. With the trap in place, Tab
 * and Shift+Tab still did nothing on WebKitGTK, which does not always move
 * focus between buttons by itself.
 */

import { jest } from '@jest/globals';

const invoke = jest.fn(async (cmd) => (cmd === 'compute_recommended_transaction_total' ? 1200 : null));
jest.unstable_mockModule('@tauri-apps/api/core', () => ({ invoke }));
jest.unstable_mockModule('../../res/js/i18n.js', () => ({
    default: { t: (key) => key },
}));

const { applyHeaderRecalculationPrompt } = await import('../../res/js/header-recalc.js');

const tab = (shiftKey = false) => {
    const event = new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true });
    (document.activeElement || document.body).dispatchEvent(event);
    return event;
};
const flush = async () => { for (let i = 0; i < 5; i += 1) await Promise.resolve(); };

describe('header recalculation prompt focus trap', () => {
    let pending;

    beforeAll(async () => {
        document.body.innerHTML = '<button id="behind">Behind</button>';
        pending = applyHeaderRecalculationPrompt(10, 1000);
        await flush();
        const modal = document.getElementById('header-recalc-modal');
        expect(modal).not.toBeNull();
        expect(modal.classList.contains('hidden')).toBe(false);
    });

    afterAll(async () => {
        document.getElementById('header-recalc-keep').click();
        await pending;
    });

    test('should wrap to the first button when Tab is pressed on the last one', () => {
        document.getElementById('header-recalc-keep').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('header-recalc-apply');
    });

    test('should move to the other button when Shift+Tab is pressed on the last one', () => {
        document.getElementById('header-recalc-keep').focus();
        const event = tab(true);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('header-recalc-apply');
    });

    test('should wrap to the last button when Shift+Tab is pressed on the first one', () => {
        document.getElementById('header-recalc-apply').focus();
        const event = tab(true);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('header-recalc-keep');
    });

    test('should bring focus back inside when Tab is pressed while focus is behind the prompt', () => {
        document.getElementById('behind').focus();
        tab();
        expect(document.getElementById('header-recalc-modal').contains(document.activeElement)).toBe(true);
    });
});
