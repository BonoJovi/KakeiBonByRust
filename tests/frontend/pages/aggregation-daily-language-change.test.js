// A language change runs the shown aggregation again on the daily aggregation screen
/**
 * Daily aggregation screen (res/js/aggregation-daily.js). Scenario and expectations:
 * ./_aggregation-language.js.
 */

import { jest } from '@jest/globals';
import { runLanguageChangeScenario } from './_aggregation-language.js';

const set = (id, value) => { document.getElementById(id).value = value; };

await runLanguageChangeScenario(jest, {
    screen: 'daily',
    html: 'aggregation-daily.html',
    script: '../../../res/js/aggregation-daily.js',
    command: 'get_daily_aggregation',
    fill: () => set('date', '2026-09-10'),
    fillInvalid: () => set('date', ''),
});
