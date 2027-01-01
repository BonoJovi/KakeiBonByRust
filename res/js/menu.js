import { invoke } from '@tauri-apps/api/core';
import i18n from './i18n.js';
import { setupCustomValidationMessages } from './custom-validity.js';
import { setupIndicators } from './indicators.js';
import { setupFontSizeMenuHandlers, setupFontSizeMenu, applyFontSize, setupFontSizeModalHandlers } from './font-size.js';
import { setupLanguageMenuHandlers, setupLanguageMenu } from './language-menu.js';
import * as session from './session.js';
import { showToast } from './toast.js';
import { HTML_FILES } from './html-files.js';
import { formatApiError } from './master-crud.js';
import { showRecoveryCode, hideRecoveryCode, setupAdminRecovery, formatPasswordResetNotice } from './admin-recovery.js';
import { AUTH_ERROR_CODE_AUTH_INVALID_CREDENTIALS, AUTH_ERROR_CODE_AUTH_SETUP_COMPLETED, AUTH_ERROR_CODE_ADMIN_LOGIN_REQUIRED, API_ERROR_CODES, MIN_PASSWORD_LENGTH, MENU_ACTIONS } from './consts.js';

// PR14 (Fable-5 #21): map an auth-error object from the backend to a
// localised toast. Auth commands return structured `ApiError { code,
// message }` objects; the codes below identify each user-facing
// outcome. `validation` further inspects the message so the existing
// `error.password_empty` / `error.password_too_short` keys keep
// working for the two check paths in `validate_password`. Returns
// `null` for unclassified errors so the caller can fall back to a
// generic prefix + `formatApiError(err)`.
function mapAuthErrorCode(err) {
    if (!err || typeof err !== 'object') return null;
    switch (err.code) {
        case AUTH_ERROR_CODE_AUTH_INVALID_CREDENTIALS:
            return i18n.t('error.invalid_credentials');
        case AUTH_ERROR_CODE_AUTH_SETUP_COMPLETED:
            return i18n.t('error.setup_completed');
        case AUTH_ERROR_CODE_ADMIN_LOGIN_REQUIRED:
            return i18n.t('error.admin_login_required');
        case API_ERROR_CODES.VALIDATION: {
            const message = String(err.message || '');
            // Latent-audit L25: the backend now also validates the username
            // ("Username cannot be empty"), so tell the fields apart by the
            // message's leading label instead of matching 'cannot be empty'
            // alone — that used to report a blank username as a blank
            // password.
            if (message.startsWith('Username') && message.includes('cannot be empty')) {
                return i18n.t('error.username_required');
            }
            if (message.startsWith('Password') && message.includes('cannot be empty')) {
                return i18n.t('error.password_empty');
            }
            if (message.startsWith('Password') && message.includes('at least')) {
                return i18n.t('error.password_too_short');
            }
            return null;
        }
        case API_ERROR_CODES.DUPLICATE_NAME:
            return i18n.t('error.username_duplicate');
        default:
            return null;
    }
}

let isLoggedIn = false;
// Timer that switches the index page from the login form to the next
// screen 1 s after login; a logout cancels it (scan2-C6).
let pendingLoginSwitch = null;
// Bumped by every login and logout, so a login whose setup check answers
// after a logout does not switch screens any more (scan2-C6).
let loginGeneration = 0;

console.log('menu.js loaded');

// The menu bar item with this data-action (one of MENU_ACTIONS) inside
// `container`, or null when that menu does not have it.
export function getMenuItem(container, action) {
    return container.querySelector(`.dropdown-item[data-action="${action}"]`);
}

