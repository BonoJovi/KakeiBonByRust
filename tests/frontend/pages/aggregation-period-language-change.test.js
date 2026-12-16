// A language change runs the shown aggregation again on the period aggregation screen
/**
 * Period aggregation screen (res/js/aggregation-period.js). Scenario and expectations:
 * ./_aggregation-language.js.
 */

import { jest } from '@jest/globals';
import { runLanguageChangeScenario } from './_aggregation-language.js';

const set = (id, value) => { document.getElementById(id).value = value; };

await runLanguageChangeScenario(jest, {
    screen: 'period',
    html: 'aggregation-period.html',
    script: '../../../res/js/aggregation-period.js',
    command: 'get_period_aggregation',
    fill: () => { set('start-date', '2026-09-01'); set('end-date', '2026-09-30'); },
    fillInvalid: () => set('start-date', ''),
});
