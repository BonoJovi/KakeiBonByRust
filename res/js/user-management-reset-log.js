// The record of password resets on the user management screen
// (administrator only). Read-only: the backend keeps it append-only.
import { invoke } from '@tauri-apps/api/core';
import { formatUtcAsLocalDateTime } from './format-local-date.js';

export async function loadPasswordResetLog() {
    const section = document.getElementById('password-reset-log-section');
    const body = document.getElementById('password-reset-log');
    const emptyEl = document.getElementById('password-reset-log-empty');
    if (!section || !body || !emptyEl) return;

    let entries;
    try {
        entries = await invoke('list_password_reset_log');
    } catch (error) {
        console.error('Failed to load the password reset record:', error);
        return;
    }
    if (!Array.isArray(entries)) return;
    body.replaceChildren();
    for (const entry of entries) {
        const row = document.createElement('tr');
        for (const text of [formatUtcAsLocalDateTime(entry.reset_dt), entry.admin_name, entry.target_name]) {
            const cell = document.createElement('td');
            cell.textContent = text;
            row.appendChild(cell);
        }
        body.appendChild(row);
    }
    emptyEl.classList.toggle('hidden', entries.length > 0);
    section.classList.remove('hidden');
}
