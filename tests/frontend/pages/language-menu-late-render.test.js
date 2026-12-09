// The language menu runs the screen's callback even when a callback-less render finishes last
/**
 * res/js/language-menu.js. menu.js renders the language items once on
 * every page without a callback, and the screen renders them again with
 * its reload callback (e.g. the aggregation screens run the shown
 * aggregation again). Each render waits for get_language_names, so the
 * callback-less render can finish last. Its items then ran no callback,
 * and the screen kept the old language in its backend labels.
 *
 * Expected: the items run the latest callback the screen passed, whichever
 * render finished last.
 */

import { jest } from '@jest/globals';
import { deferred, flush } from './_page-harness.js';

const pending = [];
const invoke = jest.fn((cmd) => {
    if (cmd === 'get_language_names') {
        const d = deferred();
        pending.push(d);
        return d.promise;
    }
    return Promise.resolve(null);
});

jest.unstable_mockModule('@tauri-apps/api/core', () => ({ invoke }));
jest.unstable_mockModule('../../../res/js/i18n.js', () => ({
    default: { getCurrentLanguage: () => 'ja', setLanguage: jest.fn(async () => {}) },
}));
jest.unstable_mockModule('../../../res/js/font-size.js', () => ({
    setupFontSizeMenu: jest.fn(async () => {}),
}));

const { setupLanguageMenu } = await import('../../../res/js/language-menu.js');

test('should run the screen callback when the callback-less render finishes last', async () => {
    document.body.innerHTML = '<div id="language-dropdown"></div>';
    const onLanguageChanged = jest.fn(async () => {});
    const names = [['en', 'English'], ['ja', '日本語']];

    const menuRender = setupLanguageMenu(); // menu.js: no callback
    const screenRender = setupLanguageMenu(onLanguageChanged);
    pending[1].resolve(names); // the screen's render finishes first
    await screenRender;
    pending[0].resolve(names); // the callback-less one last
    await menuRender;

    document.querySelector('[data-lang-code="en"]').click();
    await flush(5);
    pending[2].resolve(names); // the menu re-renders after the change
    await flush(20);

    expect(onLanguageChanged).toHaveBeenCalledTimes(1);
});
