/**
 * Screen-to-screen buttons and aggregation amount cells.
 *
 * (1) Buttons that take the user to another screen ("Manage Shops",
 *     "← Back to ...") shared the gray .btn-secondary of the Cancel buttons,
 *     except on the detail screen, so they looked different from screen to
 *     screen. They now carry .btn-nav, which indicators.css (loaded on every
 *     page) paints blue.
 * (2) The aggregation amount cells used font-family: monospace. WebKit sizes
 *     the generic monospace font from 13px instead of 16px, so the net and
 *     average columns came out smaller than the item name and count.
 *
 * Reads the real page markup and stylesheets.
 */

import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const RES_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../res');
const read = (file) => fs.readFileSync(path.join(RES_DIR, file), 'utf8');

function parse(htmlFile) {
    return new DOMParser().parseFromString(read(htmlFile), 'text/html');
}

const NAV_BUTTONS = [
    ['transaction-management.html', 'manage-shops-btn'],
    ['transaction-management.html', 'manage-details-btn'],
    ['shop-management.html', 'back-to-transaction-btn'],
    ['transaction-detail-management.html', 'back-btn'],
    ['transaction-detail-management.html', 'open-product-master-btn'],
    ['product-management.html', 'back-to-detail-btn'],
    ['product-management.html', 'open-manufacturer-master-btn'],
    ['manufacturer-management.html', 'back-to-product-btn'],
];

describe('screen-to-screen buttons', () => {
    test.each(NAV_BUTTONS)('should carry btn-nav when %s shows #%s', (file, id) => {
        const button = parse(file).getElementById(id);
        expect(button).not.toBeNull();
        expect(button.classList.contains('btn-nav')).toBe(true);
    });

    test.each([...new Set(NAV_BUTTONS.map(([file]) => file))])(
        'should load indicators.css when %s has a screen-to-screen button',
        (file) => {
            const hrefs = [...parse(file).querySelectorAll('link[rel="stylesheet"]')].map((l) =>
                l.getAttribute('href'),
            );
            expect(hrefs).toContain('css/indicators.css');
        },
    );

    test('should paint btn-nav blue with two classes when indicators.css is read', () => {
        // Two classes outrank each page's own one-class .btn-secondary rule.
        expect(read('css/indicators.css')).toMatch(
            /\.btn-secondary\.btn-nav\s*\{[^}]*background-color:\s*#3498db/,
        );
    });

    test('should name the destination when the detail screen back button is read', () => {
        const back = parse('transaction-detail-management.html').getElementById('back-btn');
        expect(back.getAttribute('data-i18n')).toBe('detail_mgmt.back_to_list');
    });
});

describe('aggregation amount cells', () => {
    const SHEETS = [
        'aggregation.css',
        'aggregation-daily.css',
        'aggregation-weekly.css',
        'aggregation-period.css',
        'aggregation-yearly.css',
    ];

    test.each(SHEETS)('should not use the monospace font when %s styles .amount', (sheet) => {
        const rule = read(`css/${sheet}`).match(/\n\.amount\s*\{([^}]*)\}/);
        expect(rule).not.toBeNull();
        expect(rule[1]).not.toMatch(/monospace/);
        expect(rule[1]).toMatch(/font-variant-numeric:\s*tabular-nums/);
    });
});