// Create menu bar dynamically based on page type
export function createMenuBar(pageType = 'management') {
    const menuBar = document.getElementById('menu-bar');
    if (!menuBar) return;
    
    let fileMenuItems = '';
    
    if (pageType === 'index') {
        fileMenuItems = `
            <div class="dropdown-item" data-action="${MENU_ACTIONS.LOGOUT}" data-i18n="menu.logout">Logout</div>
            <div class="dropdown-separator"></div>
            <div class="dropdown-item" data-action="${MENU_ACTIONS.QUIT}" data-i18n="menu.quit">Quit</div>
        `;
    } else if (pageType === 'transaction-detail') {
        fileMenuItems = `
            <div class="dropdown-item" data-action="${MENU_ACTIONS.BACK_TO_TRANSACTIONS}" data-i18n="menu.back_to_transactions">Back to Transactions</div>
            <div class="dropdown-separator"></div>
            <div class="dropdown-item" data-action="${MENU_ACTIONS.LOGOUT}" data-i18n="menu.logout">Logout</div>
            <div class="dropdown-item" data-action="${MENU_ACTIONS.QUIT}" data-i18n="menu.quit">Quit</div>
        `;
    } else {
        // Default for management screens
        fileMenuItems = `
            <div class="dropdown-item" data-action="${MENU_ACTIONS.BACK_TO_MAIN}" data-i18n="menu.back_to_main">Back to Main</div>
            <div class="dropdown-separator"></div>
            <div class="dropdown-item" data-action="${MENU_ACTIONS.LOGOUT}" data-i18n="menu.logout">Logout</div>
            <div class="dropdown-item" data-action="${MENU_ACTIONS.QUIT}" data-i18n="menu.quit">Quit</div>
        `;
    }
    
    const menuHTML = `
        <div id="file-menu" class="menu-item">
            <span data-i18n="menu.file">File</span>
            <div id="file-dropdown" class="dropdown">
                ${fileMenuItems}
            </div>
        </div>
        <div id="admin-menu" class="menu-item">
            <span data-i18n="menu.admin">Admin</span>
            <div id="admin-dropdown" class="dropdown">
                <div class="dropdown-item has-submenu">
                    <span data-i18n="menu.master_data">Master Data</span>
                    <div class="submenu">
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.USER_MANAGEMENT}" data-i18n="menu.user_management">User Management</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.CATEGORY_MANAGEMENT}" data-i18n="menu.category_management">Category Management</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.ACCOUNT_MANAGEMENT}" data-i18n="menu.account_management">Account Management</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.SHOP_MANAGEMENT}" data-i18n="menu.shop_management">Shop Management</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.MANUFACTURER_MANAGEMENT}" data-i18n="menu.manufacturer_management">Manufacturer Management</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.PRODUCT_MANAGEMENT}" data-i18n="menu.product_management">Product Management</div>
                    </div>
                </div>
                <div class="dropdown-item" data-action="${MENU_ACTIONS.TRANSACTION_MANAGEMENT}" data-i18n="menu.transaction_management">Transaction Management</div>
                <div class="dropdown-item" data-action="${MENU_ACTIONS.RECURRING_RULE}" data-i18n="menu.recurring_rule">Recurring Rule</div>
                <div class="dropdown-item has-submenu">
                    <span data-i18n="menu.reports">Reports</span>
                    <div class="submenu">
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.DASHBOARD}" data-i18n="menu.dashboard">Dashboard</div>
                        <div class="dropdown-separator"></div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.AGGREGATION_DAILY}" data-i18n="menu.aggregation_daily">Daily Aggregation</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.AGGREGATION_WEEKLY}" data-i18n="menu.aggregation_weekly">Weekly Aggregation</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.AGGREGATION_MONTHLY}" data-i18n="menu.aggregation">Monthly Aggregation</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.AGGREGATION_YEARLY}" data-i18n="menu.aggregation_yearly">Yearly Aggregation</div>
                        <div class="dropdown-item" data-action="${MENU_ACTIONS.AGGREGATION_PERIOD}" data-i18n="menu.aggregation_period">Period Aggregation</div>
                    </div>
                </div>
            </div>
        </div>
        <div id="language-menu" class="menu-item">
            <span data-i18n="menu.language">Language</span>
            <div id="language-dropdown" class="dropdown">
                <!-- Language options will be populated dynamically -->
            </div>
        </div>
        <div id="font-size-menu" class="menu-item">
            <span data-i18n="menu.font_size">Font Size</span>
            <div id="font-size-dropdown" class="dropdown">
                <!-- Font size options will be populated dynamically -->
            </div>
        </div>
    `;
    
    menuBar.innerHTML = menuHTML;
}

