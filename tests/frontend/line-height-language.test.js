/**
 * Line height that does not change with the language.
 *
 * Every page uses font-family: Arial, sans-serif. Arial has no Japanese
 * glyphs, so Japanese text is drawn with a fallback CJK font, whose ascent
 * and descent are taller than Arial's. With line-height: normal the line box
 * follows the font, so each line, button and input grew a few pixels when
 * the user switched from English to Japanese.
 *
 * A unitless line-height on body (menu.css, loaded on every page) fixes the
 * line box to the same multiple of the font size in both languages. Form
 * controls do not inherit line-height from the page by default, so they are
 * told to.
 *
 * Reads the real page markup and stylesheets.
 */

import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const RES_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../res');
const read = (file) => fs.readFileSync(path.join(RES_DIR, file), 'utf8');

const PAGES = fs.readdirSync(RES_DIR).filter((file) => file.endsWith('.html'));
const STYLESHEETS = fs.readdirSync(path.join(RES_DIR, 'css')).map((file) => `css/${file}`);

function getRuleBody(css, selectorPattern) {
    const match = css.match(new RegExp(`(?:^|\\})\\s*${selectorPattern}\\s*\\{([^}]*)\\}`, 'm'));
    return match ? match[1] : null;
}

describe('line height that does not change with the language', () => {
    test.each(PAGES)('should load menu.css when %s is a page', (file) => {
        const doc = new DOMParser().parseFromString(read(file), 'text/html');
        const hrefs = [...doc.querySelectorAll('link[rel="stylesheet"]')].map((link) =>
            link.getAttribute('href'),
        );
        expect(hrefs).toContain('css/menu.css');
    });

    test('should give body a unitless line-height when menu.css is read', () => {
        const body = getRuleBody(read('css/menu.css'), 'body');
        expect(body).not.toBeNull();
        expect(body).toMatch(/line-height:\s*\d+(\.\d+)?\s*;/);
    });

    test('should make form controls inherit line-height when menu.css is read', () => {
        const controls = getRuleBody(read('css/menu.css'), 'input,\\s*button,\\s*select,\\s*textarea');
        expect(controls).not.toBeNull();
        expect(controls).toMatch(/line-height:\s*inherit\s*;/);
    });

    test.each(STYLESHEETS)('should not reset line-height to normal when %s is read', (file) => {
        const css = read(file);
        expect(css).not.toMatch(/line-height:\s*normal/);
        expect(css).not.toMatch(/(^|[;{\s])font:\s/);
    });
});
