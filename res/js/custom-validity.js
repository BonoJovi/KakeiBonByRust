/**
 * Native form-validation bubbles in the UI language.
 *
 * When a form is submitted, the WebView checks `required`, `min`, `max` and
 * `step` itself and shows its own bubble, in the WebView's language (English
 * on WebKitGTK), before any page code runs. Only the "required" case used to
 * be replaced with an i18n message, so e.g. a negative total amount in the
 * transaction window (`min="0"`) showed an English bubble in Japanese mode.
 *
 * One pair of document-level listeners covers every field on the page,
 * including fields added later. `invalid` does not bubble, so it is caught in
 * the capture phase.
 */

import i18n from './i18n.js';

/**
 * The i18n message for the first failed constraint of `element`, or '' when the
 * WebView's own message is fine (no constraint this module knows failed).
 *
 * @param {HTMLInputElement|HTMLSelectElement|HTMLTextAreaElement} element
 * @param {(key: string, params?: object) => string} t - i18n lookup
 * @returns {string}
 */
export function customValidityMessage(element, t) {
    const v = element.validity;
    if (!v) return '';
    // badInput first: an unreadable value also reads as an empty value.
    // A date or date-time field with only some parts filled in is badInput
    // too, so the message follows the field type.
    if (v.badInput) {
        if (element.type === 'number') return t('validation.number');
        if (element.type === 'date') return t('validation.date_incomplete');
        if (element.type === 'datetime-local') return t('validation.datetime_incomplete');
        return '';
    }
    if (v.valueMissing) return t('validation.required');
    if (v.rangeUnderflow) return t('validation.min_value', { min: element.min });
    if (v.rangeOverflow) return t('validation.max_value', { max: element.max });
    // Every number field in the app steps by 1 (the default), so a step
    // mismatch means a fraction was typed.
    if (v.stepMismatch) return t('validation.integer');
    return '';
}

let installed = false;

/**
 * Install the listeners once per document. Safe to call from every page.
 */
export function setupCustomValidationMessages() {
    if (installed) return;
    installed = true;

    document.addEventListener('invalid', (e) => {
        const element = e.target;
        if (typeof element?.setCustomValidity !== 'function') return;
        // Drop a message left from an earlier submit so the flags below
        // describe the current value only.
        element.setCustomValidity('');
        const message = customValidityMessage(element, (key, params) => i18n.t(key, params));
        if (message) element.setCustomValidity(message);
    }, true);

    // A custom message keeps the field invalid until cleared: clear it as
    // soon as the value changes, so the next submit re-checks it.
    const clear = (e) => {
        const element = e.target;
        if (typeof element?.setCustomValidity === 'function') element.setCustomValidity('');
    };
    document.addEventListener('input', clear, true);
    document.addEventListener('change', clear, true);
}
