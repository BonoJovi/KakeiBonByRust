// A language change runs the shown aggregation again on the monthly aggregation screen
/**
 * Monthly aggregation screen (res/js/aggregation.js). Scenario and expectations:
 * ./_aggregation-language.js.
 */

import { jest } from '@jest/globals';
import { runLanguageChangeScenario } from './_aggregation-language.js';

const set = (id, value) => { document.getElementById(id).value = value; };

await runLanguageChangeScenario(jest, {
    screen: 'monthly',
    html: 'aggregation.html',
    script: '../../../res/js/aggregation.js',
    command: 'get_monthly_aggregation',
    fill: () => { set('year', '2026'); set('month', '9'); },
    fillInvalid: () => set('year', ''),
});