// Add keyboard shortcut listener
document.addEventListener('keydown', function(e) {
    // Check for Ctrl+Q (or Cmd+Q on Mac)
    if ((e.ctrlKey || e.metaKey) && e.key === 'q') {
        e.preventDefault();
        console.log('Ctrl+Q pressed, quitting...');
        handleQuit();
    }
});

document.addEventListener('DOMContentLoaded', async function() {
    console.log('DOM loaded');

    // Check if we're on the index page (index.html has login-form element)
    const loginFormContainer = document.getElementById('login-form');
    const isIndexPage = !!loginFormContainer;
    console.log('isIndexPage:', isIndexPage);

    // Only create menu bar on index.html
    // Other pages (dashboard, management) create their own menu bar before this runs
    if (isIndexPage) {
        console.log('Creating menu bar for index page');
        createMenuBar('index');
    } else {
        console.log('Not on index page, skipping menu bar creation');
    }

    // Initialize i18n
    await i18n.init();

    // Update UI with translations
    i18n.updateUI();
    
    // Setup language menu event handlers first (once)
    setupLanguageMenuHandlers();
    
    // Then load and populate language menu items
    await setupLanguageMenu();
    
    // Setup font size menu
    setupFontSizeMenuHandlers();
    await setupFontSizeMenu();
    setupFontSizeModalHandlers();
    
    // Apply saved font size
    await applyFontSize();
    
    // Setup accessibility indicators for form inputs
    setupIndicators();
    
    // Setup custom validation messages
    setupCustomValidationMessages();

    // Check if initial setup is needed (only on index page)
    if (isIndexPage) {
        checkSetupNeeded();
    }
    
    setupFileMenu(isIndexPage);

    setupAdminMenu();
});

// The File menu's dropdown and the click that closes every dropdown. Its
// items get handlers here only on the index page; other pages set their own.
function setupFileMenu(isIndexPage) {
    const fileMenu = document.getElementById('file-menu');
    const fileDropdown = document.getElementById('file-dropdown');
    
    console.log('fileMenu:', fileMenu);
    console.log('fileDropdown:', fileDropdown);
    
    if (fileMenu && fileDropdown) {
        // Check if already initialized
        if (fileMenu.dataset.initialized === 'true') {
            console.log('File menu already initialized, skipping');
        } else {
            console.log('Adding click event listener to file menu');
            fileMenu.addEventListener('click', function(e) {
                console.log('File menu clicked!');
                e.stopPropagation();
                const isShown = fileDropdown.classList.contains('show');
                console.log('Before toggle - has show class:', isShown);
                
                // Close all other dropdowns
                document.querySelectorAll('.dropdown').forEach(d => {
                    if (d !== fileDropdown) {
                        d.classList.remove('show');
                    }
                });
                
                // Toggle this dropdown
                fileDropdown.classList.toggle('show', !isShown);
                
                console.log('After toggle - classes:', fileDropdown.className);
                console.log('Computed display style:', window.getComputedStyle(fileDropdown).display);
            });
            
            // Prevent dropdown from closing when clicking inside it
            fileDropdown.addEventListener('click', function(e) {
                e.stopPropagation();
            });
            
            // Mark as initialized
            fileMenu.dataset.initialized = 'true';
        }
        
        // Global click handler to close all dropdowns (only register once)
        if (!document.body.dataset.globalClickHandlerInitialized) {
            console.log('Adding global click handler');
            document.addEventListener('click', function(e) {
                console.log('Document clicked, target:', e.target);
                // Don't close if clicking on a menu item or dropdown
                if (e.target.closest('.menu-item') || e.target.closest('.dropdown')) {
                    console.log('Click was on menu or dropdown, ignoring');
                    return;
                }
                console.log('Closing all dropdowns');
                document.querySelectorAll('.dropdown').forEach(dropdown => {
                    dropdown.classList.remove('show');
                });
            });
            document.body.dataset.globalClickHandlerInitialized = 'true';
            console.log('Global click handler registered');
        } else {
            console.log('Global click handler already registered, skipping');
        }
        
        // Add event listeners to dropdown items (only for index page)
        // Other pages (dashboard, management) handle their own file menu handlers
        if (isIndexPage) {
            const logoutItem = getMenuItem(fileDropdown, MENU_ACTIONS.LOGOUT);
            const quitItem = getMenuItem(fileDropdown, MENU_ACTIONS.QUIT);

            if (logoutItem) {
                logoutItem.addEventListener('click', function(e) {
                    console.log('Logout item clicked');
                    handleLogout();
                    fileDropdown.classList.remove('show');
                });
            }
            if (quitItem) {
                quitItem.addEventListener('click', function(e) {
                    console.log('Quit item clicked');
                    handleQuit();
                    fileDropdown.classList.remove('show');
                });
            }
        }
    } else {
        console.error('Elements not found!');
    }
}

