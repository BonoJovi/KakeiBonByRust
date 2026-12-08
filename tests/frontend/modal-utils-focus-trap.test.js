/**
 * modal-utils setupFocusTrap — Tab stays inside an open window
 *
 * Windows that do not use the Modal class (the detail add/edit and delete
 * windows, the header recalculation prompt, the recurring-rule delete window)
 * had no focus trap: Tab moved on to the buttons behind the window, and Enter
 * pressed them. setupFocusTrap() existed but was unused, and it counted
 * hidden inputs and disabled buttons as stops, so the wrap-around could land
 * on an element that cannot take focus.
 *
 * WebKitGTK does not always move focus between buttons on Tab, so in a window
 * with only buttons (the header recalculation prompt) Tab and Shift+Tab did
 * nothing. The trap now moves focus itself on every Tab / Shift+Tab.
 */

import { setupFocusTrap } from '../../res/js/modal-utils.js';

function render() {
    document.body.innerHTML = `
        <button id="behind">Behind</button>
        <div id="win" class="modal">
            <div class="modal-content">
                <button id="close">x</button>
                <form>
                    <input type="hidden" id="hidden-id" />
                    <input id="first-field" />
                    <div class="dropdown hidden"><button id="in-hidden-part">item</button></div>
                    <button id="cancel">Cancel</button>
                    <button id="save">Save</button>
                    <button id="disabled-last" disabled>Busy</button>
                </form>
            </div>
        </div>
    `;
}

const tab = (shiftKey = false) => {
    const event = new KeyboardEvent('keydown', { key: 'Tab', shiftKey, bubbles: true, cancelable: true });
    (document.activeElement || document.body).dispatchEvent(event);
    return event;
};

describe('setupFocusTrap', () => {
    let detach;

    beforeEach(() => {
        render();
        detach = setupFocusTrap('win');
    });

    afterEach(() => {
        if (typeof detach === 'function') detach();
    });

    test('should wrap to the first element when Tab is pressed on the last usable one', () => {
        document.getElementById('save').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('close');
    });

    test('should wrap to the last usable element when Shift+Tab is pressed on the first one (not a disabled button)', () => {
        document.getElementById('close').focus();
        const event = tab(true);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('save');
    });

    test('should move focus into the window when Tab is pressed while focus is behind it', () => {
        document.getElementById('behind').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('close');
    });

    test('should move to the next usable element when Tab is pressed in the middle', () => {
        document.getElementById('first-field').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('cancel');
    });

    test('should move to the previous usable element when Shift+Tab is pressed in the middle (skipping a hidden part)', () => {
        document.getElementById('cancel').focus();
        const event = tab(true);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('first-field');
    });

    test('should treat an Unidentified key with Shift as Shift+Tab when WebKitGTK reports it so', () => {
        document.getElementById('save').focus();
        const event = new KeyboardEvent('keydown', { key: 'Unidentified', shiftKey: true, bubbles: true, cancelable: true });
        document.activeElement.dispatchEvent(event);
        expect(event.defaultPrevented).toBe(true);
        expect(document.activeElement.id).toBe('cancel');
    });

    test('should not trap focus when the window is closed', () => {
        document.getElementById('win').classList.add('hidden');
        document.getElementById('behind').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(false);
        expect(document.activeElement.id).toBe('behind');
    });

    test('should stop trapping when the returned function is called', () => {
        detach();
        detach = null;
        document.getElementById('behind').focus();
        const event = tab();
        expect(event.defaultPrevented).toBe(false);
    });
});

describe('setupFocusTrap with two open windows', () => {
    let detachLower;
    let detachUpper;

    beforeEach(() => {
        document.body.innerHTML = `
            <div id="lower" class="modal">
                <button id="lower-first">a</button>
                <button id="lower-last">b</button>
            </div>
            <div id="upper" class="modal">
                <button id="upper-first">x</button>
                <button id="upper-middle">y</button>
                <button id="upper-last">z</button>
            </div>
        `;
        // The lower window's trap is installed first, as on the detail page
        // where the recalculation prompt opens over the detail window.
        detachLower = setupFocusTrap('lower');
        detachUpper = setupFocusTrap('upper');
    });

    afterEach(() => {
        detachLower();
        detachUpper();
    });

    test('should cycle forward through the upper window when Tab is pressed repeatedly', () => {
        document.getElementById('upper-first').focus();
        const seen = [];
        for (let i = 0; i < 4; i += 1) {
            tab();
            seen.push(document.activeElement.id);
        }
        expect(seen).toEqual(['upper-middle', 'upper-last', 'upper-first', 'upper-middle']);
    });

    test('should cycle backward through the upper window when Shift+Tab is pressed repeatedly', () => {
        document.getElementById('upper-last').focus();
        const seen = [];
        for (let i = 0; i < 4; i += 1) {
            tab(true);
            seen.push(document.activeElement.id);
        }
        expect(seen).toEqual(['upper-middle', 'upper-first', 'upper-last', 'upper-middle']);
    });

    test('should trap focus in the lower window again when the upper one is closed', () => {
        document.getElementById('upper').classList.add('hidden');
        document.getElementById('lower-last').focus();
        tab();
        expect(document.activeElement.id).toBe('lower-first');
    });
});
