// A language change runs the shown aggregation again on the yearly aggregation screen
/**
 * Yearly aggregation screen (res/js/aggregation-yearly.js). Scenario and expectations:
 * ./_aggregation-language.js.
 */

import { jest } from '@jest/globals';
import { runLanguageChangeScenario } from './_aggregation-language.js';

const set = (id, value) => { document.getElementById(id).value = value; };

await runLanguageChangeScenario(jest, {
    screen: 'yearly',
    html: 'aggregation-yearly.html',
    script: '../../../res/js/aggregation-yearly.js',
    command: 'get_yearly_aggregation',
    fill: () => set('year', '2026'),
    fillInvalid: () => set('year', ''),
});