function setupAdminMenu() {
    const adminMenu = document.getElementById('admin-menu');
    const adminDropdown = document.getElementById('admin-dropdown');
    
    if (adminMenu && adminDropdown) {
        if (adminMenu.dataset.initialized !== 'true') {
            adminMenu.addEventListener('click', function(e) {
                console.log('Admin menu clicked');
                e.stopPropagation();

                const isShown = adminDropdown.classList.contains('show');

                // Close all other dropdowns
                document.querySelectorAll('.dropdown').forEach(d => {
                    if (d !== adminDropdown) {
                        d.classList.remove('show');
                    }
                });

                adminDropdown.classList.toggle('show', !isShown);
            });

            adminMenu.dataset.initialized = 'true';
        }
        
        adminDropdown.addEventListener('click', function(e) {
            // Allow submenu items to close the dropdown
            if (e.target.classList.contains('dropdown-item') && !e.target.classList.contains('has-submenu')) {
                return; // Let the item handler close the dropdown
            }
            e.stopPropagation();
        });
        
        setupMasterDataSubmenu(adminDropdown);
        
        // Transaction Management (direct item between two has-submenu items)
        const transactionManagementItem = getMenuItem(adminDropdown, MENU_ACTIONS.TRANSACTION_MANAGEMENT);
        if (transactionManagementItem) {
            transactionManagementItem.addEventListener('click', function(e) {
                console.log('Transaction Management item clicked');
                window.location.href = HTML_FILES.TRANSACTION_MANAGEMENT;
                adminDropdown.classList.remove('show');
            });
        }

        // Recurring Rule (v2.1.0)
        const recurringRuleItem = getMenuItem(adminDropdown, MENU_ACTIONS.RECURRING_RULE);
        if (recurringRuleItem) {
            recurringRuleItem.addEventListener('click', function(e) {
                console.log('Recurring Rule item clicked');
                window.location.href = HTML_FILES.RECURRING_RULE;
                adminDropdown.classList.remove('show');
            });
        }

        setupReportsSubmenu(adminDropdown);
    }
    
    // Setup login form
    const loginForm = document.getElementById('login-form-element');
    if (loginForm) {
        loginForm.addEventListener('submit', handleLoginSubmit);
    }
    
    // Setup admin registration form
    const adminSetupForm = document.getElementById('admin-setup-form');
    if (adminSetupForm) {
        adminSetupForm.addEventListener('submit', handleAdminSetup);
    }
    
    // Setup user registration form
    const userSetupForm = document.getElementById('user-setup-form');
    if (userSetupForm) {
        userSetupForm.addEventListener('submit', handleUserSetup);
    }

    // "Forgot the administrator password?" on the login form
    setupAdminRecovery();
    
    applyFontSize();
}

