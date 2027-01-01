import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { AUTOCOMPLETE_DEBOUNCE_MS } from './consts.js';
import { clearValidationError } from './validation-display.js';
import { escapeHtml } from './escape-html.js';

// Product autocomplete state (v2.6.0 master integration).
// PRODUCT_ID is held off-DOM so a user can type a custom item name on top of
// a previous selection without us accidentally still sending the stale id.
// Any keystroke after a selection clears it; only a fresh pick re-sets it.
export const autocompleteState = {
    selectedProductId: null,
    candidates: [],
    activeIndex: -1,
    debounceTimer: null,
    // Token guards against an older fetch's results overwriting a newer one
    // when the user types fast. Each new fetch bumps the token; the response
    // only renders if its token still matches.
    requestToken: 0,
};

// getCategory1Code: the header's category1, read when suggestions are fetched.
export function installProductAutocomplete(getCategory1Code) {
    const input = document.getElementById('item-name');
    const dropdown = document.getElementById('product-autocomplete-dropdown');
    if (!input || !dropdown) return;

    input.addEventListener('input', (event) => handleAutocompleteInput(event, getCategory1Code));
    // Suggestions appear as soon as the field gets focus, so the user sees
    // that registered products can be picked before typing anything.
    input.addEventListener('focus', (event) => handleAutocompleteFocus(event, getCategory1Code));
    input.addEventListener('keydown', handleAutocompleteKeydown);
    input.addEventListener('blur', handleAutocompleteBlur);
    // mousedown (not click) so the input's blur doesn't fire first and hide
    // the dropdown before we can read which item was clicked.
    dropdown.addEventListener('mousedown', handleAutocompleteMousedown);
}

function handleAutocompleteInput(event, getCategory1Code) {
    // Any keystroke after a selection means the user is overwriting the
    // master link; demote back to free-text until they pick again.
    autocompleteState.selectedProductId = setHiddenProductId(null);

    // An empty field lists suggestions too (the backend ranks them by use).
    // Drop any answer still on its way (e.g. the search sent on focus): it
    // was for the text before this keystroke.
    const query = event.target.value.trim();
    autocompleteState.requestToken++;
    clearTimeout(autocompleteState.debounceTimer);
    autocompleteState.debounceTimer = setTimeout(() => fetchAndRenderCandidates(query, getCategory1Code), AUTOCOMPLETE_DEBOUNCE_MS);
}

function handleAutocompleteFocus(event, getCategory1Code) {
    clearTimeout(autocompleteState.debounceTimer);
    fetchAndRenderCandidates(event.target.value.trim(), getCategory1Code);
}

// The detail's categories let the backend rank products used in the same
// category first: category1 from the header, category2/3 from the form.
function currentSuggestCategories(category1Code) {
    return {
        category1Code: category1Code || null,
        category2Code: document.getElementById('category2-code')?.value || null,
        category3Code: document.getElementById('category3-code')?.value || null,
    };
}

async function fetchAndRenderCandidates(query, getCategory1Code) {
    const token = ++autocompleteState.requestToken;
    try {
        const results = await invoke('search_products_by_name', { query, ...currentSuggestCategories(getCategory1Code()) });
        if (token !== autocompleteState.requestToken) return; // stale
        // The user may have left the field while the request was running.
        if (document.activeElement !== document.getElementById('item-name')) return;
        renderAutocomplete(results || []);
    } catch (err) {
        console.error('search_products_by_name failed:', err);
        if (token === autocompleteState.requestToken) hideAutocomplete();
    }
}

