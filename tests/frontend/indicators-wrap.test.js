/**
 * indicators — one active-field dot per form group
 *
 * The green active-field dot is drawn by `.form-group.active
 * .input-wrapper::before`. `wrapInputFields()` wraps each field of a
 * `.form-group` in an `.input-wrapper`, but only checked the field's direct
 * parent. Fields placed in a row next to a button (product modal:
 * manufacturer select + "Open in manufacturer master"; detail modal: item
 * name + "Open in product master") sit inside a row element within the
 * `.input-wrapper`, so they were wrapped a second time and two dots showed.
 *
 * Runs against the real page markup of both screens.
 */

import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';
import { wrapInputFields } from '../../res/js/indicators.js';

const RES_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../res');

function loadBody(htmlFile) {
    const html = fs.readFileSync(path.join(RES_DIR, htmlFile), 'utf8');
    const doc = new DOMParser().parseFromString(html, 'text/html');
    doc.querySelectorAll('script').forEach((element) => element.remove());
    document.body.innerHTML = doc.body.innerHTML;
}

const wrappersAround = (id) => {
    const field = document.getElementById(id);
    let count = 0;
    for (let node = field.parentElement; node && !node.classList.contains('form-group'); node = node.parentElement) {
        if (node.classList.contains('input-wrapper')) count += 1;
    }
    return count;
};

describe('wrapInputFields — one wrapper (one dot) per field', () => {
    test('should wrap the product modal manufacturer select once when it sits in a row with a button', () => {
        loadBody('product-management.html');
        wrapInputFields();
        expect(wrappersAround('product-manufacturer')).toBe(1);
    });

    test('should wrap the detail modal item name field once when it sits in a row with a button', () => {
        loadBody('transaction-detail-management.html');
        wrapInputFields();
        expect(wrappersAround('item-name')).toBe(1);
    });

    test('should leave no nested wrappers when any page is wrapped', () => {
        const pages = fs.readdirSync(RES_DIR).filter((f) => f.endsWith('.html'));
        for (const page of pages) {
            loadBody(page);
            wrapInputFields();
            const nested = document.querySelectorAll('.form-group .input-wrapper .input-wrapper');
            expect({ page, nested: nested.length }).toEqual({ page, nested: 0 });
        }
    });

    test('should still wrap a bare field when it is directly in a form group', () => {
        document.body.innerHTML = '<div class="form-group"><label for="x">X</label><input id="x" /></div>';
        wrapInputFields();
        expect(wrappersAround('x')).toBe(1);
    });
});
