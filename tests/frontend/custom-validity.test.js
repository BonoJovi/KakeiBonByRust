/**
 * Native validation bubbles in the UI language (res/js/custom-validity.js).
 *
 * Submitting a form runs the WebView's own checks for required / min / max /
 * step first and shows its bubble in the WebView's language (English on
 * WebKitGTK). Only "required" was replaced with an i18n message, so a
 * negative total amount in the transaction window (`min="0"`) showed an
 * English bubble in Japanese mode, and so did every other number field
 * (detail amounts, recurring rule, period settings, category order).
 *
 * Expected: each failed constraint gets its i18n message; the message is
 * cleared when the value changes, so the next submit checks again.
 */

import { jest } from '@jest/globals';
import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

// i18n stub: "[key]" plus the params, so the test can see which message
// was chosen and what was filled in.
const t = jest.fn((key, params = {}) => {
    const filled = Object.entries(params).map(([k, v]) => `${k}=${v}`).join(',');
    return filled ? `[${key}|${filled}]` : `[${key}]`;
});
jest.unstable_mockModule('../../res/js/i18n.js', () => ({ default: { t } }));

const { customValidityMessage, setupCustomValidationMessages } =
    await import('../../res/js/custom-validity.js');

setupCustomValidationMessages();
setupCustomValidationMessages(); // a second call must not add listeners again

const RES_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../res');

function numberField(attrs) {
    document.body.innerHTML = '<form><input type="number" /></form>';
    const input = document.querySelector('input');
    Object.entries(attrs).forEach(([k, v]) => input.setAttribute(k, v));
    return input;
}

// Submit-time check: fires `invalid` on each failing field, as a submit does.
const check = (element) => element.form.checkValidity();

describe('native validation bubbles in the UI language', () => {
    beforeEach(() => t.mockClear());

    test('should give the min message with the min value when a number is below min', () => {
        const input = numberField({ min: '0', value: '-5' });
        expect(check(input)).toBe(false);
        expect(input.validationMessage).toBe('[validation.min_value|min=0]');
    });

    test('should give the max message with the max value when a number is above max', () => {
        const input = numberField({ min: '1', max: '31', value: '32' });
        check(input);
        expect(input.validationMessage).toBe('[validation.max_value|max=31]');
    });

    test('should give the whole-number message when a fraction is typed', () => {
        const input = numberField({ min: '0', value: '1.5' });
        check(input);
        expect(input.validationMessage).toBe('[validation.integer]');
    });

    test('should give the required message when a required field is empty', () => {
        const input = numberField({ required: '' });
        check(input);
        expect(input.validationMessage).toBe('[validation.required]');
    });

    // jsdom never reports badInput, so the choice is checked on stand-ins.
    test('should give the number message when a number field cannot be read as a number', () => {
        const element = { type: 'number', validity: { badInput: true, valueMissing: true } };
        expect(customValidityMessage(element, t)).toBe('[validation.number]');
    });

    test('should give the date message, not the number one, when a date is only partly filled in', () => {
        const element = { type: 'date', validity: { badInput: true, valueMissing: true } };
        expect(customValidityMessage(element, t)).toBe('[validation.date_incomplete]');
    });

    test('should give the date-time message when a date-time is only partly filled in', () => {
        const element = { type: 'datetime-local', validity: { badInput: true, valueMissing: true } };
        expect(customValidityMessage(element, t)).toBe('[validation.datetime_incomplete]');
    });

    test('should leave the WebView message when another field type has bad input', () => {
        const element = { type: 'time', validity: { badInput: true } };
        expect(customValidityMessage(element, t)).toBe('');
    });

    test('should clear the message when the value changes so the next submit checks again', () => {
        const input = numberField({ min: '0', value: '-5' });
        check(input);
        input.value = '100';
        input.dispatchEvent(new Event('input', { bubbles: true }));
        expect(input.validationMessage).toBe('');
        expect(check(input)).toBe(true);
    });

    test('should replace the message from an earlier submit when the value is checked again', () => {
        const input = numberField({ min: '0', value: '-5' });
        check(input);
        input.value = '1.5'; // set by code: no input event
        check(input);
        expect(input.validationMessage).toBe('[validation.integer]');
    });

    test('should give the min message for a negative total amount when the transaction form is submitted', () => {
        const html = fs.readFileSync(path.join(RES_DIR, 'transaction-management.html'), 'utf8');
        document.body.innerHTML = new DOMParser().parseFromString(html, 'text/html').body.innerHTML;
        const total = document.getElementById('total-amount');
        total.value = '-5';
        total.form.checkValidity();
        expect(total.validationMessage).toBe('[validation.min_value|min=0]');
    });
});