function renderAutocomplete(candidates) {
    const dropdown = document.getElementById('product-autocomplete-dropdown');
    if (!dropdown) return;

    autocompleteState.candidates = candidates;
    autocompleteState.activeIndex = -1;

    if (candidates.length === 0) {
        dropdown.innerHTML = `<div class="product-autocomplete-empty">${escapeHtml(i18n.t('detail_mgmt.autocomplete_no_match'))}</div>`;
        dropdown.classList.remove('hidden');
        return;
    }

    dropdown.innerHTML = candidates.map((c, index) => {
        const manuf = c.manufacturer_name
            ? `<span class="product-autocomplete-item__manufacturer">(${escapeHtml(c.manufacturer_name)})</span>`
            : '';
        return `<div class="product-autocomplete-item" data-idx="${index}" role="option">
            <span class="product-autocomplete-item__name">${escapeHtml(c.product_name)}</span>${manuf}
        </div>`;
    }).join('');
    dropdown.classList.remove('hidden');
}

function handleAutocompleteKeydown(event) {
    const dropdown = document.getElementById('product-autocomplete-dropdown');
    if (!dropdown || dropdown.classList.contains('hidden')) return;
    if (autocompleteState.candidates.length === 0) return;

    switch (event.key) {
        case 'ArrowDown':
            event.preventDefault();
            moveActive(1);
            break;
        case 'ArrowUp':
            event.preventDefault();
            moveActive(-1);
            break;
        case 'Enter':
            if (autocompleteState.activeIndex >= 0) {
                event.preventDefault();
                selectCandidate(autocompleteState.activeIndex);
            }
            break;
        case 'Escape':
            event.preventDefault();
            hideAutocomplete();
            break;
    }
}

function moveActive(delta) {
    const n = autocompleteState.candidates.length;
    if (n === 0) return;
    let next = autocompleteState.activeIndex + delta;
    if (next < 0) next = n - 1;
    if (next >= n) next = 0;
    autocompleteState.activeIndex = next;

    const dropdown = document.getElementById('product-autocomplete-dropdown');
    if (!dropdown) return;
    dropdown.querySelectorAll('.product-autocomplete-item').forEach((element, index) => {
        element.classList.toggle('product-autocomplete-item--active', index === next);
        if (index === next) element.scrollIntoView({ block: 'nearest' });
    });
}

function handleAutocompleteMousedown(event) {
    const target = event.target.closest('.product-autocomplete-item');
    if (!target) return;
    event.preventDefault(); // keep input focus
    const index = parseInt(target.dataset.idx, 10);
    if (!Number.isNaN(index)) selectCandidate(index);
}

function selectCandidate(index) {
    const candidate = autocompleteState.candidates[index];
    if (!candidate) return;

    const input = document.getElementById('item-name');
    if (input) {
        input.value = candidate.product_name;
        clearValidationError(input);
        // Notify char counter / validators of the programmatic change
        input.dispatchEvent(new Event('input', { bubbles: false }));
    }
    // That synthetic input also scheduled a new search; cancel it (and any
    // request in flight) so the list does not open again after the pick.
    clearTimeout(autocompleteState.debounceTimer);
    autocompleteState.requestToken++;
    autocompleteState.selectedProductId = setHiddenProductId(candidate.product_id);
    hideAutocomplete();
}

function handleAutocompleteBlur() {
    // Defer hide so a mousedown on a dropdown item still fires before we
    // tear the dropdown down. mousedown handler also preventDefaults blur.
    setTimeout(hideAutocomplete, 120);
}

function hideAutocomplete() {
    const dropdown = document.getElementById('product-autocomplete-dropdown');
    if (dropdown) {
        dropdown.classList.add('hidden');
        dropdown.innerHTML = '';
    }
    autocompleteState.candidates = [];
    autocompleteState.activeIndex = -1;
}

export function resetAutocompleteState() {
    clearTimeout(autocompleteState.debounceTimer);
    autocompleteState.debounceTimer = null;
    autocompleteState.requestToken++;
    autocompleteState.selectedProductId = setHiddenProductId(null);
    hideAutocomplete();
}

// Mirror the PRODUCT_ID into the hidden input. Returns the value so callers
// can also keep the module variable in sync in a single expression.
export function setHiddenProductId(value) {
    const hidden = document.getElementById('product-id');
    if (hidden) hidden.value = value == null ? '' : String(value);
    return value;
}
