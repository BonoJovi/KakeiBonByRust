// Local stand-in for 'chart.js' (the "auto" entry: every controller, element,
// scale and plugin registered).
//
// chart.umd.min.js is the unmodified UMD build from the chart.js npm package
// (version and checksum in res/vendor/README.md). Imported for its side effect,
// it assigns the Chart class to globalThis.Chart; this module re-exports it.

import './chart.umd.min.js';

const Chart = globalThis.Chart;

export { Chart };
export default Chart;
