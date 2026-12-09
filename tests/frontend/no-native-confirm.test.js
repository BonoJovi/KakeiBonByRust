// No screen uses the native confirm() dialog
/**
 * The native confirm() looks different from the app's own windows (the
 * dashboard recalculation window was reported). Confirmations go through
 * confirmDialog() in res/js/confirm-dialog.js instead.
 */

import { readFileSync, readdirSync } from 'fs';
import { fileURLToPath } from 'url';
import { dirname, join } from 'path';

const jsDir = join(dirname(fileURLToPath(import.meta.url)), '../../res/js');

// Comments may mention confirm(); only code counts.
const stripComments = (src) => src.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:])\/\/.*$/gm, '$1');

test('should not call the native confirm() when the screen scripts are read', () => {
    const found = [];
    for (const file of readdirSync(jsDir).filter((f) => f.endsWith('.js'))) {
        const code = stripComments(readFileSync(join(jsDir, file), 'utf8'));
        code.split('\n').forEach((line, i) => {
            if (/(^|[^.\w$])confirm\s*\(|window\.confirm\s*\(/.test(line)) found.push(`${file}:${i + 1}`);
        });
    }
    expect(found).toEqual([]);
});