// Admin menu item that opens a page: go there and close the dropdown.
function setupAdminPageItem(adminDropdown, action, page) {
    const item = getMenuItem(adminDropdown, action);
    if (!item) {
        return;
    }
    item.addEventListener('click', function(e) {
        console.log(`Admin menu item clicked: ${action}`);
        window.location.href = page;
        adminDropdown.classList.remove('show');
    });
}

// Master Data submenu items
function setupMasterDataSubmenu(adminDropdown) {
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.USER_MANAGEMENT, HTML_FILES.USER_MANAGEMENT);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.CATEGORY_MANAGEMENT, HTML_FILES.CATEGORY_MANAGEMENT);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.ACCOUNT_MANAGEMENT, HTML_FILES.ACCOUNT_MANAGEMENT);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.SHOP_MANAGEMENT, HTML_FILES.SHOP_MANAGEMENT);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.MANUFACTURER_MANAGEMENT, HTML_FILES.MANUFACTURER_MANAGEMENT);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.PRODUCT_MANAGEMENT, HTML_FILES.PRODUCT_MANAGEMENT);
}

// Reports submenu items
function setupReportsSubmenu(adminDropdown) {
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.DASHBOARD, HTML_FILES.DASHBOARD);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.AGGREGATION_DAILY, HTML_FILES.AGGREGATION_DAILY);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.AGGREGATION_WEEKLY, HTML_FILES.AGGREGATION_WEEKLY);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.AGGREGATION_MONTHLY, HTML_FILES.AGGREGATION);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.AGGREGATION_YEARLY, HTML_FILES.AGGREGATION_YEARLY);
    setupAdminPageItem(adminDropdown, MENU_ACTIONS.AGGREGATION_PERIOD, HTML_FILES.AGGREGATION_PERIOD);
}

async function checkSetupNeeded() {
    const adminSetup = document.getElementById('admin-setup');
    const loginForm = document.getElementById('login-form');
    const appContent = document.getElementById('app-content');
    
    // Only run on login page (index.html)
    if (!adminSetup || !loginForm || !appContent) {
        return;
    }
    
    try {
        const needsSetup = await invoke('check_needs_setup');
        console.log('Needs setup:', needsSetup);

        // Setup would start next to users' data files it cannot open:
        // explain how to restore the backup instead.
        if (needsSetup && await invoke('check_common_database_missing')) {
            document.getElementById('common-database-missing')?.classList.remove('hidden');
            adminSetup.classList.add('hidden');
            loginForm.classList.add('hidden');
            appContent.classList.add('hidden');
            return;
        }

        if (needsSetup) {
            adminSetup.classList.remove('hidden');
            loginForm.classList.add('hidden');
            appContent.classList.add('hidden');
        } else {
            adminSetup.classList.add('hidden');
            // A session may still be active (e.g. "Back to Main" from a
            // management screen): show the app instead of the login form
            const authenticated = await session.isSessionAuthenticated().catch(() => false);
            if (authenticated) {
                isLoggedIn = true;
                loginForm.classList.add('hidden');
                appContent.classList.remove('hidden');
            } else {
                loginForm.classList.remove('hidden');
                appContent.classList.add('hidden');
                document.getElementById('username')?.focus();
            }
        }
    } catch (error) {
        console.error('Failed to check setup status:', error);
        // On error, assume setup is needed
        adminSetup.classList.remove('hidden');
        loginForm.classList.add('hidden');
        appContent.classList.add('hidden');
    }
}

