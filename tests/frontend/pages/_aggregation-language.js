/**
 * Shared scenario for the aggregation screens' language-change tests.
 *
 * The group names in the result table come from the backend in the
 * language of the request. Switching the language redrew the labels with
 * data-i18n, but the table kept the old language until the next Execute.
 *
 * Expected: once an aggregation has started (shown or still running), a
 * language change runs it again with the same conditions, even if the form
 * was edited since (CodeRabbit CLI). Before any Execute, it runs nothing.
 *
 * Usage (one screen per test file, since each page module boots on import):
 *
 *   await runLanguageChangeScenario(jest, {
 *       screen: 'daily',
 *       html: 'aggregation-daily.html',
 *       script: '../../../res/js/aggregation-daily.js',
 *       command: 'get_daily_aggregation',
 *       fill: () => { ... },        // set the form to a valid request
 *       fillInvalid: () => { ... }, // set the form so the input checks stop
 *   });
 */

import { mockPageModules, loadPageBody, bootPage, flush, deferred } from './_page-harness.js';

const row = (name, amount) => ({
    group_key: name, group_name: name, total_amount: amount, count: 1, avg_amount: amount,
});

export async function runLanguageChangeScenario(jest, cfg) {
    let groupName = 'Food';
    // Responses to hold, in request order; once empty, requests answer at once.
    let held = [];

    const { invoke } = mockPageModules(jest, {
        invoke: (cmd) => {
            if (cmd === cfg.command) {
                if (held.length > 0) return held.shift().promise;
                return [row(groupName, -3000)];
            }
            switch (cmd) {
                case 'get_language_names':
                    return [];
                case 'get_language':
                    return 'ja';
                default:
                    return null;
            }
        },
    });

    loadPageBody(cfg.html);
    await import(cfg.script);
    await bootPage();
    const menu = await import('../../../res/js/menu.js');

    const aggregationArgs = () =>
        invoke.mock.calls.filter(([cmd]) => cmd === cfg.command).map(([, args]) => args);
    const aggregationCalls = () => aggregationArgs().length;
    const firstCells = () =>
        Array.from(document.querySelectorAll('#results-list tr'))
            .map((tr) => tr.querySelector('td')?.textContent.trim());

    // What the shared language menu runs after the language changed: the
    // callback the screen handed to setupLanguageMenu.
    const changeLanguage = async () => {
        const callbacks = menu.setupLanguageMenu.mock.calls.map(([callback]) => callback).filter(Boolean);
        const onLanguageChanged = callbacks[callbacks.length - 1];
        if (onLanguageChanged) await onLanguageChanged();
        await flush(20);
    };

    const execute = async () => {
        cfg.fill();
        document.getElementById('execute-btn').click();
        await flush(20);
    };

    // Order matters: the page module (and its kept request) is loaded once
    // per file, so the tests that need no earlier Execute come first.
    describe(`${cfg.screen} aggregation: a language change redraws the result`, () => {
        beforeEach(() => {
            groupName = 'Food';
            held = [];
        });

        test('should not run the aggregation when the language is changed before any result is shown', async () => {
            await changeLanguage();

            expect(aggregationCalls()).toBe(0);
        });

        test('should run it again when the language is changed while the first aggregation is running', async () => {
            // Runs before any other Execute in this file, so no request of an
            // earlier test is kept: the rerun must come from this request.
            expect(aggregationCalls()).toBe(0);
            const first = deferred();
            held = [first];
            await execute();

            groupName = '食費';
            await changeLanguage();
            first.resolve([row('Food', -3000)]); // the old-language answer comes late
            await flush(20);

            expect(firstCells()).toContain('食費');
            expect(firstCells()).not.toContain('Food');
        });

        test('should run the aggregation again when the language is changed after a result is shown', async () => {
            await execute();
            expect(firstCells()).toContain('Food');
            const before = aggregationCalls();

            groupName = '食費';
            await changeLanguage();

            expect(aggregationCalls()).toBe(before + 1);
            expect(firstCells()).toContain('食費');
            expect(firstCells()).not.toContain('Food');
        });

        test('should run it with the shown conditions when the form was edited after the result', async () => {
            await execute();
            const shownArgs = aggregationArgs().at(-1);

            cfg.fillInvalid();
            groupName = '食費';
            await changeLanguage();

            expect(aggregationArgs().at(-1)).toEqual(shownArgs);
            expect(firstCells()).toContain('食費');
        });
    });
}
