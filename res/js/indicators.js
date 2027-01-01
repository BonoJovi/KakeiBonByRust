/**
 * Indicator module for active element visualization
 * Provides focus/blur indicators for form fields and buttons
 */

/**
 * Wrap input fields in input-wrapper div for proper layout
 * Only wraps inputs/textareas/selects in .form-group that are not already wrapped
 * Excludes checkboxes and radio buttons as they have different styling
 *
 * A field is already wrapped when any ancestor inside its .form-group is an
 * .input-wrapper, not only its direct parent: a field placed in a row next
 * to a button (e.g. the product modal's manufacturer select) sits in a row
 * element within the wrapper. Wrapping it again drew a second active-field
 * dot (`.input-wrapper::before`).
 */
export function wrapInputFields() {
    document.querySelectorAll('.form-group input:not([type="checkbox"]):not([type="radio"]), .form-group textarea, .form-group select').forEach(input => {
        const formGroup = input.closest('.form-group');
        const existingWrapper = input.parentElement.closest('.input-wrapper');
        const alreadyWrapped = existingWrapper !== null && formGroup !== null && formGroup.contains(existingWrapper);
        if (!alreadyWrapped) {
            const wrapper = document.createElement('div');
            wrapper.className = 'input-wrapper';
            input.parentNode.insertBefore(wrapper, input);
            wrapper.appendChild(input);
        }
    });
}

/**
 * Setup focus indicators for all input fields
 * Adds 'active' class to parent .form-group when input is focused
 * For checkboxes/radios, adds 'active' class to .checkbox-label
 */
export function setupInputIndicators() {
    document.querySelectorAll('input, textarea, select').forEach(input => {
        input.addEventListener('focus', function() {
            // Remove active class from all other form-groups and checkbox-labels
            document.querySelectorAll('.form-group.active, .checkbox-label.active').forEach(element => {
                element.classList.remove('active');
            });

            // For checkboxes and radio buttons, highlight the label
            if (this.type === 'checkbox' || this.type === 'radio') {
                const label = this.closest('.checkbox-label');
                if (label) {
                    label.classList.add('active');
                }
            } else {
                // For other inputs, highlight the form-group
                const formGroup = this.closest('.form-group');
                if (formGroup) {
                    formGroup.classList.add('active');
                }
            }
        });

        // No blur handler - indicator stays until another field is focused
    });
}

/**
 * Setup focus indicators for all buttons
 * Adds 'focus-indicator' class to enable visual focus feedback
 */
export function setupButtonIndicators() {
    document.querySelectorAll('button, .btn-primary').forEach(button => {
        button.classList.add('focus-indicator');
    });
}

/**
 * Setup all indicators (convenience function)
 * Wraps inputs and sets up focus indicators for inputs and buttons
 */
export function setupIndicators() {
    wrapInputFields();
    setupInputIndicators();
    setupButtonIndicators();
}