async function handleAdminSetup(e) {
    e.preventDefault();
    console.log('Admin setup form submitted');
    
    // Surrounding whitespace is dropped (latent-scan2 C1): a stored "bono "
    // cannot be logged into with the visible "bono".
    const username = document.getElementById('admin-username').value.trim();
    const password = document.getElementById('admin-password').value;
    const passwordConfirm = document.getElementById('admin-password-confirm').value;
    const messageDiv = document.getElementById('setup-message');
    
    // Latent-audit L25: a whitespace-only username passes the input's
    // `required` attribute, but nobody could log in with it.
    if (!username || username.trim() === '') {
        messageDiv.textContent = i18n.t('error.username_required');
        messageDiv.className = 'message error';
        return;
    }

    if (!password || password.trim() === '') {
        messageDiv.textContent = i18n.t('error.password_empty');
        messageDiv.className = 'message error';
        return;
    }
    
    // Characters (code points), like the backend's chars().count()
    // (latent-audit L31).
    if ([...password].length < MIN_PASSWORD_LENGTH) {
        messageDiv.textContent = i18n.t('error.password_too_short');
        messageDiv.className = 'message error';
        return;
    }
    
    if (password !== passwordConfirm) {
        messageDiv.textContent = i18n.t('error.password_mismatch');
        messageDiv.className = 'message error';
        return;
    }
    
    try {
        const result = await invoke('register_admin', {
            username: username,
            password: password
        });
        
        messageDiv.textContent = i18n.t('admin.registration_success');
        messageDiv.className = 'message success';

        // The recovery code is shown once, before the login form.
        document.getElementById('admin-setup').classList.add('hidden');
        showRecoveryCode(result.recovery_code, () => {
            document.getElementById('login-form').classList.remove('hidden');
            document.getElementById('username')?.focus();
        });
        
    } catch (error) {
        console.error('Admin registration error:', error);
        // PR14 (Fable-5 #21): render the localised message the
        // structured ApiError maps to. Fall back to the generic
        // "registration failed" prefix + `formatApiError` when the
        // error is not one of the classified auth codes (mostly the
        // `database` code — the message text stays in the console
        // for triage but the user sees a clean localised toast).
        messageDiv.textContent =
            mapAuthErrorCode(error)
            || `${i18n.t('error.registration_failed')}: ${formatApiError(error)}`;
        messageDiv.className = 'message error';
    }
}

async function handleUserSetup(e) {
    e.preventDefault();
    console.log('User setup form submitted');
    
    // Surrounding whitespace is dropped (latent-scan2 C1).
    const username = document.getElementById('user-username').value.trim();
    const password = document.getElementById('user-password').value;
    const passwordConfirm = document.getElementById('user-password-confirm').value;
    const messageDiv = document.getElementById('user-setup-message');
    
    // Latent-audit L25: a whitespace-only username passes the input's
    // `required` attribute, but nobody could log in with it.
    if (!username || username.trim() === '') {
        messageDiv.textContent = i18n.t('error.username_required');
        messageDiv.className = 'message error';
        return;
    }

    if (!password || password.trim() === '') {
        messageDiv.textContent = i18n.t('error.password_empty');
        messageDiv.className = 'message error';
        return;
    }
    
    // Characters (code points), like the backend's chars().count()
    // (latent-audit L31).
    if ([...password].length < MIN_PASSWORD_LENGTH) {
        messageDiv.textContent = i18n.t('error.password_too_short');
        messageDiv.className = 'message error';
        return;
    }
    
    if (password !== passwordConfirm) {
        messageDiv.textContent = i18n.t('error.password_mismatch');
        messageDiv.className = 'message error';
        return;
    }
    
    try {
        const result = await invoke('register_user', {
            username: username,
            password: password
        });
        
        console.log('User registration result:', result);
        messageDiv.textContent = i18n.t('user.registration_success');
        messageDiv.className = 'message success';
        
        setTimeout(() => {
            document.getElementById('user-setup').classList.add('hidden');
            document.getElementById('app-content').classList.remove('hidden');
        }, 2000);
        
    } catch (error) {
        console.error('User registration error:', error);
        messageDiv.textContent =
            mapAuthErrorCode(error)
            || `${i18n.t('error.registration_failed')}: ${formatApiError(error)}`;
        messageDiv.className = 'message error';
    }
}

