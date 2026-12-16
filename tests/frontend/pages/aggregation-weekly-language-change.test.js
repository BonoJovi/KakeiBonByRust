// A language change runs the shown aggregation again on the weekly aggregation screen
/**
 * Weekly aggregation screen (res/js/aggregation-weekly.js). Scenario and expectations:
 * ./_aggregation-language.js.
 */

import { jest } from '@jest/globals';
import { runLanguageChangeScenario } from './_aggregation-language.js';

const set = (id, value) => { document.getElementById(id).value = value; };

await runLanguageChangeScenario(jest, {
    screen: 'weekly',
    html: 'aggregation-weekly.html',
    script: '../../../res/js/aggregation-weekly.js',
    command: 'get_weekly_aggregation_by_date',
    fill: () => set('reference-date', '2026-09-10'),
    fillInvalid: () => set('reference-date', ''),
});
