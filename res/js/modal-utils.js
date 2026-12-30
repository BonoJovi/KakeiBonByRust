/**
 * Modal Utilities
 * Reusable functions for modal handling across the application
 */

/**
 * Setup ESC key handler for closing modals
 * @param {Object} modalConfig - Configuration object with modal IDs and their close functions
 * @example
 * setupEscapeKeyHandler({
 *   'user-modal': closeUserModal,
 *   'delete-modal': closeDeleteModal
 * });
 */
export function setupEscapeKeyHandler(modalConfig) {
    document.addEventListener('keydown', function(e) {
        if (e.key === 'Escape') {
            for (const [modalId, closeFunction] of Object.entries(modalConfig)) {
                const modal = document.getElementById(modalId);
                if (modal && !modal.classList.contains('hidden')) {
                    closeFunction();
                    break;
                }
            }
        }
    });
}

/**
 * Setup click-outside-to-close handler for a modal
 * @param {string} modalId - The ID of the modal element
 * @param {Function} closeFunction - Function to call when closing the modal
 */
export function setupModalClickOutside(modalId, closeFunction) {
    const modal = document.getElementById(modalId);
    if (modal) {
        modal.addEventListener('click', function(e) {
            if (e.target === this) {
                closeFunction();
            }
        });
    }
}

/**
 * Setup focus trap for a modal
 * Keeps focus within the modal when Tab/Shift+Tab is pressed, and pulls focus
 * back into the modal when it is on an element behind it. For windows that
 * do not use the Modal class (which has its own trap).
 *
 * The trap moves focus itself on every Tab / Shift+Tab instead of leaving
 * the middle steps to the browser: WebKitGTK does not always move focus
 * between buttons, so a window with only buttons did not react to Tab.
 *
 * The stops are looked up on every key press, so fields that appear, hide or
 * get disabled while the window is open are handled. Hidden inputs, disabled
 * controls and anything inside a hidden part (`hidden` attribute, `.hidden`
 * class or `display: none`) are not stops. Stops are taken in document order.
 *
 * When several trapped windows are open at once (the recalculation prompt over
 * the detail window), only the topmost one — the last in document order —
 * handles the key; otherwise each trap would pull focus back into its own
 * window and Tab would never cycle.
 *
 * @param {string|HTMLElement} modalOrId - The modal element or its ID
 * @returns {() => void} detach — removes the trap
 */
/** Windows that currently have a trap installed (see setupFocusTrap). */
const trappedModals = new Set();

const isOpenModal = (modal) => modal.isConnected && !modal.classList.contains('hidden');

export function setupFocusTrap(modalOrId) {
    const modal = typeof modalOrId === 'string' ? document.getElementById(modalOrId) : modalOrId;
    if (!modal) return () => {};

    const isShown = (element) => {
        for (let node = element; node && node !== modal.parentNode; node = node.parentElement) {
            if (node.hidden || node.classList?.contains('hidden') || node.style?.display === 'none') {
                return false;
            }
        }
        return true;
    };

    const focusableElements = () => Array.from(modal.querySelectorAll(
        'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])'
    )).filter((element) => !element.disabled && element.type !== 'hidden' && isShown(element));

    const handleFocusTrap = function(e) {
        // Handle Tab key (with or without Shift modifier)
        // Also handle "Unidentified" key when Shift is pressed (Tauri-specific issue)
        const isTab = e.key === 'Tab' || (e.shiftKey && (e.key === 'Unidentified' || e.code === 'Tab'));

        if (!isTab) return;
        // Keys that belong to an IME composition are not Tab presses.
        if (e.isComposing) return;

        // Only trap focus when this modal is visible
        if (!isOpenModal(modal)) return;

        // Leave the key to a trapped window open above this one.
        for (const other of trappedModals) {
            if (other !== modal && isOpenModal(other) && !modal.contains(other)
                && (modal.compareDocumentPosition(other) & Node.DOCUMENT_POSITION_FOLLOWING)) {
                return;
            }
        }

        const stops = focusableElements();
        if (stops.length === 0) return;

        e.preventDefault();
        const current = stops.indexOf(document.activeElement);
        let next;
        if (current === -1) {
            // Focus is behind the window (or on a non-stop inside it):
            // enter at the end matching the direction.
            next = e.shiftKey ? stops.length - 1 : 0;
        } else {
            next = (current + (e.shiftKey ? -1 : 1) + stops.length) % stops.length;
        }
        stops[next].focus();
    };

    // Use capture phase to intercept Tab events before they reach elements
    // This is crucial for catching SHIFT+TAB on the first element
    document.addEventListener('keydown', handleFocusTrap, true);
    trappedModals.add(modal);
    return () => {
        document.removeEventListener('keydown', handleFocusTrap, true);
        trappedModals.delete(modal);
    };
}

/**
 * Setup all standard modal handlers (ESC key, click outside, and focus trap)
 * @param {Object} modalConfig - Configuration object with modal IDs and their close functions
 * @example
 * setupModalHandlers({
 *   'user-modal': closeUserModal,
 *   'delete-modal': closeDeleteModal
 * });
 */
export function setupModalHandlers(modalConfig) {
    setupEscapeKeyHandler(modalConfig);
    
    for (const [modalId, closeFunction] of Object.entries(modalConfig)) {
        setupModalClickOutside(modalId, closeFunction);
        setupFocusTrap(modalId);
    }
}