async function handleLoginSubmit(e) {
    e.preventDefault();
    console.log('Login form submitted');
    
    const username = document.getElementById('username').value;
    const password = document.getElementById('password').value;
    const messageDiv = document.getElementById('login-message');
    
    try {
        const user = await invoke('login_user', {
            username: username,
            password: password
        });
        
        
        messageDiv.textContent = i18n.t('login.success') + ' ' + i18n.t('login.welcome', { name: user.name });
        messageDiv.className = 'message success';

        // Until the user replaces a password the administrator set, say so
        // at every login (it stays on screen until closed).
        if (user.password_reset_dt) {
            showToast(formatPasswordResetNotice(user.password_reset_dt), { variant: 'warning', duration: 0 });
        }
        
        isLoggedIn = true;
        const generation = ++loginGeneration;

        // The administrator's first login after upgrading from the
        // single-database version creates their recovery code: shown once,
        // before anything else.
        if (user.recovery_code) {
            document.getElementById('login-form').classList.add('hidden');
            await new Promise((resolve) => showRecoveryCode(user.recovery_code, resolve));
            if (generation !== loginGeneration) return; // logged out meanwhile
            document.getElementById('login-form').classList.remove('hidden');
        }
        
        // Check if user setup is needed
        const needsUserSetup = await invoke('check_needs_user_setup');
        console.log('Needs user setup:', needsUserSetup);
        if (generation !== loginGeneration) return; // logged out meanwhile
        
        if (needsUserSetup) {
            // Show user registration form
            pendingLoginSwitch = setTimeout(() => {
                pendingLoginSwitch = null;
                document.getElementById('login-form').classList.add('hidden');
                document.getElementById('user-setup').classList.remove('hidden');
            }, 1000);
        } else {
            // Show app content
            pendingLoginSwitch = setTimeout(() => {
                pendingLoginSwitch = null;
                document.getElementById('login-form').classList.add('hidden');
                document.getElementById('app-content').classList.remove('hidden');
            }, 1000);
        }
        
    } catch (error) {
        console.error('Login error:', error);
        messageDiv.textContent =
            mapAuthErrorCode(error)
            || `${i18n.t('error.login_failed')}: ${formatApiError(error)}`;
        messageDiv.className = 'message error';
    }
}

async function handleLogout() {
    console.log('Logout clicked');
    
    try {
        // Clear session
        await session.clearSession();
        console.log('Session cleared');
    } catch (error) {
        // The backend session is still authenticated, so do not present the
        // user with a logged-out UI.
        console.error('Failed to clear session:', error);
        showToast(i18n.t('error.logout_failed') + ': ' + error, { variant: 'error' });
        return;
    }
    
    isLoggedIn = false;
    // A login that has not switched screens yet must not switch them now.
    loginGeneration++;
    clearTimeout(pendingLoginSwitch);
    pendingLoginSwitch = null;
    
    // Check if we're on the index page
    const loginForm = document.getElementById('login-form');
    const appContent = document.getElementById('app-content');
    
    // With the common database missing there is no one to log in: keep
    // only the restore guidance on screen.
    const isCommonDatabaseMissing = document.getElementById('common-database-missing')
        ?.classList.contains('hidden') === false;

    if (loginForm && appContent && isCommonDatabaseMissing) {
        appContent.classList.add('hidden');
    } else if (loginForm && appContent) {
        // Index page - clear login form and show it
        document.getElementById('username').value = '';
        document.getElementById('password').value = '';
        document.getElementById('login-message').textContent = '';
        loginForm.classList.remove('hidden');
        appContent.classList.add('hidden');
        // A recovery code shown at the administrator's first login after
        // the upgrade must not stay for the next person.
        hideRecoveryCode();
        // The setup forms are for a logged-in admin; leaving one on screen
        // next to the login form lets it be submitted without a session
        // (scan2-C6).
        document.getElementById('user-setup')?.classList.add('hidden');
        document.getElementById('admin-setup')?.classList.add('hidden');
        document.getElementById('username').focus();
    } else {
        // Management page - redirect to index
        window.location.href = HTML_FILES.INDEX;
    }
}

