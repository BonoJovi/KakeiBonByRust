/**
 * Confirm Dialog
 * An app window for yes/no confirmations, in place of the native confirm()
 * (which looks different from the app's own windows and blocks the page).
 *
 * Usage:
 *   if (!await confirmDialog({ message, confirmLabel: i18n.t('common.delete'), danger: true })) return;
 *
 * Built like the header recalculation prompt (header-recalc.js): the window
 * uses the page's own .modal / .modal-content / .modal-header / .close-btn /
 * .btn-* styles (css/confirm-dialog.css adds the message and the button
 * row), and setupFocusTrap moves Tab / Shift+Tab itself, which a
 * buttons-only window needs on WebKitGTK (#250).
 */

import i18n from './i18n.js';
import { setupFocusTrap } from './modal-utils.js';
import { CONFIRM_DIALOG_ID } from './consts.js';

// Ends the question that is open now with the given answer; null when none is.
let finish = null;

function ensureDialog() {
    let dialog = document.getElementById(CONFIRM_DIALOG_ID);
    if (dialog) return dialog;

    dialog = document.createElement('div');
    dialog.id = CONFIRM_DIALOG_ID;
    dialog.className = 'modal hidden';
    dialog.setAttribute('role', 'dialog');
    dialog.setAttribute('aria-modal', 'true');
    dialog.setAttribute('aria-labelledby', 'confirm-dialog-title');
    dialog.innerHTML = `
        <div class="modal-content confirm-dialog-content">
            <div class="modal-header">
                <h2 id="confirm-dialog-title"></h2>
                <button type="button" class="close-btn" id="confirm-dialog-close">&times;</button>
            </div>
            <p id="confirm-dialog-message" class="confirm-dialog-message"></p>
            <div class="confirm-dialog-actions">
                <button type="button" class="btn-secondary" id="confirm-dialog-cancel"></button>
                <button type="button" class="btn-primary" id="confirm-dialog-ok"></button>
            </div>
        </div>`;
    document.body.appendChild(dialog);
    // The trap only acts while the window is shown, so it stays installed.
    setupFocusTrap(dialog);
    return dialog;
}

/**
 * Ask a yes/no question in an app window.
 *
 * @param {object} options
 * @param {string} options.message - The question; line breaks are kept.
 * @param {string} options.confirmLabel - Text of the confirm button.
 * @param {boolean} [options.danger=false] - Red confirm button (deleting).
 * @param {string} [options.title] - Window title; defaults to common.confirm.
 * @returns {Promise<boolean>} true only when the confirm button is pressed;
 *   Cancel, ×, Esc and a click outside the window answer false.
 */
export function confirmDialog({ message, confirmLabel, danger = false, title }) {
    // Only one question at a time: an earlier one still open counts as "no".
    if (finish) finish(false);

    const dialog = ensureDialog();
    const okBtn = dialog.querySelector('#confirm-dialog-ok');
    const cancelBtn = dialog.querySelector('#confirm-dialog-cancel');
    const closeBtn = dialog.querySelector('#confirm-dialog-close');

    dialog.querySelector('#confirm-dialog-title').textContent = title || i18n.t('common.confirm');
    dialog.querySelector('#confirm-dialog-message').textContent = message;
    cancelBtn.textContent = i18n.t('common.cancel');
    okBtn.textContent = confirmLabel;
    okBtn.className = danger ? 'btn-danger' : 'btn-primary';

    const returnFocusTo = document.activeElement;

    return new Promise((resolve) => {
        const onOk = () => finish(true);
        const onNo = () => finish(false);
        const onBackdrop = (e) => { if (e.target === dialog) finish(false); };
        const onKey = (e) => { if (e.key === 'Escape') finish(false); };

        finish = (result) => {
            finish = null;
            dialog.classList.add('hidden');
            okBtn.removeEventListener('click', onOk);
            cancelBtn.removeEventListener('click', onNo);
            closeBtn.removeEventListener('click', onNo);
            dialog.removeEventListener('click', onBackdrop);
            document.removeEventListener('keydown', onKey);
            if (returnFocusTo && returnFocusTo.isConnected && returnFocusTo.focus) returnFocusTo.focus();
            resolve(result);
        };

        okBtn.addEventListener('click', onOk);
        cancelBtn.addEventListener('click', onNo);
        closeBtn.addEventListener('click', onNo);
        dialog.addEventListener('click', onBackdrop);
        document.addEventListener('keydown', onKey);

        dialog.classList.remove('hidden');
        // Cancel first: Enter right after the window opens does nothing harmful.
        cancelBtn.focus();
    });
}
