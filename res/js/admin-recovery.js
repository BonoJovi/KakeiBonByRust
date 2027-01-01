// Administrator recovery on the login page (index.html): the recovery code
// shown once after first-run setup, and the form that sets a new
// administrator password with that code. Kept quiet on purpose: a small
// link under the login form, nothing on the other screens.
import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { formatApiError } from './master-crud.js';
import { formatUtcAsLocalDateTime } from './format-local-date.js';
import { AUTH_ERROR_CODE_AUTH_INVALID_CREDENTIALS, MIN_PASSWORD_LENGTH } from './consts.js';

// Show the recovery code returned by `register_admin`, then call `onDone`
// once the administrator confirms they wrote it down. The code is removed
// from the page at that point.
export function showRecoveryCode(recoveryCode, onDone) {
    const panel = document.getElementById('recovery-code-panel');
    const codeEl = document.getElementById('recovery-code-value');
    const doneBtn = document.getElementById('recovery-code-done');
    if (!panel || !codeEl || !doneBtn) {
        onDone();
        return;
    }
    codeEl.textContent = recoveryCode;
    panel.classList.remove('hidden');
    doneBtn.focus();
    doneBtn.addEventListener('click', () => {
        codeEl.textContent = '';
        panel.classList.add('hidden');
        onDone();
    }, { once: true });
}

// Take the recovery code off the screen without confirming it (logout).
export function hideRecoveryCode() {
    const panel = document.getElementById('recovery-code-panel');
    const codeEl = document.getElementById('recovery-code-value');
    if (codeEl) codeEl.textContent = '';
    if (panel) panel.classList.add('hidden');
}

// The login-screen notice for a user whose password the administrator set.
// `passwordResetDt` is UTC (`YYYY-MM-DD HH:MM:SS`) from the backend.
export function formatPasswordResetNotice(passwordResetDt) {
    return i18n.t('login.password_reset_notice', { date: formatUtcAsLocalDateTime(passwordResetDt) });
}

export function setupAdminRecovery() {
    const forgotBtn = document.getElementById('forgot-admin-password');
    const backBtn = document.getElementById('admin-recovery-back');
    const form = document.getElementById('admin-recovery-form');
    if (!forgotBtn || !backBtn || !form) return;

    forgotBtn.addEventListener('click', () => showRecoveryForm(true));
    backBtn.addEventListener('click', () => showRecoveryForm(false));
    form.addEventListener('submit', handleAdminRecoverySubmit);
}

function showRecoveryForm(isShown) {
    document.getElementById('admin-recovery')?.classList.toggle('hidden', !isShown);
    document.getElementById('login-form')?.classList.toggle('hidden', isShown);
    const messageEl = document.getElementById('admin-recovery-message');
    if (messageEl) {
        messageEl.textContent = '';
        messageEl.className = 'message';
    }
    if (isShown) {
        document.getElementById('recovery-username')?.focus();
    } else {
        document.getElementById('admin-recovery-form')?.reset();
        document.getElementById('username')?.focus();
    }
}

function showMessage(messageEl, text, variant) {
    messageEl.textContent = text;
    messageEl.className = `message ${variant}`;
}

async function handleAdminRecoverySubmit(e) {
    e.preventDefault();
    // Sent as typed: the backend tries the exact name first, then trimmed.
    const username = document.getElementById('recovery-username').value;
    const recoveryCode = document.getElementById('recovery-code').value.trim();
    const password = document.getElementById('recovery-password').value;
    const passwordConfirm = document.getElementById('recovery-password-confirm').value;
    const messageEl = document.getElementById('admin-recovery-message');

    if (!username.trim()) {
        showMessage(messageEl, i18n.t('error.username_required'), 'error');
        return;
    }
    if (!recoveryCode) {
        showMessage(messageEl, i18n.t('recovery.code_required'), 'error');
        return;
    }
    if (!password || password.trim() === '') {
        showMessage(messageEl, i18n.t('error.password_empty'), 'error');
        return;
    }
    // Characters (code points), like the backend's chars().count()
    if ([...password].length < MIN_PASSWORD_LENGTH) {
        showMessage(messageEl, i18n.t('error.password_too_short'), 'error');
        return;
    }
    if (password !== passwordConfirm) {
        showMessage(messageEl, i18n.t('error.password_mismatch'), 'error');
        return;
    }

    try {
        await invoke('reset_admin_password_with_recovery_code', {
            username,
            recoveryCode,
            newPassword: password,
        });
        document.getElementById('admin-recovery-form').reset();
        showRecoveryForm(false);
        const loginMessageEl = document.getElementById('login-message');
        if (loginMessageEl) showMessage(loginMessageEl, i18n.t('recovery.success'), 'success');
    } catch (error) {
        console.error('Administrator recovery error:', error);
        const text = error && error.code === AUTH_ERROR_CODE_AUTH_INVALID_CREDENTIALS
            ? i18n.t('recovery.invalid')
            : `${i18n.t('recovery.failed')}: ${formatApiError(error)}`;
        showMessage(messageEl, text, 'error');
    }
}