async function handleQuit() {
    console.log('Quit clicked');
    try {
        await invoke('handle_quit');
    } catch (error) {
        console.error('Quit failed:', error);
        showToast(i18n.t('error.quit_failed') + ': ' + error, { variant: 'error' });
    }
}

/**
 * Wire up the "File" menu for management-style pages (dashboard, aggregation, *-management).
 *
 * Handles three submenu items in the dropdown injected by `createMenuBar('management')`:
 *   - "Back to Main" → navigate to INDEX
 *   - "Logout"       → clear session, navigate to INDEX
 *   - "Quit"         → invoke `handle_quit`
 *
 * Pages used to duplicate this wiring inline; aggregation pages were missing the
 * submenu listeners entirely, so submenu clicks were silently dropped (v2.4.0 fix).
 * Submenu items are resolved by `data-i18n` key so DOM order changes don't break wiring.
 *
 * The toggle and the submenu items are guarded by separate flags: this runs after the
 * `DOMContentLoaded` handler above may already have wired the toggle, while the submenu
 * items are only ever wired here.
 */
export function setupFileMenuHandlers() {
    const fileMenu = document.getElementById('file-menu');
    const fileDropdown = document.getElementById('file-dropdown');
    if (!fileMenu || !fileDropdown) {
        console.warn('[setupFileMenuHandlers] file-menu or file-dropdown not found');
        return;
    }

    if (fileMenu.dataset.initialized !== 'true') {
        fileMenu.addEventListener('click', (e) => {
            e.stopPropagation();
            const isShown = fileDropdown.classList.contains('show');
            document.querySelectorAll('.dropdown').forEach((d) => {
                if (d !== fileDropdown) d.classList.remove('show');
            });
            fileDropdown.classList.toggle('show', !isShown);
        });

        fileDropdown.addEventListener('click', (e) => e.stopPropagation());

        fileMenu.dataset.initialized = 'true';
    }

    if (fileDropdown.dataset.itemsInitialized === 'true') {
        return;
    }
    fileDropdown.dataset.itemsInitialized = 'true';

    const backToMainItem = getMenuItem(fileDropdown, MENU_ACTIONS.BACK_TO_MAIN);
    const logoutItem = getMenuItem(fileDropdown, MENU_ACTIONS.LOGOUT);
    const quitItem = getMenuItem(fileDropdown, MENU_ACTIONS.QUIT);

    if (backToMainItem) {
        backToMainItem.addEventListener('click', (e) => {
            e.stopPropagation();
            window.location.href = HTML_FILES.INDEX;
        });
    }

    if (logoutItem) {
        logoutItem.addEventListener('click', async (e) => {
            e.preventDefault();
            e.stopPropagation();
            fileDropdown.classList.remove('show');
            try {
                await session.clearSession();
                window.location.href = HTML_FILES.INDEX;
            } catch (error) {
                console.error('Logout failed:', error);
                showToast(i18n.t('error.logout_failed') + ': ' + error, { variant: 'error' });
            }
        });
    }

    if (quitItem) {
        quitItem.addEventListener('click', async (e) => {
            e.preventDefault();
            e.stopPropagation();
            try {
                await invoke('handle_quit');
            } catch (error) {
                console.error('Quit failed:', error);
                showToast(i18n.t('error.quit_failed') + ': ' + error, { variant: 'error' });
            }
        });
    }
}

// Export functions for use in other modules.
// The language menu implementation lives in language-menu.js; it is
// re-exported here for pages that import it from menu.js.
export {
    setupLanguageMenuHandlers,
    setupLanguageMenu,
    handleLogout,
    handleQuit,
    setupCustomValidationMessages
};
