-- SQL_10000001: Create USERS table
--
-- ENCRYPTION_SALT: 16-byte cryptographically-random salt for the user's
-- Argon2 encryption-key derivation (used by services::encryption). Stored
-- per user so an attacker with a stolen DB cannot pre-compute a rainbow
-- table shared across every install — see Fable-5 review #15.
-- Column is BLOB and nullable so ALTER TABLE on legacy DBs succeeds;
-- the migration path backfills every existing row with a fresh salt.
CREATE TABLE IF NOT EXISTS USERS (
    USER_ID INTEGER NOT NULL,
    NAME VARCHAR(128) NOT NULL UNIQUE,
    PAW VARCHAR(128) NOT NULL,
    ROLE INTEGER NOT NULL,
    HOLIDAY_LOCALE TEXT DEFAULT 'JP',
    WEEK_START_DAY INTEGER DEFAULT 1,
    MONTH_PERIOD_START_DAY INTEGER DEFAULT 1,
    MONTH_PERIOD_HOLIDAY_SHIFT INTEGER DEFAULT 0,
    YEAR_PERIOD_START_MONTH INTEGER DEFAULT 1,
    YEAR_PERIOD_START_DAY INTEGER DEFAULT 1,
    ENCRYPTION_SALT BLOB,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID)
);

-- SQL_10000002: Create ENCRYPTED_FIELDS table
-- This table manages which fields are encrypted in the database
CREATE TABLE IF NOT EXISTS ENCRYPTED_FIELDS (
    FIELD_ID INTEGER NOT NULL,
    TABLE_NAME VARCHAR(128) NOT NULL,
    COLUMN_NAME VARCHAR(128) NOT NULL,
    DESCRIPTION VARCHAR(256),
    IS_ACTIVE INTEGER NOT NULL DEFAULT 1,
    ENTRY_DT DATETIME NOT NULL,
    PRIMARY KEY(FIELD_ID),
    UNIQUE(TABLE_NAME, COLUMN_NAME)
);

-- SQL_10000003: Create I18N_RESOURCES table
-- This table manages system multilingual text resources (menus, messages, labels)
CREATE TABLE IF NOT EXISTS I18N_RESOURCES (
    RESOURCE_ID INTEGER NOT NULL,
    RESOURCE_KEY VARCHAR(256) NOT NULL,
    LANG_CODE VARCHAR(10) NOT NULL,
    RESOURCE_VALUE TEXT NOT NULL,
    CATEGORY VARCHAR(64),
    DESCRIPTION VARCHAR(512),
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(RESOURCE_ID),
    UNIQUE(RESOURCE_KEY, LANG_CODE)
);

-- SQL_10000004: Create CATEGORY1 table (Major category)
CREATE TABLE IF NOT EXISTS CATEGORY1 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    DISPLAY_ORDER INTEGER NOT NULL,
    CATEGORY1_NAME VARCHAR(128) NOT NULL,
    IS_DISABLED INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE)
);

-- SQL_10000005: Create index for CATEGORY1
CREATE INDEX IF NOT EXISTS idx_category1_order ON CATEGORY1(USER_ID, DISPLAY_ORDER);
CREATE INDEX IF NOT EXISTS idx_category1_disabled ON CATEGORY1(USER_ID, IS_DISABLED);

-- SQL_10000006: Create CATEGORY2 table (Middle category)
CREATE TABLE IF NOT EXISTS CATEGORY2 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    DISPLAY_ORDER INTEGER NOT NULL,
    CATEGORY2_NAME VARCHAR(128) NOT NULL,
    IS_DISABLED INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE) ON DELETE CASCADE
);

-- SQL_10000007: Create index for CATEGORY2
CREATE INDEX IF NOT EXISTS idx_category2_parent ON CATEGORY2(USER_ID, CATEGORY1_CODE);
CREATE INDEX IF NOT EXISTS idx_category2_order ON CATEGORY2(USER_ID, CATEGORY1_CODE, DISPLAY_ORDER);
CREATE INDEX IF NOT EXISTS idx_category2_disabled ON CATEGORY2(USER_ID, IS_DISABLED);

-- SQL_10000008: Create CATEGORY3 table (Minor category)
CREATE TABLE IF NOT EXISTS CATEGORY3 (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    CATEGORY3_CODE VARCHAR(64) NOT NULL,
    DISPLAY_ORDER INTEGER NOT NULL,
    CATEGORY3_NAME VARCHAR(128) NOT NULL,
    IS_DISABLED INTEGER NOT NULL DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) REFERENCES CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) ON DELETE CASCADE
);

-- SQL_10000009: Create index for CATEGORY3
CREATE INDEX IF NOT EXISTS idx_category3_parent ON CATEGORY3(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE);
CREATE INDEX IF NOT EXISTS idx_category3_order ON CATEGORY3(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER);
CREATE INDEX IF NOT EXISTS idx_category3_disabled ON CATEGORY3(USER_ID, IS_DISABLED);

-- SQL_10000010: Create CATEGORY1_I18N table for multilingual support
CREATE TABLE IF NOT EXISTS CATEGORY1_I18N (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    LANG_CODE VARCHAR(10) NOT NULL,
    CATEGORY1_NAME_I18N VARCHAR(256) NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, LANG_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE) ON DELETE CASCADE
);

-- SQL_10000011: Create CATEGORY2_I18N table for multilingual support
CREATE TABLE IF NOT EXISTS CATEGORY2_I18N (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    LANG_CODE VARCHAR(10) NOT NULL,
    CATEGORY2_NAME_I18N VARCHAR(256) NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, LANG_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) REFERENCES CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) ON DELETE CASCADE
);

-- SQL_10000012: Create CATEGORY3_I18N table for multilingual support
CREATE TABLE IF NOT EXISTS CATEGORY3_I18N (
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(64) NOT NULL,
    CATEGORY2_CODE VARCHAR(64) NOT NULL,
    CATEGORY3_CODE VARCHAR(64) NOT NULL,
    LANG_CODE VARCHAR(10) NOT NULL,
    CATEGORY3_NAME_I18N VARCHAR(256) NOT NULL,
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE, LANG_CODE),
    FOREIGN KEY(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE) REFERENCES CATEGORY3(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE) ON DELETE CASCADE
);

-- SQL_10000013: OBSOLETE - Old TRANSACTIONS table removed
-- This table has been replaced by TRANSACTIONS_HEADER and TRANSACTIONS_DETAIL
-- See SQL_30000002 and SQL_30000003 below for the new schema

-- SQL_10000014: OBSOLETE - Old TRANSACTIONS indexes removed

-- SQL_10000015: Create indexes for I18N tables and I18N_RESOURCES
CREATE INDEX IF NOT EXISTS idx_i18n_lang_key ON I18N_RESOURCES(LANG_CODE, RESOURCE_KEY);
CREATE INDEX IF NOT EXISTS idx_i18n_category ON I18N_RESOURCES(CATEGORY);
CREATE INDEX IF NOT EXISTS idx_category1_i18n_lang ON CATEGORY1_I18N(LANG_CODE);
CREATE INDEX IF NOT EXISTS idx_category2_i18n_lang ON CATEGORY2_I18N(LANG_CODE);
CREATE INDEX IF NOT EXISTS idx_category3_i18n_lang ON CATEGORY3_I18N(LANG_CODE);

-- SQL_10000016: Insert default system language resources
-- Menu items
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES 
-- File menu
(1, 'menu.file', 'en', 'File', 'menu', 'File menu', datetime('now')),
(2, 'menu.file', 'ja', 'ファイル', 'menu', 'ファイルメニュー', datetime('now')),
(3, 'menu.login', 'en', 'Login', 'menu', 'Login menu item', datetime('now')),
(4, 'menu.login', 'ja', 'ログイン', 'menu', 'ログインメニュー項目', datetime('now')),
(5, 'menu.logout', 'en', 'Logout', 'menu', 'Logout menu item', datetime('now')),
(6, 'menu.logout', 'ja', 'ログアウト', 'menu', 'ログアウトメニュー項目', datetime('now')),
(7, 'menu.quit', 'en', 'Quit', 'menu', 'Quit menu item', datetime('now')),
(8, 'menu.quit', 'ja', '終了', 'menu', '終了メニュー項目', datetime('now')),

-- Settings menu
(9, 'menu.settings', 'en', 'Settings', 'menu', 'Settings menu', datetime('now')),
(10, 'menu.settings', 'ja', '設定', 'menu', '設定メニュー', datetime('now')),
(11, 'menu.language', 'en', 'Language', 'menu', 'Language submenu', datetime('now')),
(12, 'menu.language', 'ja', '言語', 'menu', '言語サブメニュー', datetime('now')),

-- Language options
(13, 'lang.english', 'en', 'English', 'language', 'English language option', datetime('now')),
(14, 'lang.english', 'ja', 'English', 'language', '英語オプション', datetime('now')),
(15, 'lang.japanese', 'en', '日本語 (Japanese)', 'language', 'Japanese language option', datetime('now')),
(16, 'lang.japanese', 'ja', '日本語', 'language', '日本語オプション', datetime('now')),

-- Language names
(17, 'lang.name.en', 'en', 'English', 'language', 'English language name', datetime('now')),
(18, 'lang.name.en', 'ja', '英語', 'language', '英語の名称', datetime('now')),
(19, 'lang.name.ja', 'en', 'Japanese', 'language', 'Japanese language name', datetime('now')),
(20, 'lang.name.ja', 'ja', '日本語', 'language', '日本語の名称', datetime('now')),

-- Messages
(21, 'msg.lang_changed', 'en', 'Language changed to {0}.', 'message', 'Language change confirmation', datetime('now')),
(22, 'msg.lang_changed', 'ja', '言語を{0}に変更しました。', 'message', '言語変更確認メッセージ', datetime('now')),
(23, 'msg.error', 'en', 'Error', 'message', 'Error message title', datetime('now')),
(24, 'msg.error', 'ja', 'エラー', 'message', 'エラーメッセージタイトル', datetime('now')),
(25, 'msg.success', 'en', 'Success', 'message', 'Success message title', datetime('now')),
(26, 'msg.success', 'ja', '成功', 'message', '成功メッセージタイトル', datetime('now')),
(27, 'msg.info', 'en', 'Information', 'message', 'Info message title', datetime('now')),
(28, 'msg.info', 'ja', '情報', 'message', '情報メッセージタイトル', datetime('now')),

-- Admin setup
(101, 'admin.setup_title', 'en', 'Initial Setup - Register Administrator', 'admin', 'Admin setup page title', datetime('now')),
(102, 'admin.setup_title', 'ja', '初期設定 - 管理者登録', 'admin', '管理者設定ページタイトル', datetime('now')),
(103, 'admin.username', 'en', 'Username:', 'admin', 'Username label', datetime('now')),
(104, 'admin.username', 'ja', 'ユーザー名:', 'admin', 'ユーザー名ラベル', datetime('now')),
(105, 'admin.password', 'en', 'Password (minimum 16 characters):', 'admin', 'Password label', datetime('now')),
(106, 'admin.password', 'ja', 'パスワード (最低16文字):', 'admin', 'パスワードラベル', datetime('now')),
(107, 'admin.password_confirm', 'en', 'Password (Confirm):', 'admin', 'Password confirmation label', datetime('now')),
(108, 'admin.password_confirm', 'ja', 'パスワード (確認):', 'admin', 'パスワード確認ラベル', datetime('now')),
(109, 'admin.register_button', 'en', 'Register Administrator', 'admin', 'Register button text', datetime('now')),
(110, 'admin.register_button', 'ja', '管理者を登録', 'admin', '登録ボタンテキスト', datetime('now')),
(111, 'admin.registration_success', 'en', 'Administrator registered successfully! Please login.', 'admin', 'Registration success message', datetime('now')),
(112, 'admin.registration_success', 'ja', '管理者の登録に成功しました！ログインしてください。', 'admin', '登録成功メッセージ', datetime('now')),

-- User setup
(201, 'user.setup_title', 'en', 'Register General User Account', 'user', 'User setup page title', datetime('now')),
(202, 'user.setup_title', 'ja', '一般ユーザーアカウント登録', 'user', 'ユーザー設定ページタイトル', datetime('now')),
(203, 'user.setup_description', 'en', 'Create a standard user account for daily use.', 'user', 'User setup description', datetime('now')),
(204, 'user.setup_description', 'ja', '普段使うための標準ユーザーアカウントを作成します。', 'user', 'ユーザー設定説明', datetime('now')),
(205, 'user.username', 'en', 'Username:', 'user', 'Username label', datetime('now')),
(206, 'user.username', 'ja', 'ユーザー名:', 'user', 'ユーザー名ラベル', datetime('now')),
(207, 'user.password', 'en', 'Password (minimum 16 characters):', 'user', 'Password label', datetime('now')),
(208, 'user.password', 'ja', 'パスワード (最低16文字):', 'user', 'パスワードラベル', datetime('now')),
(209, 'user.password_confirm', 'en', 'Password (Confirm):', 'user', 'Password confirmation label', datetime('now')),
(210, 'user.password_confirm', 'ja', 'パスワード (確認):', 'user', 'パスワード確認ラベル', datetime('now')),
(211, 'user.register_button', 'en', 'Register User', 'user', 'Register button text', datetime('now')),
(212, 'user.register_button', 'ja', 'ユーザーを登録', 'user', '登録ボタンテキスト', datetime('now')),
(213, 'user.registration_success', 'en', 'User registered successfully!', 'user', 'Registration success message', datetime('now')),
(214, 'user.registration_success', 'ja', 'ユーザーの登録に成功しました！', 'user', '登録成功メッセージ', datetime('now')),

-- Login
(301, 'login.title', 'en', 'Login', 'login', 'Login page title', datetime('now')),
(302, 'login.title', 'ja', 'ログイン', 'login', 'ログインページタイトル', datetime('now')),
(303, 'login.username', 'en', 'Username:', 'login', 'Username label', datetime('now')),
(304, 'login.username', 'ja', 'ユーザー名:', 'login', 'ユーザー名ラベル', datetime('now')),
(305, 'login.password', 'en', 'Password:', 'login', 'Password label', datetime('now')),
(306, 'login.password', 'ja', 'パスワード:', 'login', 'パスワードラベル', datetime('now')),
(307, 'login.button', 'en', 'Login', 'login', 'Login button text', datetime('now')),
(308, 'login.button', 'ja', 'ログイン', 'login', 'ログインボタンテキスト', datetime('now')),
(309, 'login.success', 'en', 'Login successful!', 'login', 'Login success message', datetime('now')),
(310, 'login.success', 'ja', 'ログインに成功しました！', 'login', 'ログイン成功メッセージ', datetime('now')),

-- App
(401, 'app.welcome', 'en', 'Welcome to KakeiBon', 'app', 'Welcome message', datetime('now')),
(402, 'app.welcome', 'ja', 'KakeiBonへようこそ', 'app', 'ウェルカムメッセージ', datetime('now')),
(403, 'app.logged_in', 'en', 'You are logged in successfully!', 'app', 'Logged in message', datetime('now')),
(404, 'app.logged_in', 'ja', 'ログインに成功しました！', 'app', 'ログイン完了メッセージ', datetime('now')),

-- Error messages
(501, 'error.password_empty', 'en', 'Password cannot be empty!', 'error', 'Empty password error', datetime('now')),
(502, 'error.password_empty', 'ja', 'パスワードを入力してください！', 'error', '空のパスワードエラー', datetime('now')),
(503, 'error.password_too_short', 'en', 'Password must be at least 16 characters long!', 'error', 'Password too short error', datetime('now')),
(504, 'error.password_too_short', 'ja', 'パスワードは最低16文字必要です！', 'error', 'パスワード短すぎエラー', datetime('now')),
(505, 'error.password_mismatch', 'en', 'Passwords do not match!', 'error', 'Password mismatch error', datetime('now')),
(506, 'error.password_mismatch', 'ja', 'パスワードが一致しません！', 'error', 'パスワード不一致エラー', datetime('now')),
(507, 'error.registration_failed', 'en', 'Registration failed', 'error', 'Registration failure message', datetime('now')),
(508, 'error.registration_failed', 'ja', '登録に失敗しました', 'error', '登録失敗メッセージ', datetime('now')),
(509, 'error.login_failed', 'en', 'Login failed', 'error', 'Login failure message', datetime('now')),
(510, 'error.login_failed', 'ja', 'ログインに失敗しました', 'error', 'ログイン失敗メッセージ', datetime('now')),

-- Admin menu
(511, 'menu.admin', 'en', 'Admin', 'menu', 'Admin menu', datetime('now')),
(512, 'menu.admin', 'ja', '管理', 'menu', '管理メニュー', datetime('now')),
(513, 'menu.user_management', 'en', 'User Management', 'menu', 'User management menu item', datetime('now')),
(514, 'menu.user_management', 'ja', 'ユーザー管理', 'menu', 'ユーザー管理メニュー項目', datetime('now')),
(515, 'menu.category_management', 'en', 'Category Management', 'menu', 'Category management menu item', datetime('now')),
(516, 'menu.category_management', 'ja', '費目管理', 'menu', '費目管理メニュー項目', datetime('now')),
(723, 'menu.account_management', 'en', 'Account Management', 'menu', 'Account management menu item', datetime('now')),
(724, 'menu.account_management', 'ja', '口座管理', 'menu', '口座管理メニュー項目', datetime('now')),
(725, 'menu.transaction_management', 'en', 'Transaction Management', 'menu', 'Transaction management menu item', datetime('now')),
(726, 'menu.transaction_management', 'ja', '入出金管理', 'menu', '入出金管理メニュー項目', datetime('now')),
(517, 'menu.back_to_main', 'en', 'Back to Main', 'menu', 'Back to main menu item', datetime('now')),
(518, 'menu.back_to_main', 'ja', 'メインに戻る', 'menu', 'メインに戻るメニュー項目', datetime('now')),

-- Font size menu
(519, 'menu.font_size', 'en', 'Font Size', 'menu', 'Font size menu', datetime('now')),
(520, 'menu.font_size', 'ja', 'フォントサイズ', 'menu', 'フォントサイズメニュー', datetime('now')),
(521, 'font_size.small', 'en', 'Small', 'font_size', 'Small font size', datetime('now')),
(522, 'font_size.small', 'ja', '小', 'font_size', '小フォント', datetime('now')),
(523, 'font_size.medium', 'en', 'Medium', 'font_size', 'Medium font size', datetime('now')),
(524, 'font_size.medium', 'ja', '中', 'font_size', '中フォント', datetime('now')),
(525, 'font_size.large', 'en', 'Large', 'font_size', 'Large font size', datetime('now')),
(526, 'font_size.large', 'ja', '大', 'font_size', '大フォント', datetime('now')),
(527, 'font_size.custom', 'en', 'Custom', 'font_size', 'Custom font size', datetime('now')),
(528, 'font_size.custom', 'ja', 'カスタム', 'font_size', 'カスタムフォント', datetime('now')),
(529, 'font_size.modal_title', 'en', 'Font Size Settings', 'font_size', 'Font size modal title', datetime('now')),
(530, 'font_size.modal_title', 'ja', 'フォントサイズ設定', 'font_size', 'フォントサイズモーダルタイトル', datetime('now')),
(531, 'font_size.preset', 'en', 'Preset:', 'font_size', 'Preset label', datetime('now')),
(532, 'font_size.preset', 'ja', 'プリセット:', 'font_size', 'プリセットラベル', datetime('now')),
(533, 'font_size.percentage', 'en', 'Percentage:', 'font_size', 'Percentage label', datetime('now')),
(534, 'font_size.percentage', 'ja', 'パーセンテージ:', 'font_size', 'パーセンテージラベル', datetime('now')),

-- User Management
(601, 'user_mgmt.title', 'en', 'User Management', 'user_mgmt', 'User management page title', datetime('now')),
(602, 'user_mgmt.title', 'ja', 'ユーザー管理', 'user_mgmt', 'ユーザー管理ページタイトル', datetime('now')),
(603, 'user_mgmt.user_list', 'en', 'User List', 'user_mgmt', 'User list section title', datetime('now')),
(604, 'user_mgmt.user_list', 'ja', 'ユーザー一覧', 'user_mgmt', 'ユーザー一覧セクションタイトル', datetime('now')),
(605, 'user_mgmt.add_user', 'en', 'Add User', 'user_mgmt', 'Add user button', datetime('now')),
(606, 'user_mgmt.add_user', 'ja', 'ユーザー追加', 'user_mgmt', 'ユーザー追加ボタン', datetime('now')),
(607, 'user_mgmt.edit_user', 'en', 'Edit User', 'user_mgmt', 'Edit user modal title', datetime('now')),
(608, 'user_mgmt.edit_user', 'ja', 'ユーザー編集', 'user_mgmt', 'ユーザー編集モーダルタイトル', datetime('now')),
(609, 'user_mgmt.delete_user', 'en', 'Delete User', 'user_mgmt', 'Delete user modal title', datetime('now')),
(610, 'user_mgmt.delete_user', 'ja', 'ユーザー削除', 'user_mgmt', 'ユーザー削除モーダルタイトル', datetime('now')),
(611, 'user_mgmt.user_id', 'en', 'User ID', 'user_mgmt', 'User ID column header', datetime('now')),
(612, 'user_mgmt.user_id', 'ja', 'ユーザーID', 'user_mgmt', 'ユーザーIDカラムヘッダー', datetime('now')),
(613, 'user_mgmt.username', 'en', 'Username:', 'user_mgmt', 'Username column header', datetime('now')),
(614, 'user_mgmt.username', 'ja', 'ユーザー名:', 'user_mgmt', 'ユーザー名カラムヘッダー', datetime('now')),
(615, 'user_mgmt.role', 'en', 'Role', 'user_mgmt', 'Role column header', datetime('now')),
(616, 'user_mgmt.role', 'ja', '権限', 'user_mgmt', '権限カラムヘッダー', datetime('now')),
(617, 'user_mgmt.created_at', 'en', 'Created At', 'user_mgmt', 'Created at column header', datetime('now')),
(618, 'user_mgmt.created_at', 'ja', '作成日時', 'user_mgmt', '作成日時カラムヘッダー', datetime('now')),
(619, 'user_mgmt.updated_at', 'en', 'Updated At', 'user_mgmt', 'Updated at column header', datetime('now')),
(620, 'user_mgmt.updated_at', 'ja', '更新日時', 'user_mgmt', '更新日時カラムヘッダー', datetime('now')),
(621, 'user_mgmt.actions', 'en', 'Actions', 'user_mgmt', 'Actions column header', datetime('now')),
(622, 'user_mgmt.actions', 'ja', '操作', 'user_mgmt', '操作カラムヘッダー', datetime('now')),
(623, 'user_mgmt.edit', 'en', 'Edit', 'user_mgmt', 'Edit button', datetime('now')),
(624, 'user_mgmt.edit', 'ja', '編集', 'user_mgmt', '編集ボタン', datetime('now')),
(625, 'user_mgmt.delete', 'en', 'Delete', 'user_mgmt', 'Delete button', datetime('now')),
(626, 'user_mgmt.delete', 'ja', '削除', 'user_mgmt', '削除ボタン', datetime('now')),
(627, 'user_mgmt.save', 'en', 'Save', 'user_mgmt', 'Save button', datetime('now')),
(628, 'user_mgmt.save', 'ja', '保存', 'user_mgmt', '保存ボタン', datetime('now')),
(629, 'user_mgmt.cancel', 'en', 'Cancel', 'user_mgmt', 'Cancel button', datetime('now')),
(630, 'user_mgmt.cancel', 'ja', 'キャンセル', 'user_mgmt', 'キャンセルボタン', datetime('now')),
(631, 'user_mgmt.password', 'en', 'Password (minimum 16 characters):', 'user_mgmt', 'Password label', datetime('now')),
(632, 'user_mgmt.password', 'ja', 'パスワード (最低16文字):', 'user_mgmt', 'パスワードラベル', datetime('now')),
(633, 'user_mgmt.password_confirm', 'en', 'Password (Confirm):', 'user_mgmt', 'Password confirmation label', datetime('now')),
(634, 'user_mgmt.password_confirm', 'ja', 'パスワード (確認):', 'user_mgmt', 'パスワード確認ラベル', datetime('now')),
(635, 'user_mgmt.role_admin', 'en', 'Admin', 'user_mgmt', 'Admin role badge', datetime('now')),
(636, 'user_mgmt.role_admin', 'ja', '管理者', 'user_mgmt', '管理者権限バッジ', datetime('now')),
(637, 'user_mgmt.role_user', 'en', 'User', 'user_mgmt', 'User role badge', datetime('now')),
(638, 'user_mgmt.role_user', 'ja', '一般', 'user_mgmt', '一般ユーザー権限バッジ', datetime('now')),
(639, 'user_mgmt.delete_confirmation', 'en', 'Are you sure you want to delete this user?', 'user_mgmt', 'Delete confirmation message', datetime('now')),
(640, 'user_mgmt.delete_confirmation', 'ja', 'このユーザーを削除してもよろしいですか？', 'user_mgmt', '削除確認メッセージ', datetime('now')),
(641, 'user_mgmt.no_users', 'en', 'No users found', 'user_mgmt', 'No users message', datetime('now')),
(642, 'user_mgmt.no_users', 'ja', 'ユーザーが見つかりません', 'user_mgmt', 'ユーザーなしメッセージ', datetime('now')),
(643, 'user_mgmt.loading', 'en', 'Loading...', 'user_mgmt', 'Loading message', datetime('now')),
(644, 'user_mgmt.loading', 'ja', '読み込み中...', 'user_mgmt', '読み込み中メッセージ', datetime('now')),
(645, 'user_mgmt.creating', 'en', 'Creating user...', 'user_mgmt', 'Creating user message', datetime('now')),
(646, 'user_mgmt.creating', 'ja', 'ユーザーを作成中...', 'user_mgmt', 'ユーザー作成中メッセージ', datetime('now')),
(647, 'user_mgmt.updating', 'en', 'Updating user...', 'user_mgmt', 'Updating user message', datetime('now')),
(648, 'user_mgmt.updating', 'ja', 'ユーザーを更新中...', 'user_mgmt', 'ユーザー更新中メッセージ', datetime('now')),
(649, 'user_mgmt.deleting', 'en', 'Deleting user...', 'user_mgmt', 'Deleting user message', datetime('now')),
(650, 'user_mgmt.deleting', 'ja', 'ユーザーを削除中...', 'user_mgmt', 'ユーザー削除中メッセージ', datetime('now')),
(651, 'user_mgmt.user_created', 'en', 'User created successfully!', 'user_mgmt', 'User created success message', datetime('now')),
(652, 'user_mgmt.user_created', 'ja', 'ユーザーを作成しました！', 'user_mgmt', 'ユーザー作成成功メッセージ', datetime('now')),
(653, 'user_mgmt.user_updated', 'en', 'User updated successfully!', 'user_mgmt', 'User updated success message', datetime('now')),
(654, 'user_mgmt.user_updated', 'ja', 'ユーザーを更新しました！', 'user_mgmt', 'ユーザー更新成功メッセージ', datetime('now')),
(655, 'user_mgmt.user_deleted', 'en', 'User deleted successfully!', 'user_mgmt', 'User deleted success message', datetime('now')),
(656, 'user_mgmt.user_deleted', 'ja', 'ユーザーを削除しました！', 'user_mgmt', 'ユーザー削除成功メッセージ', datetime('now')),
(657, 'error.load_users_failed', 'en', 'Failed to load users', 'error', 'Load users error', datetime('now')),
(658, 'error.load_users_failed', 'ja', 'ユーザーの読み込みに失敗しました', 'error', 'ユーザー読み込みエラー', datetime('now')),
(659, 'error.save_user_failed', 'en', 'Failed to save user', 'error', 'Save user error', datetime('now')),
(660, 'error.save_user_failed', 'ja', 'ユーザーの保存に失敗しました', 'error', 'ユーザー保存エラー', datetime('now')),
(661, 'error.delete_user_failed', 'en', 'Failed to delete user', 'error', 'Delete user error', datetime('now')),
(662, 'error.delete_user_failed', 'ja', 'ユーザーの削除に失敗しました', 'error', 'ユーザー削除エラー', datetime('now')),

-- Category Management
(663, 'category_mgmt.title', 'en', 'Category Management', 'category_mgmt', 'Category management page title', datetime('now')),
(664, 'category_mgmt.title', 'ja', '費目管理', 'category_mgmt', '費目管理ページタイトル', datetime('now')),
(665, 'category_mgmt.category_tree', 'en', 'Category Tree', 'category_mgmt', 'Category tree section title', datetime('now')),
(666, 'category_mgmt.category_tree', 'ja', '費目ツリー', 'category_mgmt', '費目ツリーセクションタイトル', datetime('now')),
(667, 'category_mgmt.add_category1', 'en', 'Add Major Category', 'category_mgmt', 'Add major category button', datetime('now')),
(668, 'category_mgmt.add_category1', 'ja', '大分類を追加', 'category_mgmt', '大分類追加ボタン', datetime('now')),
(669, 'category_mgmt.add_category2', 'en', 'Add Medium Category', 'category_mgmt', 'Add medium category button', datetime('now')),
(670, 'category_mgmt.add_category2', 'ja', '中分類を追加', 'category_mgmt', '中分類追加ボタン', datetime('now')),
(671, 'category_mgmt.add_category3', 'en', 'Add Minor Category', 'category_mgmt', 'Add minor category button', datetime('now')),
(672, 'category_mgmt.add_category3', 'ja', '小分類を追加', 'category_mgmt', '小分類追加ボタン', datetime('now')),
(673, 'category_mgmt.edit_category1', 'en', 'Edit Major Category', 'category_mgmt', 'Edit major category modal title', datetime('now')),
(674, 'category_mgmt.edit_category1', 'ja', '大分類を編集', 'category_mgmt', '大分類編集モーダルタイトル', datetime('now')),
(675, 'category_mgmt.edit_category2', 'en', 'Edit Medium Category', 'category_mgmt', 'Edit medium category modal title', datetime('now')),
(676, 'category_mgmt.edit_category2', 'ja', '中分類を編集', 'category_mgmt', '中分類編集モーダルタイトル', datetime('now')),
(677, 'category_mgmt.edit_category3', 'en', 'Edit Minor Category', 'category_mgmt', 'Edit minor category modal title', datetime('now')),
(678, 'category_mgmt.edit_category3', 'ja', '小分類を編集', 'category_mgmt', '小分類編集モーダルタイトル', datetime('now')),
(679, 'category_mgmt.name_ja', 'en', 'Name (Japanese)', 'category_mgmt', 'Japanese name label', datetime('now')),
(680, 'category_mgmt.name_ja', 'ja', '名前（日本語）', 'category_mgmt', '日本語名ラベル', datetime('now')),
(681, 'category_mgmt.name_en', 'en', 'Name (English)', 'category_mgmt', 'English name label', datetime('now')),
(682, 'category_mgmt.name_en', 'ja', '名前（英語）', 'category_mgmt', '英語名ラベル', datetime('now')),
(683, 'category_mgmt.display_order', 'en', 'Display Order', 'category_mgmt', 'Display order label', datetime('now')),
(684, 'category_mgmt.display_order', 'ja', '表示順', 'category_mgmt', '表示順ラベル', datetime('now')),
(685, 'category_mgmt.parent_category', 'en', 'Parent Category', 'category_mgmt', 'Parent category label', datetime('now')),
(686, 'category_mgmt.parent_category', 'ja', '親カテゴリ', 'category_mgmt', '親カテゴリラベル', datetime('now')),
(687, 'category_mgmt.add_sub', 'en', 'Add Subcategory', 'category_mgmt', 'Add subcategory button', datetime('now')),
(688, 'category_mgmt.add_sub', 'ja', 'サブカテゴリ追加', 'category_mgmt', 'サブカテゴリ追加ボタン', datetime('now')),
(689, 'category_mgmt.order', 'en', 'Order', 'category_mgmt', 'Order label', datetime('now')),
(690, 'category_mgmt.order', 'ja', '順序', 'category_mgmt', '順序ラベル', datetime('now')),
(691, 'category_mgmt.no_categories', 'en', 'No categories found', 'category_mgmt', 'No categories message', datetime('now')),
(692, 'category_mgmt.no_categories', 'ja', 'カテゴリがありません', 'category_mgmt', 'カテゴリなしメッセージ', datetime('now')),

-- Common resources (additional)
(693, 'common.edit', 'en', 'Edit', 'common', 'Edit button', datetime('now')),
(694, 'common.edit', 'ja', '編集', 'common', '編集ボタン', datetime('now')),
(695, 'common.save', 'en', 'Save', 'common', 'Save button', datetime('now')),
(696, 'common.save', 'ja', '保存', 'common', '保存ボタン', datetime('now')),
(697, 'common.cancel', 'en', 'Cancel', 'common', 'Cancel button', datetime('now')),
(698, 'common.cancel', 'ja', 'キャンセル', 'common', 'キャンセルボタン', datetime('now')),
(699, 'common.loading', 'en', 'Loading...', 'common', 'Loading message', datetime('now')),
(700, 'common.loading', 'ja', '読み込み中...', 'common', '読み込み中メッセージ', datetime('now')),

-- Category management error messages
(701, 'error.category_name_required', 'en', 'Please enter at least one name (Japanese or English)', 'error', 'Category name required error', datetime('now')),
(702, 'error.category_name_required', 'ja', '名前を少なくとも1つ入力してください（日本語または英語）', 'error', '費目名必須エラー', datetime('now')),
(703, 'error.category_save_failed', 'en', 'Failed to save', 'error', 'Category save error', datetime('now')),
(704, 'error.category_save_failed', 'ja', '保存に失敗しました', 'error', '費目保存エラー', datetime('now')),
(705, 'error.category_move_failed', 'en', 'Failed to move category', 'error', 'Category move error', datetime('now')),
(706, 'error.category_move_failed', 'ja', '費目の移動に失敗しました', 'error', '費目移動エラー', datetime('now')),
(707, 'error.category_load_failed', 'en', 'Failed to load categories', 'error', 'Category load error', datetime('now')),
(708, 'error.category_load_failed', 'ja', '費目の読み込みに失敗しました', 'error', '費目読み込みエラー', datetime('now')),

-- Language and font size error messages
(709, 'error.language_change_failed', 'en', 'Failed to change language', 'error', 'Language change error', datetime('now')),
(710, 'error.language_change_failed', 'ja', '言語の変更に失敗しました', 'error', '言語変更エラー', datetime('now')),
(711, 'error.font_size_change_failed', 'en', 'Failed to change font size', 'error', 'Font size change error', datetime('now')),
(712, 'error.font_size_change_failed', 'ja', 'フォントサイズの変更に失敗しました', 'error', 'フォントサイズ変更エラー', datetime('now')),
(713, 'error.font_size_apply_failed', 'en', 'Failed to apply font size', 'error', 'Font size apply error', datetime('now')),
(714, 'error.font_size_apply_failed', 'ja', 'フォントサイズの適用に失敗しました', 'error', 'フォントサイズ適用エラー', datetime('now')),

-- HTML5 validation messages
(715, 'validation.required', 'en', 'Please fill out this field', 'validation', 'Required field validation message', datetime('now')),
(716, 'validation.required', 'ja', 'このフィールドを入力してください', 'validation', '必須フィールドのバリデーションメッセージ', datetime('now')),
(717, 'common.saving', 'en', 'Saving...', 'common', 'Saving in progress', datetime('now')),
(718, 'common.saving', 'ja', '保存中...', 'common', '保存処理中', datetime('now')),
(719, 'error.category_duplicate_name', 'en', 'Category name "{0}" already exists', 'error', 'Duplicate category name error', datetime('now')),
(720, 'error.category_duplicate_name', 'ja', '費目名「{0}」は既に存在します', 'error', '重複費目名エラー', datetime('now')),
(721, 'category_mgmt.error_load_category', 'en', 'Failed to load category data', 'category_mgmt', 'Category data load error', datetime('now')),
(722, 'category_mgmt.error_load_category', 'ja', '費目データの読み込みに失敗しました', 'category_mgmt', '費目データ読み込みエラー', datetime('now')),

-- Account Management
(727, 'account_mgmt.title', 'en', 'Account Management', 'account_mgmt', 'Account management page title', datetime('now')),
(728, 'account_mgmt.title', 'ja', '口座管理', 'account_mgmt', '口座管理ページタイトル', datetime('now')),
(729, 'account_mgmt.account_list', 'en', 'Account List', 'account_mgmt', 'Account list section title', datetime('now')),
(730, 'account_mgmt.account_list', 'ja', '口座一覧', 'account_mgmt', '口座一覧セクションタイトル', datetime('now')),
(731, 'account_mgmt.add_account', 'en', 'Add Account', 'account_mgmt', 'Add account button', datetime('now')),
(732, 'account_mgmt.add_account', 'ja', '口座追加', 'account_mgmt', '口座追加ボタン', datetime('now')),
(733, 'account_mgmt.edit_account', 'en', 'Edit Account', 'account_mgmt', 'Edit account modal title', datetime('now')),
(734, 'account_mgmt.edit_account', 'ja', '口座編集', 'account_mgmt', '口座編集モーダルタイトル', datetime('now')),
(735, 'account_mgmt.account_code', 'en', 'Account Code', 'account_mgmt', 'Account code label', datetime('now')),
(736, 'account_mgmt.account_code', 'ja', '口座コード', 'account_mgmt', '口座コードラベル', datetime('now')),
(737, 'account_mgmt.account_name', 'en', 'Account Name', 'account_mgmt', 'Account name label', datetime('now')),
(738, 'account_mgmt.account_name', 'ja', '口座名', 'account_mgmt', '口座名ラベル', datetime('now')),
(739, 'account_mgmt.template', 'en', 'Template', 'account_mgmt', 'Template label', datetime('now')),
(740, 'account_mgmt.template', 'ja', 'テンプレート', 'account_mgmt', 'テンプレートラベル', datetime('now')),
(741, 'account_mgmt.initial_balance', 'en', 'Initial Balance', 'account_mgmt', 'Initial balance label', datetime('now')),
(742, 'account_mgmt.initial_balance', 'ja', '初期残高', 'account_mgmt', '初期残高ラベル', datetime('now')),
(743, 'account_mgmt.display_order', 'en', 'Display Order', 'account_mgmt', 'Display order label', datetime('now')),
(744, 'account_mgmt.display_order', 'ja', '表示順', 'account_mgmt', '表示順ラベル', datetime('now')),
(745, 'account_mgmt.no_accounts', 'en', 'No accounts found', 'account_mgmt', 'No accounts message', datetime('now')),
(746, 'account_mgmt.no_accounts', 'ja', '口座が見つかりません', 'account_mgmt', '口座なしメッセージ', datetime('now')),

-- Transaction Management
(747, 'transaction_mgmt.title', 'en', 'Transaction Management', 'transaction_mgmt', 'Transaction management page title', datetime('now')),
(748, 'transaction_mgmt.title', 'ja', '入出金管理', 'transaction_mgmt', '入出金管理ページタイトル', datetime('now')),
(749, 'transaction_mgmt.transaction_list', 'en', 'Transaction List', 'transaction_mgmt', 'Transaction list section title', datetime('now')),
(750, 'transaction_mgmt.transaction_list', 'ja', '入出金一覧', 'transaction_mgmt', '入出金一覧セクションタイトル', datetime('now')),
(751, 'transaction_mgmt.add_transaction', 'en', 'Add Transaction', 'transaction_mgmt', 'Add transaction button', datetime('now')),
(752, 'transaction_mgmt.add_transaction', 'ja', '入出金追加', 'transaction_mgmt', '入出金追加ボタン', datetime('now')),
(753, 'transaction_mgmt.edit_transaction', 'en', 'Edit Transaction', 'transaction_mgmt', 'Edit transaction modal title', datetime('now')),
(754, 'transaction_mgmt.edit_transaction', 'ja', '入出金編集', 'transaction_mgmt', '入出金編集モーダルタイトル', datetime('now')),
(755, 'transaction_mgmt.transaction_date', 'en', 'Transaction Date', 'transaction_mgmt', 'Transaction date label', datetime('now')),
(756, 'transaction_mgmt.transaction_date', 'ja', '取引日時', 'transaction_mgmt', '取引日時ラベル', datetime('now')),
(757, 'transaction_mgmt.category1', 'en', 'Category (Major)', 'transaction_mgmt', 'Major category label', datetime('now')),
(758, 'transaction_mgmt.category1', 'ja', '費目（大分類）', 'transaction_mgmt', '大分類ラベル', datetime('now')),
(759, 'transaction_mgmt.from_account', 'en', 'From Account', 'transaction_mgmt', 'From account label', datetime('now')),
(760, 'transaction_mgmt.from_account', 'ja', '出金元', 'transaction_mgmt', '出金元ラベル', datetime('now')),
(761, 'transaction_mgmt.to_account', 'en', 'To Account', 'transaction_mgmt', 'To account label', datetime('now')),
(762, 'transaction_mgmt.to_account', 'ja', '入金先', 'transaction_mgmt', '入金先ラベル', datetime('now')),
(763, 'transaction_mgmt.total_amount', 'en', 'Total Amount', 'transaction_mgmt', 'Total amount label', datetime('now')),
(764, 'transaction_mgmt.total_amount', 'ja', '合計金額', 'transaction_mgmt', '合計金額ラベル', datetime('now')),
(765, 'transaction_mgmt.tax_rounding', 'en', 'Tax Rounding', 'transaction_mgmt', 'Tax rounding label', datetime('now')),
(766, 'transaction_mgmt.tax_rounding', 'ja', '税額端数処理', 'transaction_mgmt', '税額端数処理ラベル', datetime('now')),
(767, 'transaction_mgmt.round_down', 'en', 'Round Down', 'transaction_mgmt', 'Round down option', datetime('now')),
(768, 'transaction_mgmt.round_down', 'ja', '切り捨て', 'transaction_mgmt', '切り捨てオプション', datetime('now')),
(769, 'transaction_mgmt.round_half', 'en', 'Round Half', 'transaction_mgmt', 'Round half option', datetime('now')),
(770, 'transaction_mgmt.round_half', 'ja', '四捨五入', 'transaction_mgmt', '四捨五入オプション', datetime('now')),
(771, 'transaction_mgmt.round_up', 'en', 'Round Up', 'transaction_mgmt', 'Round up option', datetime('now')),
(772, 'transaction_mgmt.round_up', 'ja', '切り上げ', 'transaction_mgmt', '切り上げオプション', datetime('now')),
(773, 'transaction_mgmt.memo', 'en', 'Memo', 'transaction_mgmt', 'Memo label', datetime('now')),
(774, 'transaction_mgmt.memo', 'ja', 'メモ', 'transaction_mgmt', 'メモラベル', datetime('now')),
(775, 'transaction_mgmt.no_transactions', 'en', 'No transactions found', 'transaction_mgmt', 'No transactions message', datetime('now')),
(776, 'transaction_mgmt.no_transactions', 'ja', '入出金データが見つかりません', 'transaction_mgmt', '入出金なしメッセージ', datetime('now')),
(777, 'transaction_mgmt.show_filters', 'en', 'Show Filters', 'transaction_mgmt', 'Show filters button', datetime('now')),
(778, 'transaction_mgmt.show_filters', 'ja', 'フィルタ表示', 'transaction_mgmt', 'フィルタ表示ボタン', datetime('now')),
(779, 'transaction_mgmt.hide_filters', 'en', 'Hide Filters', 'transaction_mgmt', 'Hide filters button', datetime('now')),
(780, 'transaction_mgmt.hide_filters', 'ja', 'フィルタ非表示', 'transaction_mgmt', 'フィルタ非表示ボタン', datetime('now')),
(781, 'transaction_mgmt.filters', 'en', 'Filters', 'transaction_mgmt', 'Filters title', datetime('now')),
(782, 'transaction_mgmt.filters', 'ja', 'フィルタ', 'transaction_mgmt', 'フィルタタイトル', datetime('now')),
(783, 'transaction_mgmt.date_range', 'en', 'Date Range:', 'transaction_mgmt', 'Date range label', datetime('now')),
(784, 'transaction_mgmt.date_range', 'ja', '期間:', 'transaction_mgmt', '期間ラベル', datetime('now')),
(785, 'transaction_mgmt.start_date', 'en', 'Start', 'transaction_mgmt', 'Start date label', datetime('now')),
(786, 'transaction_mgmt.start_date', 'ja', '開始', 'transaction_mgmt', '開始日ラベル', datetime('now')),
(787, 'transaction_mgmt.end_date', 'en', 'End', 'transaction_mgmt', 'End date label', datetime('now')),
(788, 'transaction_mgmt.end_date', 'ja', '終了', 'transaction_mgmt', '終了日ラベル', datetime('now')),
(789, 'transaction_mgmt.amount_range', 'en', 'Amount Range:', 'transaction_mgmt', 'Amount range label', datetime('now')),
(790, 'transaction_mgmt.amount_range', 'ja', '金額範囲:', 'transaction_mgmt', '金額範囲ラベル', datetime('now')),
(791, 'transaction_mgmt.min_amount', 'en', 'Min', 'transaction_mgmt', 'Minimum amount label', datetime('now')),
(792, 'transaction_mgmt.min_amount', 'ja', '最小', 'transaction_mgmt', '最小金額ラベル', datetime('now')),
(793, 'transaction_mgmt.max_amount', 'en', 'Max', 'transaction_mgmt', 'Maximum amount label', datetime('now')),
(794, 'transaction_mgmt.max_amount', 'ja', '最大', 'transaction_mgmt', '最大金額ラベル', datetime('now')),
(795, 'transaction_mgmt.keyword', 'en', 'Keyword:', 'transaction_mgmt', 'Keyword search label', datetime('now')),
(796, 'transaction_mgmt.keyword', 'ja', 'キーワード:', 'transaction_mgmt', 'キーワード検索ラベル', datetime('now')),
(797, 'transaction_mgmt.apply_filters', 'en', 'Apply Filters', 'transaction_mgmt', 'Apply filters button', datetime('now')),
(798, 'transaction_mgmt.apply_filters', 'ja', 'フィルタ適用', 'transaction_mgmt', 'フィルタ適用ボタン', datetime('now')),
(799, 'transaction_mgmt.clear_filters', 'en', 'Clear Filters', 'transaction_mgmt', 'Clear filters button', datetime('now')),
(800, 'transaction_mgmt.clear_filters', 'ja', 'フィルタクリア', 'transaction_mgmt', 'フィルタクリアボタン', datetime('now')),

-- Common resources
(801, 'common.unspecified', 'en', 'Unspecified', 'common', 'Unspecified option', datetime('now')),
(802, 'common.unspecified', 'ja', '指定なし', 'common', '指定なしオプション', datetime('now')),
(803, 'common.delete', 'en', 'Delete', 'common', 'Delete button', datetime('now')),
(804, 'common.delete', 'ja', '削除', 'common', '削除ボタン', datetime('now')),
(805, 'common.success', 'en', 'Success', 'common', 'Success message', datetime('now')),
(806, 'common.success', 'ja', '成功', 'common', '成功メッセージ', datetime('now')),
(807, 'account_mgmt.add_new', 'en', 'Add New Account', 'account_mgmt', 'Add new account button', datetime('now')),
(808, 'account_mgmt.add_new', 'ja', '新規口座追加', 'account_mgmt', '新規口座追加ボタン', datetime('now')),
(809, 'common.actions', 'en', 'Actions', 'common', 'Actions column header', datetime('now')),
(810, 'common.actions', 'ja', '操作', 'common', '操作カラムヘッダー', datetime('now')),
(811, 'account_mgmt.modal_title_add', 'en', 'Add Account', 'account_mgmt', 'Add account modal title', datetime('now')),
(812, 'account_mgmt.modal_title_add', 'ja', '口座追加', 'account_mgmt', '口座追加モーダルタイトル', datetime('now')),
(813, 'account_mgmt.modal_title_edit', 'en', 'Edit Account', 'account_mgmt', 'Edit account modal title', datetime('now')),
(814, 'account_mgmt.modal_title_edit', 'ja', '口座編集', 'account_mgmt', '口座編集モーダルタイトル', datetime('now')),
(815, 'account_mgmt.delete_confirm', 'en', 'Are you sure you want to delete this account?', 'account_mgmt', 'Delete account confirmation message', datetime('now')),
(816, 'account_mgmt.delete_confirm', 'ja', 'この口座を削除してもよろしいですか？', 'account_mgmt', '口座削除確認メッセージ', datetime('now')),
(817, 'account_mgmt.select_template', 'en', '- Select Template -', 'account_mgmt', 'Template select placeholder', datetime('now')),
(818, 'account_mgmt.select_template', 'ja', '- テンプレートを選択 -', 'account_mgmt', 'テンプレート選択プレースホルダー', datetime('now')),

-- Transaction Management additional resources
(819, 'transaction_mgmt.add_new', 'en', 'Add New Transaction', 'transaction_mgmt', 'Add new transaction button', datetime('now')),
(820, 'transaction_mgmt.add_new', 'ja', '新規入出金追加', 'transaction_mgmt', '新規入出金追加ボタン', datetime('now')),
(821, 'transaction_mgmt.filter', 'en', 'Filter', 'transaction_mgmt', 'Filter button', datetime('now')),
(822, 'transaction_mgmt.filter', 'ja', 'フィルタ', 'transaction_mgmt', 'フィルタボタン', datetime('now')),
(823, 'transaction_mgmt.total', 'en', 'Total', 'transaction_mgmt', 'Total label', datetime('now')),
(824, 'transaction_mgmt.total', 'ja', '合計', 'transaction_mgmt', '合計ラベル', datetime('now')),
(825, 'transaction_mgmt.items', 'en', 'items', 'transaction_mgmt', 'Items label', datetime('now')),
(826, 'transaction_mgmt.items', 'ja', '件', 'transaction_mgmt', '件数ラベル', datetime('now')),
(827, 'transaction_mgmt.page', 'en', 'Page', 'transaction_mgmt', 'Page label', datetime('now')),
(828, 'transaction_mgmt.page', 'ja', 'ページ', 'transaction_mgmt', 'ページラベル', datetime('now')),
(829, 'transaction_mgmt.delete_confirm', 'en', 'Are you sure you want to delete this transaction?', 'transaction_mgmt', 'Delete transaction confirmation message', datetime('now')),
(830, 'transaction_mgmt.delete_confirm', 'ja', 'この入出金データを削除してもよろしいですか？', 'transaction_mgmt', '入出金削除確認メッセージ', datetime('now')),
(831, 'transaction_mgmt.select_category', 'en', '- Select category -', 'transaction_mgmt', 'Category select placeholder', datetime('now')),
(832, 'transaction_mgmt.select_category', 'ja', '- 費目を選択 -', 'transaction_mgmt', '費目選択プレースホルダー', datetime('now')),
(833, 'transaction_mgmt.manage_details', 'en', 'Manage Details', 'transaction_mgmt', 'Manage details button', datetime('now')),
(834, 'transaction_mgmt.manage_details', 'ja', '明細管理', 'transaction_mgmt', '明細管理ボタン', datetime('now')),
(835, 'transaction_mgmt.detail_items', 'en', 'items', 'transaction_mgmt', 'Detail items count label', datetime('now')),
(836, 'transaction_mgmt.detail_items', 'ja', '件', 'transaction_mgmt', '明細件数ラベル', datetime('now')),
(837, 'transaction_mgmt.filter_options', 'en', 'Filter Options', 'transaction_mgmt', 'Filter options title', datetime('now')),
(838, 'transaction_mgmt.filter_options', 'ja', 'フィルタオプション', 'transaction_mgmt', 'フィルタオプションタイトル', datetime('now')),
(839, 'transaction_mgmt.category', 'en', 'Category', 'transaction_mgmt', 'Category filter label', datetime('now')),
(840, 'transaction_mgmt.category', 'ja', '費目', 'transaction_mgmt', '費目フィルタラベル', datetime('now')),
(841, 'common.all', 'en', 'All', 'common', 'All option in filters', datetime('now')),
(842, 'common.all', 'ja', 'すべて', 'common', 'フィルタのすべてオプション', datetime('now')),
(843, 'transaction_mgmt.clear_filter', 'en', 'Clear', 'transaction_mgmt', 'Clear filter button', datetime('now')),
(844, 'transaction_mgmt.clear_filter', 'ja', 'クリア', 'transaction_mgmt', 'フィルタクリアボタン', datetime('now')),
(845, 'transaction_mgmt.apply_filter', 'en', 'Apply', 'transaction_mgmt', 'Apply filter button', datetime('now')),
(846, 'transaction_mgmt.apply_filter', 'ja', '適用', 'transaction_mgmt', 'フィルタ適用ボタン', datetime('now')),
(847, 'transaction_mgmt.min_placeholder', 'en', 'Min', 'transaction_mgmt', 'Minimum amount placeholder', datetime('now')),
(848, 'transaction_mgmt.min_placeholder', 'ja', '最小', 'transaction_mgmt', '最小金額プレースホルダー', datetime('now')),
(849, 'transaction_mgmt.max_placeholder', 'en', 'Max', 'transaction_mgmt', 'Maximum amount placeholder', datetime('now')),
(850, 'transaction_mgmt.max_placeholder', 'ja', '最大', 'transaction_mgmt', '最大金額プレースホルダー', datetime('now')),
(851, 'transaction_mgmt.search_placeholder', 'en', 'Search in memo', 'transaction_mgmt', 'Keyword search placeholder', datetime('now')),
(852, 'transaction_mgmt.search_placeholder', 'ja', 'メモを検索', 'transaction_mgmt', 'キーワード検索プレースホルダー', datetime('now')),

-- Manufacturer Management
(853, 'manufacturer_mgmt.title', 'en', 'Manufacturer Management', 'manufacturer_mgmt', 'Manufacturer management page title', datetime('now')),
(854, 'manufacturer_mgmt.title', 'ja', 'メーカー管理', 'manufacturer_mgmt', 'メーカー管理ページタイトル', datetime('now')),
(855, 'manufacturer_mgmt.list', 'en', 'Manufacturer List', 'manufacturer_mgmt', 'Manufacturer list section title', datetime('now')),
(856, 'manufacturer_mgmt.list', 'ja', 'メーカー一覧', 'manufacturer_mgmt', 'メーカー一覧セクションタイトル', datetime('now')),
(857, 'manufacturer_mgmt.add', 'en', 'Add Manufacturer', 'manufacturer_mgmt', 'Add manufacturer button', datetime('now')),
(858, 'manufacturer_mgmt.add', 'ja', 'メーカー追加', 'manufacturer_mgmt', 'メーカー追加ボタン', datetime('now')),
(859, 'manufacturer_mgmt.edit', 'en', 'Edit Manufacturer', 'manufacturer_mgmt', 'Edit manufacturer modal title', datetime('now')),
(860, 'manufacturer_mgmt.edit', 'ja', 'メーカー編集', 'manufacturer_mgmt', 'メーカー編集モーダルタイトル', datetime('now')),
(861, 'manufacturer_mgmt.code', 'en', 'Manufacturer Code', 'manufacturer_mgmt', 'Manufacturer code label', datetime('now')),
(862, 'manufacturer_mgmt.code', 'ja', 'メーカーコード', 'manufacturer_mgmt', 'メーカーコードラベル', datetime('now')),
(863, 'manufacturer_mgmt.name', 'en', 'Manufacturer Name', 'manufacturer_mgmt', 'Manufacturer name label', datetime('now')),
(864, 'manufacturer_mgmt.name', 'ja', 'メーカー名', 'manufacturer_mgmt', 'メーカー名ラベル', datetime('now')),
(865, 'manufacturer_mgmt.memo', 'en', 'Memo', 'manufacturer_mgmt', 'Memo label', datetime('now')),
(866, 'manufacturer_mgmt.memo', 'ja', 'メモ', 'manufacturer_mgmt', 'メモラベル', datetime('now')),
(867, 'manufacturer_mgmt.display_order', 'en', 'Display Order', 'manufacturer_mgmt', 'Display order label', datetime('now')),
(868, 'manufacturer_mgmt.display_order', 'ja', '表示順', 'manufacturer_mgmt', '表示順ラベル', datetime('now')),
(869, 'manufacturer_mgmt.no_data', 'en', 'No manufacturers found', 'manufacturer_mgmt', 'No manufacturers message', datetime('now')),
(870, 'manufacturer_mgmt.no_data', 'ja', 'メーカーが見つかりません', 'manufacturer_mgmt', 'メーカーなしメッセージ', datetime('now')),
(871, 'manufacturer_mgmt.delete_confirm', 'en', 'Are you sure you want to delete this manufacturer?', 'manufacturer_mgmt', 'Delete confirmation message', datetime('now')),
(872, 'manufacturer_mgmt.delete_confirm', 'ja', 'このメーカーを削除してもよろしいですか？', 'manufacturer_mgmt', '削除確認メッセージ', datetime('now')),

-- Product Management
(873, 'product_mgmt.title', 'en', 'Product Management', 'product_mgmt', 'Product management page title', datetime('now')),
(874, 'product_mgmt.title', 'ja', '商品管理', 'product_mgmt', '商品管理ページタイトル', datetime('now')),
(875, 'product_mgmt.list', 'en', 'Product List', 'product_mgmt', 'Product list section title', datetime('now')),
(876, 'product_mgmt.list', 'ja', '商品一覧', 'product_mgmt', '商品一覧セクションタイトル', datetime('now')),
(877, 'product_mgmt.add', 'en', 'Add Product', 'product_mgmt', 'Add product button', datetime('now')),
(878, 'product_mgmt.add', 'ja', '商品追加', 'product_mgmt', '商品追加ボタン', datetime('now')),
(879, 'product_mgmt.edit', 'en', 'Edit Product', 'product_mgmt', 'Edit product modal title', datetime('now')),
(880, 'product_mgmt.edit', 'ja', '商品編集', 'product_mgmt', '商品編集モーダルタイトル', datetime('now')),
(881, 'product_mgmt.code', 'en', 'Product Code', 'product_mgmt', 'Product code label', datetime('now')),
(882, 'product_mgmt.code', 'ja', '商品コード', 'product_mgmt', '商品コードラベル', datetime('now')),
(883, 'product_mgmt.name', 'en', 'Product Name', 'product_mgmt', 'Product name label', datetime('now')),
(884, 'product_mgmt.name', 'ja', '商品名', 'product_mgmt', '商品名ラベル', datetime('now')),
(885, 'product_mgmt.manufacturer', 'en', 'Manufacturer', 'product_mgmt', 'Manufacturer label', datetime('now')),
(886, 'product_mgmt.manufacturer', 'ja', 'メーカー', 'product_mgmt', 'メーカーラベル', datetime('now')),
(887, 'product_mgmt.manufacturer_none', 'en', '(Not specified)', 'product_mgmt', 'No manufacturer label', datetime('now')),
(888, 'product_mgmt.manufacturer_none', 'ja', '(未指定)', 'product_mgmt', 'メーカー未指定ラベル', datetime('now')),
(889, 'product_mgmt.memo', 'en', 'Memo', 'product_mgmt', 'Memo label', datetime('now')),
(890, 'product_mgmt.memo', 'ja', 'メモ', 'product_mgmt', 'メモラベル', datetime('now')),
(891, 'product_mgmt.display_order', 'en', 'Display Order', 'product_mgmt', 'Display order label', datetime('now')),
(892, 'product_mgmt.display_order', 'ja', '表示順', 'product_mgmt', '表示順ラベル', datetime('now')),
(893, 'product_mgmt.no_data', 'en', 'No products found', 'product_mgmt', 'No products message', datetime('now')),
(894, 'product_mgmt.no_data', 'ja', '商品が見つかりません', 'product_mgmt', '商品なしメッセージ', datetime('now')),
(895, 'product_mgmt.delete_confirm', 'en', 'Are you sure you want to delete this product?', 'product_mgmt', 'Delete confirmation message', datetime('now')),
(896, 'product_mgmt.delete_confirm', 'ja', 'この商品を削除してもよろしいですか？', 'product_mgmt', '削除確認メッセージ', datetime('now')),

-- Error messages
(903, 'manufacturer_mgmt.duplicate_error', 'en', 'This manufacturer name already exists.', 'manufacturer_mgmt', 'Duplicate manufacturer name error', datetime('now')),
(904, 'manufacturer_mgmt.duplicate_error', 'ja', 'このメーカー名は既に存在します。', 'manufacturer_mgmt', '重複メーカー名エラー', datetime('now')),
(905, 'product_mgmt.duplicate_error', 'en', 'This product name already exists.', 'product_mgmt', 'Duplicate product name error', datetime('now')),
(906, 'product_mgmt.duplicate_error', 'ja', 'この商品名は既に存在します。', 'product_mgmt', '重複商品名エラー', datetime('now'));

-- NOTE: Category data will be migrated from existing SQL later

-- ============================================================================
-- Account Management Tables
-- ============================================================================

-- SQL_20000001: Create ACCOUNT_TEMPLATES table
CREATE TABLE IF NOT EXISTS ACCOUNT_TEMPLATES (
    TEMPLATE_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TEMPLATE_CODE VARCHAR(50) NOT NULL UNIQUE,
    TEMPLATE_NAME_JA TEXT NOT NULL,
    TEMPLATE_NAME_EN TEXT NOT NULL,
    DISPLAY_ORDER INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now'))
);

-- SQL_20000002: Create ACCOUNTS table
CREATE TABLE IF NOT EXISTS ACCOUNTS (
    ACCOUNT_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    ACCOUNT_CODE VARCHAR(50) NOT NULL,
    ACCOUNT_NAME TEXT NOT NULL,
    TEMPLATE_CODE VARCHAR(50) NOT NULL,
    INITIAL_BALANCE INTEGER DEFAULT 0,
    DISPLAY_ORDER INTEGER,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (TEMPLATE_CODE) REFERENCES ACCOUNT_TEMPLATES(TEMPLATE_CODE),
    UNIQUE(USER_ID, ACCOUNT_CODE)
);

-- SQL_20000003: Insert account templates
INSERT OR IGNORE INTO ACCOUNT_TEMPLATES (TEMPLATE_CODE, TEMPLATE_NAME_JA, TEMPLATE_NAME_EN, DISPLAY_ORDER) VALUES
('CASH', '現金', 'Cash', 1),
('BANK', '銀行', 'Bank', 2),
('CREDIT', 'クレジットカード', 'Credit Card', 3),
('EMONEY', '電子マネー', 'E-Money', 4),
('OTHER', 'その他', 'Other', 5),
('NONE', '指定なし', 'Unspecified', 0);

-- ============================================================================
-- Shop Management Tables
-- ============================================================================

-- SQL_25000001: Create SHOPS table
CREATE TABLE IF NOT EXISTS SHOPS (
    SHOP_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_NAME TEXT NOT NULL,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    -- Fable-5 review #11 — match the sibling ACCOUNTS / PRODUCTS /
    -- MANUFACTURERS / TRANSACTIONS_HEADER / MEMOS FK: cascade the row
    -- on user deletion. Existing DBs get the same constraint via
    -- `Database::migrate_shops_user_id_cascade` (table recreate).
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    -- PR15 (Fable-5 #20): match the sibling MANUFACTURERS / PRODUCTS
    -- constraint. Fresh DBs get the auto-index directly; existing DBs
    -- get an equivalent unique index via `Database::migrate_shops_unique`
    -- after dedup + reference repoint.
    UNIQUE(USER_ID, SHOP_NAME)
);

-- Create indexes for SHOPS
CREATE INDEX IF NOT EXISTS idx_shops_user
    ON SHOPS(USER_ID, DISPLAY_ORDER);

-- ============================================================================
-- Manufacturer and Product Management Tables
-- ============================================================================

-- SQL_26000001: Create MANUFACTURERS table
CREATE TABLE IF NOT EXISTS MANUFACTURERS (
    MANUFACTURER_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    MANUFACTURER_NAME TEXT NOT NULL,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    UNIQUE(USER_ID, MANUFACTURER_NAME)
);

-- Create indexes for MANUFACTURERS
CREATE INDEX IF NOT EXISTS idx_manufacturers_user
    ON MANUFACTURERS(USER_ID, DISPLAY_ORDER);

-- SQL_26000002: Create PRODUCTS table
CREATE TABLE IF NOT EXISTS PRODUCTS (
    PRODUCT_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    PRODUCT_NAME TEXT NOT NULL,
    MANUFACTURER_ID INTEGER,
    MEMO TEXT,
    DISPLAY_ORDER INTEGER NOT NULL DEFAULT 0,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (MANUFACTURER_ID) REFERENCES MANUFACTURERS(MANUFACTURER_ID) ON DELETE SET NULL,
    UNIQUE(USER_ID, PRODUCT_NAME)
);

-- Create indexes for PRODUCTS
CREATE INDEX IF NOT EXISTS idx_products_user
    ON PRODUCTS(USER_ID, DISPLAY_ORDER);
CREATE INDEX IF NOT EXISTS idx_products_manufacturer
    ON PRODUCTS(MANUFACTURER_ID);

-- ============================================================================
-- Transaction Management Tables
-- ============================================================================

-- SQL_30000001: Create MEMOS table
CREATE TABLE IF NOT EXISTS MEMOS (
    MEMO_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    MEMO_TEXT TEXT NOT NULL,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    CHECK (MEMO_TEXT != '')
);

-- SQL_30000002: Create TRANSACTIONS_HEADER table
-- IS_SCHEDULED is added by migrate_recurring's ALTER for backward compat with
-- v1.x DBs that predate the column; new DBs go through that same path so the
-- column ends up identical either way.
-- RULE_ID is included here with a FOREIGN KEY ... ON DELETE SET NULL so new
-- DBs get the constraint declaratively. Pre-existing DBs keep the column added
-- via ALTER (no FK), and integrity is maintained at the application layer in
-- RecurringService::delete_rule (detach mode UPDATEs RULE_ID = NULL explicitly).
CREATE TABLE IF NOT EXISTS TRANSACTIONS_HEADER (
    TRANSACTION_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    SHOP_ID INTEGER,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    FROM_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TO_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TRANSACTION_DATE DATETIME NOT NULL,
    TOTAL_AMOUNT INTEGER NOT NULL,
    TAX_ROUNDING_TYPE INTEGER DEFAULT 0,
    TAX_INCLUDED_TYPE INTEGER DEFAULT 1 NOT NULL,
    MEMO_ID INTEGER,
    IS_DISABLED INTEGER DEFAULT 0,
    IS_SCHEDULED INTEGER DEFAULT 0,
    RULE_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE),
    FOREIGN KEY (USER_ID, FROM_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE),
    FOREIGN KEY (USER_ID, TO_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE),
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    FOREIGN KEY (RULE_ID) REFERENCES RECURRING_RULES(RULE_ID) ON DELETE SET NULL
);

-- SQL_30000003: Create TRANSACTIONS_DETAIL table
-- PRODUCT_ID links a detail line to the PRODUCTS master so that "セブン" /
-- "7-11" style free-text spelling drift can be normalized at aggregation time.
-- ON DELETE SET NULL: erasing a master row demotes affected details back to
-- pure free-text rather than dropping the transaction history.
CREATE TABLE IF NOT EXISTS TRANSACTIONS_DETAIL (
    DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    TRANSACTION_ID INTEGER NOT NULL,
    CATEGORY2_CODE VARCHAR(50) NOT NULL,
    CATEGORY3_CODE VARCHAR(50) NOT NULL,
    ITEM_NAME TEXT NOT NULL,
    AMOUNT INTEGER NOT NULL,
    TAX_AMOUNT INTEGER DEFAULT 0,
    TAX_RATE INTEGER DEFAULT 8,
    PRODUCT_ID INTEGER,
    MEMO_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    FOREIGN KEY (PRODUCT_ID) REFERENCES PRODUCTS(PRODUCT_ID) ON DELETE SET NULL,
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    CHECK (ITEM_NAME != '')
);

-- Transaction cancellation: one cancelled EXPENSE paired with the INCOME that
-- refunds it in full (no partial refunds). The refund is created by the app
-- from the expense, into the account the expense was paid from. Both rows of
-- a pair are left out of every aggregation, while account balances keep them
-- (they net to 0 on that account). Deleting either header removes the pair
-- row; deleting the expense also deletes its refund (TransactionService).
CREATE TABLE IF NOT EXISTS TRANSACTION_CANCELLATIONS (
    CANCELLATION_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    EXPENSE_TRANSACTION_ID INTEGER NOT NULL UNIQUE,
    REFUND_TRANSACTION_ID INTEGER NOT NULL UNIQUE,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (EXPENSE_TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    FOREIGN KEY (REFUND_TRANSACTION_ID) REFERENCES TRANSACTIONS_HEADER(TRANSACTION_ID) ON DELETE CASCADE,
    CHECK (EXPENSE_TRANSACTION_ID != REFUND_TRANSACTION_ID)
);
CREATE INDEX IF NOT EXISTS idx_transaction_cancellations_user ON TRANSACTION_CANCELLATIONS(USER_ID);

-- Create indexes for accounts
CREATE INDEX IF NOT EXISTS idx_accounts_user ON ACCOUNTS(USER_ID, ACCOUNT_CODE);
CREATE INDEX IF NOT EXISTS idx_accounts_user_order ON ACCOUNTS(USER_ID, DISPLAY_ORDER);
CREATE INDEX IF NOT EXISTS idx_accounts_template ON ACCOUNTS(TEMPLATE_CODE);

-- Create indexes for memos
CREATE INDEX IF NOT EXISTS idx_memos_user ON MEMOS(USER_ID);
CREATE INDEX IF NOT EXISTS idx_memos_text ON MEMOS(USER_ID, MEMO_TEXT);

-- Create indexes for transactions_header
CREATE INDEX IF NOT EXISTS idx_transactions_header_user ON TRANSACTIONS_HEADER(USER_ID, TRANSACTION_DATE);
CREATE INDEX IF NOT EXISTS idx_transactions_header_accounts ON TRANSACTIONS_HEADER(FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE);
CREATE INDEX IF NOT EXISTS idx_transactions_header_category ON TRANSACTIONS_HEADER(CATEGORY1_CODE);
CREATE INDEX IF NOT EXISTS idx_transactions_header_date ON TRANSACTIONS_HEADER(TRANSACTION_DATE);

-- Create indexes for transactions_detail
CREATE INDEX IF NOT EXISTS idx_transactions_detail_transaction ON TRANSACTIONS_DETAIL(TRANSACTION_ID);
CREATE INDEX IF NOT EXISTS idx_transactions_detail_categories ON TRANSACTIONS_DETAIL(CATEGORY2_CODE, CATEGORY3_CODE);
-- idx_transactions_detail_product is created by ensure_product_id_column in
-- src/db.rs after PRODUCT_ID has been ALTER-added. Creating it here would
-- fire BEFORE the migration on pre-v2.6.0 databases (CREATE TABLE IF NOT
-- EXISTS is a no-op for them, so PRODUCT_ID is still missing) and crash the
-- whole initialize() call.

-- ============================================================================
-- v2.1.0: Recurring Scheduled Transactions
-- ============================================================================

-- SQL_30000010: Create RECURRING_RULES table (cycle definition + HEADER template)
-- Group membership of generated occurrences is established by the RULE_ID
-- foreign key on each TRANSACTIONS_HEADER row (no linked-list bookkeeping).
CREATE TABLE IF NOT EXISTS RECURRING_RULES (
    RULE_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    RULE_NAME TEXT,
    PERIOD_UNIT TEXT NOT NULL,
    PERIOD_INTERVAL INTEGER NOT NULL,
    ANCHOR_DATE DATE,
    DAY_OF_WEEK INTEGER,
    MONTH_DAY_RULE_TYPE TEXT,
    DAY_OF_MONTH INTEGER,
    WEEK_OF_MONTH INTEGER,
    MONTH_OF_YEAR INTEGER,
    HOLIDAY_SHIFT_TYPE INTEGER DEFAULT 0,
    START_DATE DATE NOT NULL,
    END_DATE DATE NOT NULL,
    SHOP_ID INTEGER,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    FROM_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TO_ACCOUNT_CODE VARCHAR(50) NOT NULL,
    TOTAL_AMOUNT INTEGER NOT NULL,
    TAX_ROUNDING_TYPE INTEGER DEFAULT 0,
    TAX_INCLUDED_TYPE INTEGER DEFAULT 1 NOT NULL,
    MEMO_ID INTEGER,
    IS_DISABLED INTEGER DEFAULT 0,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    FOREIGN KEY (USER_ID, CATEGORY1_CODE) REFERENCES CATEGORY1(USER_ID, CATEGORY1_CODE),
    FOREIGN KEY (USER_ID, FROM_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE),
    FOREIGN KEY (USER_ID, TO_ACCOUNT_CODE) REFERENCES ACCOUNTS(USER_ID, ACCOUNT_CODE)
);

-- SQL_30000011: Create RECURRING_RULE_DETAILS table (DETAIL template, 1:1 via UNIQUE)
CREATE TABLE IF NOT EXISTS RECURRING_RULE_DETAILS (
    RULE_DETAIL_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    RULE_ID INTEGER NOT NULL UNIQUE,
    USER_ID INTEGER NOT NULL,
    CATEGORY1_CODE VARCHAR(50) NOT NULL,
    CATEGORY2_CODE VARCHAR(50),
    CATEGORY3_CODE VARCHAR(50),
    ITEM_NAME TEXT NOT NULL,
    AMOUNT INTEGER NOT NULL,
    TAX_AMOUNT INTEGER DEFAULT 0,
    TAX_RATE INTEGER DEFAULT 8,
    AMOUNT_INCLUDING_TAX INTEGER,
    MEMO_ID INTEGER,
    ENTRY_DT DATETIME NOT NULL DEFAULT (datetime('now')),
    UPDATE_DT DATETIME,
    FOREIGN KEY (RULE_ID) REFERENCES RECURRING_RULES(RULE_ID) ON DELETE CASCADE,
    FOREIGN KEY (MEMO_ID) REFERENCES MEMOS(MEMO_ID),
    CHECK (ITEM_NAME != '')
);

-- SQL_30000012: Create HOLIDAYS_STANDARD table (system-defined per locale)
CREATE TABLE IF NOT EXISTS HOLIDAYS_STANDARD (
    STANDARD_HOLIDAY_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    LOCALE TEXT NOT NULL,
    HOLIDAY_DATE DATE NOT NULL,
    HOLIDAY_NAME TEXT NOT NULL,
    UNIQUE (LOCALE, HOLIDAY_DATE)
);

-- SQL_30000013: Create HOLIDAYS_USER_CUSTOM table (user-defined holidays)
CREATE TABLE IF NOT EXISTS HOLIDAYS_USER_CUSTOM (
    USER_HOLIDAY_ID INTEGER PRIMARY KEY AUTOINCREMENT,
    USER_ID INTEGER NOT NULL,
    HOLIDAY_DATE DATE NOT NULL,
    HOLIDAY_NAME TEXT NOT NULL,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE,
    UNIQUE (USER_ID, HOLIDAY_DATE)
);

-- Create RECALCULATION_JOURNALS table: what one bulk recalculation of the
-- header totals changed (JSON), keyed by the file name of the backup taken
-- before it, so the run can be rolled back. Kept inside the (encrypted)
-- user database rather than in a file beside the backup.
CREATE TABLE IF NOT EXISTS RECALCULATION_JOURNALS (
    BACKUP_NAME TEXT PRIMARY KEY,
    USER_ID INTEGER NOT NULL,
    JOURNAL TEXT NOT NULL,
    ENTRY_DT DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (USER_ID) REFERENCES USERS(USER_ID) ON DELETE CASCADE
);

-- Create indexes for recurring rules
CREATE INDEX IF NOT EXISTS idx_recurring_rules_user ON RECURRING_RULES(USER_ID, IS_DISABLED);
CREATE INDEX IF NOT EXISTS idx_holidays_standard_locale_date ON HOLIDAYS_STANDARD(LOCALE, HOLIDAY_DATE);
CREATE INDEX IF NOT EXISTS idx_holidays_user_custom_user_date ON HOLIDAYS_USER_CUSTOM(USER_ID, HOLIDAY_DATE);

-- Note: idx_transactions_header_rule is created in db.rs::migrate_recurring
-- *after* the RULE_ID column is added by ALTER, since this script runs
-- before the migration on every startup.

-- ============================================================================
-- I18N Resources Initial Data

-- Translation resources for Account Management, Transaction Management, and Shop Management
-- Starting from RESOURCE_ID 727

-- ============================================================================
-- Account Management (account_mgmt.*)
-- ============================================================================

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
-- Account Management Screen

-- ============================================================================
-- Transaction Management (transaction_mgmt.*)
-- ============================================================================

-- Transaction Management Screen

-- ============================================================================
-- Shop Management (shop_mgmt.*)
-- ============================================================================

-- Menu item
(921, 'menu.shop_management', 'en', 'Shop Management', 'menu', 'Shop management menu item', datetime('now')),
(922, 'menu.shop_management', 'ja', '店舗管理', 'menu', '店舗管理メニュー項目', datetime('now')),

-- Shop Management Screen
(923, 'shop_mgmt.title', 'en', 'Shop Management', 'shop_mgmt', 'Shop management page title', datetime('now')),
(924, 'shop_mgmt.title', 'ja', '店舗管理', 'shop_mgmt', '店舗管理ページタイトル', datetime('now')),
(925, 'shop_mgmt.add_new', 'en', 'Add New Shop', 'shop_mgmt', 'Add new shop button', datetime('now')),
(926, 'shop_mgmt.add_new', 'ja', '新規店舗追加', 'shop_mgmt', '新規店舗追加ボタン', datetime('now')),
(927, 'shop_mgmt.shop_name', 'en', 'Shop Name', 'shop_mgmt', 'Shop name label', datetime('now')),
(928, 'shop_mgmt.shop_name', 'ja', '店舗名', 'shop_mgmt', '店舗名ラベル', datetime('now')),
(929, 'shop_mgmt.memo', 'en', 'Memo', 'shop_mgmt', 'Memo label', datetime('now')),
(930, 'shop_mgmt.memo', 'ja', 'メモ', 'shop_mgmt', 'メモラベル', datetime('now')),
(931, 'shop_mgmt.modal_title_add', 'en', 'Add Shop', 'shop_mgmt', 'Add shop modal title', datetime('now')),
(932, 'shop_mgmt.modal_title_add', 'ja', '店舗追加', 'shop_mgmt', '店舗追加モーダルタイトル', datetime('now')),
(933, 'shop_mgmt.modal_title_edit', 'en', 'Edit Shop', 'shop_mgmt', 'Edit shop modal title', datetime('now')),
(934, 'shop_mgmt.modal_title_edit', 'ja', '店舗編集', 'shop_mgmt', '店舗編集モーダルタイトル', datetime('now')),
(935, 'shop_mgmt.no_shops', 'en', 'No shops found', 'shop_mgmt', 'No shops message', datetime('now')),
(936, 'shop_mgmt.no_shops', 'ja', '店舗が見つかりません', 'shop_mgmt', '店舗なしメッセージ', datetime('now')),
(937, 'shop_mgmt.delete_confirmation', 'en', 'Delete Confirmation', 'shop_mgmt', 'Delete confirmation title', datetime('now')),
(938, 'shop_mgmt.delete_confirmation', 'ja', '削除確認', 'shop_mgmt', '削除確認タイトル', datetime('now')),
(939, 'shop_mgmt.delete_message', 'en', 'Are you sure you want to delete this shop?', 'shop_mgmt', 'Delete confirmation message', datetime('now')),
(940, 'shop_mgmt.delete_message', 'ja', 'この店舗を削除してもよろしいですか？', 'shop_mgmt', '削除確認メッセージ', datetime('now')),
(941, 'shop_mgmt.duplicate_error', 'en', 'Shop name already exists', 'shop_mgmt', 'Duplicate shop name error', datetime('now')),
(942, 'shop_mgmt.duplicate_error', 'ja', 'この店舗名は既に登録されています', 'shop_mgmt', '重複店舗名エラー', datetime('now')),
(943, 'shop_mgmt.empty_name', 'en', 'Shop name is required', 'shop_mgmt', 'Empty shop name error', datetime('now')),
(944, 'shop_mgmt.empty_name', 'ja', '店舗名を入力してください', 'shop_mgmt', '空店舗名エラー', datetime('now')),
(945, 'shop_mgmt.failed_to_initialize', 'en', 'Failed to initialize', 'shop_mgmt', 'Initialization failure message', datetime('now')),
(946, 'shop_mgmt.failed_to_initialize', 'ja', '初期化に失敗しました', 'shop_mgmt', '初期化失敗メッセージ', datetime('now')),
(947, 'shop_mgmt.failed_to_load', 'en', 'Failed to load shops', 'shop_mgmt', 'Load failure message', datetime('now')),
(948, 'shop_mgmt.failed_to_load', 'ja', '店舗の読み込みに失敗しました', 'shop_mgmt', '読み込み失敗メッセージ', datetime('now')),
(949, 'shop_mgmt.failed_to_delete', 'en', 'Failed to delete shop', 'shop_mgmt', 'Delete failure message', datetime('now')),
(950, 'shop_mgmt.failed_to_delete', 'ja', '店舗の削除に失敗しました', 'shop_mgmt', '削除失敗メッセージ', datetime('now')),

-- ============================================================================
-- Common (IS_DISABLED feature)
-- ============================================================================

(907, 'common.show_disabled', 'en', 'Show Disabled Items', 'common', 'Show disabled items button', datetime('now')),
(908, 'common.show_disabled', 'ja', '非表示項目を表示', 'common', '非表示項目表示ボタン', datetime('now')),
(909, 'common.hide_disabled', 'en', 'Hide Disabled Items', 'common', 'Hide disabled items button', datetime('now')),
(910, 'common.hide_disabled', 'ja', '非表示項目を隠す', 'common', '非表示項目非表示ボタン', datetime('now')),
(911, 'common.is_disabled', 'en', 'Disabled', 'common', 'Disabled checkbox label', datetime('now')),
(912, 'common.is_disabled', 'ja', '非表示', 'common', '非表示チェックボックスラベル', datetime('now'));

-- Additional menu items for Shop, Manufacturer, and Product management (added 2025-11-11)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, ENTRY_DT) VALUES (899, 'menu.manufacturer_management', 'en', 'Manufacturer Management', 'menu', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, ENTRY_DT) VALUES (900, 'menu.manufacturer_management', 'ja', 'メーカー管理', 'menu', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, ENTRY_DT) VALUES (901, 'menu.product_management', 'en', 'Product Management', 'menu', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, ENTRY_DT) VALUES (902, 'menu.product_management', 'ja', '商品管理', 'menu', datetime('now'));

-- Error messages for Manufacturer and Product management (added 2025-11-11)
-- Missing i18n resources - to be added to database
-- Generated: 2024-11-21 JST

-- Common resources (9 keys = 18 records)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1291, 'common.apply', 'en', 'Apply', 'common', 'Apply button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1292, 'common.apply', 'ja', '適用', 'common', '適用ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1293, 'common.category', 'en', 'Category', 'common', 'Category label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1294, 'common.category', 'ja', 'カテゴリ', 'common', 'カテゴリラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1295, 'common.category2', 'en', 'Medium Category', 'common', 'Medium category label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1296, 'common.category2', 'ja', '中分類', 'common', '中分類ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1297, 'common.category3', 'en', 'Minor Category', 'common', 'Minor category label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1298, 'common.category3', 'ja', '小分類', 'common', '小分類ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1299, 'common.confirm', 'en', 'Confirm', 'common', 'Confirm button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1300, 'common.confirm', 'ja', '確認', 'common', '確認ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1301, 'common.disabled_label', 'en', '(Disabled)', 'common', 'Disabled item label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1302, 'common.disabled_label', 'ja', '（非表示）', 'common', '非表示項目ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1303, 'common.error', 'en', 'Error', 'common', 'Error title', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1304, 'common.error', 'ja', 'エラー', 'common', 'エラータイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1305, 'common.no_data', 'en', 'No data', 'common', 'No data message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1306, 'common.no_data', 'ja', 'データがありません', 'common', 'データなしメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1307, 'common.select', 'en', 'Select', 'common', 'Select placeholder', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1308, 'common.select', 'ja', '選択してください', 'common', '選択プレースホルダー', datetime('now'));

-- Manufacturer Management (6 keys = 12 records)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1309, 'manufacturer_mgmt.delete_manufacturer', 'en', 'Delete Manufacturer', 'manufacturer_mgmt', 'Delete manufacturer button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1310, 'manufacturer_mgmt.delete_manufacturer', 'ja', 'メーカー削除', 'manufacturer_mgmt', 'メーカー削除ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1311, 'manufacturer_mgmt.empty_name', 'en', 'Manufacturer name is required', 'manufacturer_mgmt', 'Empty name error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1312, 'manufacturer_mgmt.empty_name', 'ja', 'メーカー名を入力してください', 'manufacturer_mgmt', '空名前エラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1313, 'manufacturer_mgmt.failed_to_delete', 'en', 'Failed to delete manufacturer', 'manufacturer_mgmt', 'Delete failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1314, 'manufacturer_mgmt.failed_to_delete', 'ja', 'メーカーの削除に失敗しました', 'manufacturer_mgmt', '削除失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1315, 'manufacturer_mgmt.failed_to_initialize', 'en', 'Failed to initialize', 'manufacturer_mgmt', 'Initialization failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1316, 'manufacturer_mgmt.failed_to_initialize', 'ja', '初期化に失敗しました', 'manufacturer_mgmt', '初期化失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1317, 'manufacturer_mgmt.failed_to_load', 'en', 'Failed to load manufacturers', 'manufacturer_mgmt', 'Load failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1318, 'manufacturer_mgmt.failed_to_load', 'ja', 'メーカーの読み込みに失敗しました', 'manufacturer_mgmt', '読み込み失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1319, 'manufacturer_mgmt.manufacturer_list', 'en', 'Manufacturer List', 'manufacturer_mgmt', 'Manufacturer list header', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1320, 'manufacturer_mgmt.manufacturer_list', 'ja', 'メーカー一覧', 'manufacturer_mgmt', 'メーカー一覧ヘッダー', datetime('now'));

-- Product Management (6 keys = 12 records)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1321, 'product_mgmt.delete_product', 'en', 'Delete Product', 'product_mgmt', 'Delete product button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1322, 'product_mgmt.delete_product', 'ja', '商品削除', 'product_mgmt', '商品削除ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1323, 'product_mgmt.empty_name', 'en', 'Product name is required', 'product_mgmt', 'Empty name error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1324, 'product_mgmt.empty_name', 'ja', '商品名を入力してください', 'product_mgmt', '空名前エラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1325, 'product_mgmt.failed_to_delete', 'en', 'Failed to delete product', 'product_mgmt', 'Delete failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1326, 'product_mgmt.failed_to_delete', 'ja', '商品の削除に失敗しました', 'product_mgmt', '削除失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1327, 'product_mgmt.failed_to_initialize', 'en', 'Failed to initialize', 'product_mgmt', 'Initialization failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1328, 'product_mgmt.failed_to_initialize', 'ja', '初期化に失敗しました', 'product_mgmt', '初期化失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1329, 'product_mgmt.failed_to_load', 'en', 'Failed to load products', 'product_mgmt', 'Load failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1330, 'product_mgmt.failed_to_load', 'ja', '商品の読み込みに失敗しました', 'product_mgmt', '読み込み失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1331, 'product_mgmt.product_list', 'en', 'Product List', 'product_mgmt', 'Product list header', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1332, 'product_mgmt.product_list', 'ja', '商品一覧', 'product_mgmt', '商品一覧ヘッダー', datetime('now'));

-- Shop Management (2 keys = 4 records)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1333, 'shop_mgmt.delete_shop', 'en', 'Delete Shop', 'shop_mgmt', 'Delete shop button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1334, 'shop_mgmt.delete_shop', 'ja', '店舗削除', 'shop_mgmt', '店舗削除ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1335, 'shop_mgmt.shop_list', 'en', 'Shop List', 'shop_mgmt', 'Shop list header', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1336, 'shop_mgmt.shop_list', 'ja', '店舗一覧', 'shop_mgmt', '店舗一覧ヘッダー', datetime('now'));

-- Transaction Management (5 keys = 10 records)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1337, 'transaction_mgmt.delete_error', 'en', 'Failed to delete transaction', 'transaction_mgmt', 'Delete error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1338, 'transaction_mgmt.delete_error', 'ja', '入出金の削除に失敗しました', 'transaction_mgmt', '削除エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1339, 'transaction_mgmt.save_before_details', 'en', 'Please save the transaction before managing details', 'transaction_mgmt', 'Save before details message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1340, 'transaction_mgmt.save_before_details', 'ja', '明細を管理する前に入出金を保存してください', 'transaction_mgmt', '明細前保存メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1341, 'transaction_mgmt.tax_excluded', 'en', 'Tax Excluded', 'transaction_mgmt', 'Tax excluded option', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1342, 'transaction_mgmt.tax_excluded', 'ja', '外税', 'transaction_mgmt', '外税オプション', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1343, 'transaction_mgmt.tax_included', 'en', 'Tax Included', 'transaction_mgmt', 'Tax included option', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1344, 'transaction_mgmt.tax_included', 'ja', '内税', 'transaction_mgmt', '内税オプション', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1345, 'transaction_mgmt.tax_type', 'en', 'Tax Type', 'transaction_mgmt', 'Tax type label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1346, 'transaction_mgmt.tax_type', 'ja', '税区分', 'transaction_mgmt', '税区分ラベル', datetime('now'));
-- Translation resources for aggregation
-- Auto-generated from database
-- Category: aggregation

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(1055, 'aggregation.title', 'en', 'Monthly Aggregation', 'aggregation', 'Aggregation page title', datetime('now')),
(1056, 'aggregation.title', 'ja', '月次集計', 'aggregation', '集計ページタイトル', datetime('now')),
(1057, 'aggregation.filter', 'en', 'Filter', 'aggregation', 'Filter section title', datetime('now')),
(1058, 'aggregation.filter', 'ja', 'フィルタ', 'aggregation', 'フィルタセクションタイトル', datetime('now')),
(1059, 'aggregation.year', 'en', 'Year', 'aggregation', 'Year label', datetime('now')),
(1060, 'aggregation.year', 'ja', '年', 'aggregation', '年ラベル', datetime('now')),
(1061, 'aggregation.month', 'en', 'Month', 'aggregation', 'Month label', datetime('now')),
(1062, 'aggregation.month', 'ja', '月', 'aggregation', '月ラベル', datetime('now')),
(1063, 'aggregation.group_by', 'en', 'Group By', 'aggregation', 'Group by label', datetime('now')),
(1064, 'aggregation.group_by', 'ja', '集計単位', 'aggregation', '集計単位ラベル', datetime('now')),
(1065, 'aggregation.category1', 'en', 'Category (Major)', 'aggregation', 'Major category option', datetime('now')),
(1066, 'aggregation.category1', 'ja', '費目（大分類）', 'aggregation', '大分類オプション', datetime('now')),
(1067, 'aggregation.category2', 'en', 'Category (Middle)', 'aggregation', 'Middle category option', datetime('now')),
(1068, 'aggregation.category2', 'ja', '費目（中分類）', 'aggregation', '中分類オプション', datetime('now')),
(1069, 'aggregation.category3', 'en', 'Category (Minor)', 'aggregation', 'Minor category option', datetime('now')),
(1070, 'aggregation.category3', 'ja', '費目（小分類）', 'aggregation', '小分類オプション', datetime('now')),
(1071, 'aggregation.account', 'en', 'Account', 'aggregation', 'Account option', datetime('now')),
(1072, 'aggregation.account', 'ja', '口座', 'aggregation', '口座オプション', datetime('now')),
(1073, 'aggregation.shop', 'en', 'Shop', 'aggregation', 'Shop option', datetime('now')),
(1074, 'aggregation.shop', 'ja', '店舗', 'aggregation', '店舗オプション', datetime('now')),
(1075, 'aggregation.date', 'en', 'Date', 'aggregation', 'Date option', datetime('now')),
(1076, 'aggregation.date', 'ja', '日付', 'aggregation', '日付オプション', datetime('now')),
(1077, 'aggregation.execute', 'en', 'Execute', 'aggregation', 'Execute button', datetime('now')),
(1078, 'aggregation.execute', 'ja', '実行', 'aggregation', '実行ボタン', datetime('now')),
(1079, 'aggregation.results', 'en', 'Results', 'aggregation', 'Results section title', datetime('now')),
(1080, 'aggregation.results', 'ja', '集計結果', 'aggregation', '集計結果セクションタイトル', datetime('now')),
(1081, 'aggregation.group_name', 'en', 'Group', 'aggregation', 'Group name column header', datetime('now')),
(1082, 'aggregation.group_name', 'ja', '集計項目', 'aggregation', '集計項目カラムヘッダー', datetime('now')),
(1083, 'aggregation.total_amount', 'en', 'Net Amount (Income - Expense)', 'aggregation', 'Net amount column header', datetime('now')),
(1084, 'aggregation.total_amount', 'ja', '純増減（収入 - 支出）', 'aggregation', '純増減カラムヘッダー', datetime('now')),
(1085, 'aggregation.count', 'en', 'Count', 'aggregation', 'Count column header', datetime('now')),
(1086, 'aggregation.count', 'ja', '件数', 'aggregation', '件数カラムヘッダー', datetime('now')),
(1087, 'aggregation.avg_amount', 'en', 'Average Net Amount', 'aggregation', 'Average net amount column header', datetime('now')),
(1088, 'aggregation.avg_amount', 'ja', '平均純増減', 'aggregation', '平均純増減カラムヘッダー', datetime('now')),
(1089, 'aggregation.items', 'en', 'items', 'aggregation', 'Items count label', datetime('now')),
(1090, 'aggregation.items', 'ja', '件', 'aggregation', '件数ラベル', datetime('now')),
(1091, 'aggregation.total', 'en', 'Total', 'aggregation', 'Total row label', datetime('now')),
(1092, 'aggregation.total', 'ja', '合計', 'aggregation', '合計行ラベル', datetime('now')),
(1093, 'aggregation.no_results', 'en', 'No results found', 'aggregation', 'No results message', datetime('now')),
(1094, 'aggregation.no_results', 'ja', '集計結果がありません', 'aggregation', '結果なしメッセージ', datetime('now')),
(1095, 'aggregation.error_invalid_year', 'en', 'Please enter a valid year (1900-2100)', 'aggregation', 'Invalid year error', datetime('now')),
(1096, 'aggregation.error_invalid_year', 'ja', '有効な年を入力してください（1900-2100）', 'aggregation', '無効な年エラー', datetime('now')),
(1097, 'aggregation.error_invalid_month', 'en', 'Please select a valid month', 'aggregation', 'Invalid month error', datetime('now')),
(1098, 'aggregation.error_invalid_month', 'ja', '有効な月を選択してください', 'aggregation', '無効な月エラー', datetime('now')),
(1195, 'aggregation.title_daily', 'en', 'Daily Aggregation', 'aggregation', 'Daily aggregation page title', datetime('now')),
(1196, 'aggregation.title_daily', 'ja', '日次集計', 'aggregation', '日次集計ページタイトル', datetime('now')),
(1197, 'aggregation.error_no_date', 'en', 'Please select a date', 'aggregation', 'Error message for missing date', datetime('now')),
(1198, 'aggregation.error_no_date', 'ja', '日付を選択してください', 'aggregation', '日付未選択エラーメッセージ', datetime('now')),
(1199, 'aggregation.account_note', 'en', '※ Account aggregation includes transfers (account-to-account movements)', 'aggregation', 'Account aggregation note', datetime('now')),
(1200, 'aggregation.account_note', 'ja', '※ 口座別集計では振替（口座間移動）も含まれます', 'aggregation', '口座別集計注釈', datetime('now')),
(1203, 'aggregation.title_weekly', 'en', 'Weekly Aggregation', 'aggregation', 'Weekly aggregation page title', datetime('now')),
(1204, 'aggregation.title_weekly', 'ja', '週次集計', 'aggregation', '週次集計ページタイトル', datetime('now')),
(1205, 'aggregation.week', 'en', 'Week', 'aggregation', 'Week label', datetime('now')),
(1206, 'aggregation.week', 'ja', '週', 'aggregation', '週ラベル', datetime('now')),
(1207, 'aggregation.week_start', 'en', 'Week Start', 'aggregation', 'Week start label', datetime('now')),
(1208, 'aggregation.week_start', 'ja', '週の開始', 'aggregation', '週の開始ラベル', datetime('now')),
(1209, 'aggregation.sunday', 'en', 'Sunday', 'aggregation', 'Sunday option', datetime('now')),
(1210, 'aggregation.sunday', 'ja', '日曜', 'aggregation', '日曜オプション', datetime('now')),
(1211, 'aggregation.monday', 'en', 'Monday', 'aggregation', 'Monday option', datetime('now')),
(1212, 'aggregation.monday', 'ja', '月曜', 'aggregation', '月曜オプション', datetime('now')),
(1213, 'aggregation.error_invalid_week', 'en', 'Please enter a valid week (1-53)', 'aggregation', 'Invalid week error', datetime('now')),
(1214, 'aggregation.error_invalid_week', 'ja', '有効な週番号を入力してください（1-53）', 'aggregation', '無効な週エラー', datetime('now')),
(1215, 'aggregation.reference_date', 'en', 'Reference Date', 'aggregation', 'Reference date label for weekly aggregation', datetime('now')),
(1216, 'aggregation.reference_date', 'ja', '基準日', 'aggregation', '週次集計の基準日ラベル', datetime('now')),
(1219, 'aggregation.title_yearly', 'en', 'Yearly Aggregation', 'aggregation', 'Yearly aggregation page title', datetime('now')),
(1220, 'aggregation.title_yearly', 'ja', '年次集計', 'aggregation', '年次集計ページタイトル', datetime('now')),
(1221, 'aggregation.year_start', 'en', 'Year Start', 'aggregation', 'Year start label', datetime('now')),
(1222, 'aggregation.year_start', 'ja', '年度開始', 'aggregation', '年度開始ラベル', datetime('now')),
(1223, 'aggregation.january', 'en', 'January (Calendar Year)', 'aggregation', 'January/Calendar year option', datetime('now')),
(1224, 'aggregation.january', 'ja', '1月（暦年）', 'aggregation', '1月/暦年オプション', datetime('now')),
(1225, 'aggregation.april', 'en', 'April (Fiscal Year)', 'aggregation', 'April/Fiscal year option', datetime('now')),
(1226, 'aggregation.april', 'ja', '4月（会計年度）', 'aggregation', '4月/会計年度オプション', datetime('now')),
(1229, 'aggregation.title_period', 'en', 'Period Aggregation', 'aggregation', 'Period aggregation page title', datetime('now')),
(1230, 'aggregation.title_period', 'ja', '期間別集計', 'aggregation', '期間別集計ページタイトル', datetime('now')),
(1231, 'aggregation.start_date', 'en', 'Start Date', 'aggregation', 'Start date label', datetime('now')),
(1232, 'aggregation.start_date', 'ja', '開始日', 'aggregation', '開始日ラベル', datetime('now')),
(1233, 'aggregation.end_date', 'en', 'End Date', 'aggregation', 'End date label', datetime('now')),
(1234, 'aggregation.end_date', 'ja', '終了日', 'aggregation', '終了日ラベル', datetime('now')),
(1235, 'aggregation.error_no_dates', 'en', 'Please select start and end dates', 'aggregation', 'Missing dates error', datetime('now')),
(1236, 'aggregation.error_no_dates', 'ja', '開始日と終了日を選択してください', 'aggregation', '日付未選択エラー', datetime('now')),
(1237, 'aggregation.error_invalid_date_range', 'en', 'Start date must be before end date', 'aggregation', 'Invalid date range error', datetime('now')),
(1238, 'aggregation.error_invalid_date_range', 'ja', '開始日は終了日より前でなければなりません', 'aggregation', '無効な日付範囲エラー', datetime('now'));
-- Translation resources for detail_mgmt
-- Auto-generated from database
-- Category: detail_mgmt

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(1239, 'detail_mgmt.title', 'en', 'Transaction Detail Management', 'detail_mgmt', 'Detail management page title', datetime('now')),
(1240, 'detail_mgmt.title', 'ja', '明細管理', 'detail_mgmt', '明細管理ページタイトル', datetime('now')),
(1241, 'detail_mgmt.transaction_date', 'en', 'Transaction Date', 'detail_mgmt', 'Transaction date label', datetime('now')),
(1242, 'detail_mgmt.transaction_date', 'ja', '取引日', 'detail_mgmt', '取引日ラベル', datetime('now')),
(1243, 'detail_mgmt.account', 'en', 'Account', 'detail_mgmt', 'Account label', datetime('now')),
(1244, 'detail_mgmt.account', 'ja', '口座', 'detail_mgmt', '口座ラベル', datetime('now')),
(1245, 'detail_mgmt.shop', 'en', 'Shop', 'detail_mgmt', 'Shop label', datetime('now')),
(1246, 'detail_mgmt.shop', 'ja', '店舗', 'detail_mgmt', '店舗ラベル', datetime('now')),
(1247, 'detail_mgmt.total_amount', 'en', 'Total Amount', 'detail_mgmt', 'Total amount label', datetime('now')),
(1248, 'detail_mgmt.total_amount', 'ja', '合計金額', 'detail_mgmt', '合計金額ラベル', datetime('now')),
(1249, 'detail_mgmt.add_detail', 'en', '+ Add Detail', 'detail_mgmt', 'Add detail button', datetime('now')),
(1250, 'detail_mgmt.add_detail', 'ja', '+ 明細追加', 'detail_mgmt', '明細追加ボタン', datetime('now')),
(1251, 'detail_mgmt.edit_detail', 'en', 'Edit Detail', 'detail_mgmt', 'Edit detail title', datetime('now')),
(1252, 'detail_mgmt.edit_detail', 'ja', '明細編集', 'detail_mgmt', '明細編集タイトル', datetime('now')),
(1253, 'detail_mgmt.item_name', 'en', 'Item Name', 'detail_mgmt', 'Item name label', datetime('now')),
(1254, 'detail_mgmt.item_name', 'ja', '品目名', 'detail_mgmt', '品目名ラベル', datetime('now')),
(1255, 'detail_mgmt.amount', 'en', 'Amount', 'detail_mgmt', 'Amount label', datetime('now')),
(1256, 'detail_mgmt.amount', 'ja', '金額', 'detail_mgmt', '金額ラベル', datetime('now')),
(1257, 'detail_mgmt.amount_excluding_tax', 'en', 'Amount (Excl. Tax)', 'detail_mgmt', 'Amount excluding tax label', datetime('now')),
(1258, 'detail_mgmt.amount_excluding_tax', 'ja', '税抜金額', 'detail_mgmt', '税抜金額ラベル', datetime('now')),
(1259, 'detail_mgmt.amount_including_tax', 'en', 'Amount (Incl. Tax)', 'detail_mgmt', 'Amount including tax label', datetime('now')),
(1260, 'detail_mgmt.amount_including_tax', 'ja', '税込金額', 'detail_mgmt', '税込金額ラベル', datetime('now')),
(1261, 'detail_mgmt.tax', 'en', 'Tax', 'detail_mgmt', 'Tax label', datetime('now')),
(1262, 'detail_mgmt.tax', 'ja', '税額', 'detail_mgmt', '税額ラベル', datetime('now')),
(1263, 'detail_mgmt.tax_rate', 'en', 'Tax Rate (%)', 'detail_mgmt', 'Tax rate label', datetime('now')),
(1264, 'detail_mgmt.tax_rate', 'ja', '税率 (%)', 'detail_mgmt', '税率ラベル', datetime('now')),
(1265, 'detail_mgmt.tax_amount', 'en', 'Tax Amount', 'detail_mgmt', 'Tax amount label', datetime('now')),
(1266, 'detail_mgmt.tax_amount', 'ja', '税額', 'detail_mgmt', '税額ラベル', datetime('now')),
(1267, 'detail_mgmt.memo', 'en', 'Memo', 'detail_mgmt', 'Memo label', datetime('now')),
(1268, 'detail_mgmt.memo', 'ja', 'メモ', 'detail_mgmt', 'メモラベル', datetime('now')),
(1269, 'detail_mgmt.delete_confirm_title', 'en', 'Delete Detail', 'detail_mgmt', 'Delete confirmation title', datetime('now')),
(1270, 'detail_mgmt.delete_confirm_title', 'ja', '明細削除', 'detail_mgmt', '削除確認タイトル', datetime('now')),
(1271, 'detail_mgmt.delete_confirm_message', 'en', 'Are you sure you want to delete this detail?', 'detail_mgmt', 'Delete confirmation message', datetime('now')),
(1272, 'detail_mgmt.delete_confirm_message', 'ja', 'この明細を削除してもよろしいですか？', 'detail_mgmt', '削除確認メッセージ', datetime('now')),
(1273, 'detail_mgmt.error_item_name_required', 'en', 'Item name is required', 'detail_mgmt', 'Item name required error', datetime('now')),
(1274, 'detail_mgmt.error_item_name_required', 'ja', '品目名を入力してください', 'detail_mgmt', '品目名必須エラー', datetime('now')),
(1275, 'detail_mgmt.error_category_required', 'en', 'Category is required', 'detail_mgmt', 'Category required error', datetime('now')),
(1276, 'detail_mgmt.error_category_required', 'ja', 'カテゴリを選択してください', 'detail_mgmt', 'カテゴリ必須エラー', datetime('now')),
(1277, 'detail_mgmt.error_invalid_amount', 'en', 'Please enter a valid amount', 'detail_mgmt', 'Invalid amount error', datetime('now')),
(1278, 'detail_mgmt.error_invalid_amount', 'ja', '有効な金額を入力してください', 'detail_mgmt', '無効な金額エラー', datetime('now')),
(1279, 'detail_mgmt.save_success', 'en', 'Detail saved successfully', 'detail_mgmt', 'Save success message', datetime('now')),
(1280, 'detail_mgmt.save_success', 'ja', '明細を保存しました', 'detail_mgmt', '保存成功メッセージ', datetime('now')),
(1281, 'detail_mgmt.save_error', 'en', 'Failed to save detail', 'detail_mgmt', 'Save error message', datetime('now')),
(1282, 'detail_mgmt.save_error', 'ja', '明細の保存に失敗しました', 'detail_mgmt', '保存エラーメッセージ', datetime('now')),
(1283, 'detail_mgmt.delete_success', 'en', 'Detail deleted successfully', 'detail_mgmt', 'Delete success message', datetime('now')),
(1284, 'detail_mgmt.delete_success', 'ja', '明細を削除しました', 'detail_mgmt', '削除成功メッセージ', datetime('now')),
(1285, 'detail_mgmt.delete_error', 'en', 'Failed to delete detail', 'detail_mgmt', 'Delete error message', datetime('now')),
(1286, 'detail_mgmt.delete_error', 'ja', '明細の削除に失敗しました', 'detail_mgmt', '削除エラーメッセージ', datetime('now')),
(1287, 'detail_mgmt.rounding_warning_title', 'en', 'Rounding Warning', 'detail_mgmt', 'Rounding warning title', datetime('now')),
(1288, 'detail_mgmt.rounding_warning_title', 'ja', '端数調整警告', 'detail_mgmt', '端数調整警告タイトル', datetime('now')),
(1289, 'detail_mgmt.rounding_warning_message', 'en', 'Tax calculation resulted in rounding. The total may not match exactly.', 'detail_mgmt', 'Rounding warning message', datetime('now')),
(1290, 'detail_mgmt.rounding_warning_message', 'ja', '税額計算で端数が発生しました。合計金額が一致しない可能性があります。', 'detail_mgmt', '端数調整警告メッセージ', datetime('now'));

-- v2.3.0 aggregation period customization (user_mgmt + validation)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2323, 'user_mgmt.period_settings_title', 'en', 'Aggregation Period Settings', 'user_mgmt', 'Period settings section title', datetime('now')),
(2324, 'user_mgmt.period_settings_title', 'ja', '集計起算日設定', 'user_mgmt', '集計起算日設定セクションタイトル', datetime('now')),
(2325, 'user_mgmt.period_settings_description', 'en', 'Customize the start day of monthly/yearly aggregation cycles to match your salary day, pension payment date, or any other personal schedule.', 'user_mgmt', 'Period settings description', datetime('now')),
(2326, 'user_mgmt.period_settings_description', 'ja', '給料日・年金振込日など、生活サイクルに合わせて月次・年次集計の起算日をカスタマイズできます。', 'user_mgmt', '集計起算日設定の説明', datetime('now')),
(2327, 'user_mgmt.period_settings_open', 'en', 'Open Period Settings', 'user_mgmt', 'Open period settings button', datetime('now')),
(2328, 'user_mgmt.period_settings_open', 'ja', '集計設定を開く', 'user_mgmt', '集計設定を開くボタン', datetime('now')),
(2329, 'user_mgmt.month_start_day_label', 'en', 'Monthly start day (1-31):', 'user_mgmt', 'Monthly start day label', datetime('now')),
(2330, 'user_mgmt.month_start_day_label', 'ja', '月次起算日 (1〜31):', 'user_mgmt', '月次起算日ラベル', datetime('now')),
(2331, 'user_mgmt.year_start_month_label', 'en', 'Yearly start month (1-12):', 'user_mgmt', 'Yearly start month label', datetime('now')),
(2332, 'user_mgmt.year_start_month_label', 'ja', '年次起算月 (1〜12):', 'user_mgmt', '年次起算月ラベル', datetime('now')),
(2333, 'user_mgmt.year_start_day_label', 'en', 'Yearly start day (1-31):', 'user_mgmt', 'Yearly start day label', datetime('now')),
(2334, 'user_mgmt.year_start_day_label', 'ja', '年次起算日 (1〜31):', 'user_mgmt', '年次起算日ラベル', datetime('now')),
(2335, 'user_mgmt.end_of_month_note', 'en', 'If the selected day does not exist in a month, the last day of that month is used.', 'user_mgmt', 'End-of-month fallback note', datetime('now')),
(2336, 'user_mgmt.end_of_month_note', 'ja', '選択した日が存在しない月は末日で対応します。', 'user_mgmt', '月末日対応の注意書き', datetime('now')),
(2337, 'user_mgmt.period_settings_load_failed', 'en', 'Failed to load period settings', 'user_mgmt', 'Period settings load failure', datetime('now')),
(2338, 'user_mgmt.period_settings_load_failed', 'ja', '集計設定の読み込みに失敗しました', 'user_mgmt', '集計設定読み込み失敗', datetime('now')),
(2339, 'user_mgmt.period_settings_saved', 'en', 'Period settings saved', 'user_mgmt', 'Period settings save success', datetime('now')),
(2340, 'user_mgmt.period_settings_saved', 'ja', '集計設定を保存しました', 'user_mgmt', '集計設定保存成功', datetime('now')),
(2341, 'user_mgmt.period_settings_save_failed', 'en', 'Failed to save period settings', 'user_mgmt', 'Period settings save failure', datetime('now')),
(2342, 'user_mgmt.period_settings_save_failed', 'ja', '集計設定の保存に失敗しました', 'user_mgmt', '集計設定保存失敗', datetime('now')),
(2343, 'validation.invalid_period_start_day', 'en', 'Start day must be between 1 and 31', 'validation', 'Invalid period start day', datetime('now')),
(2344, 'validation.invalid_period_start_day', 'ja', '起算日は 1〜31 の範囲で指定してください', 'validation', '起算日範囲エラー', datetime('now')),
(2345, 'validation.invalid_period_start_month', 'en', 'Start month must be between 1 and 12', 'validation', 'Invalid period start month', datetime('now')),
(2346, 'validation.invalid_period_start_month', 'ja', '起算月は 1〜12 の範囲で指定してください', 'validation', '起算月範囲エラー', datetime('now')),
(2347, 'dashboard.balance_as_of', 'en', 'as of {date}', 'dashboard', 'Account balance as-of date label', datetime('now')),
(2348, 'dashboard.balance_as_of', 'ja', '{date} 時点', 'dashboard', '口座別残高の基準日ラベル', datetime('now'));

-- v2.4.0: Monthly period holiday shift resources
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2349, 'user_mgmt.month_holiday_shift_label', 'en', 'If the monthly start day falls on a weekend or public holiday:', 'user_mgmt', 'Monthly holiday shift section label', datetime('now')),
(2350, 'user_mgmt.month_holiday_shift_label', 'ja', '月次起算日が土日祝に当たった場合:', 'user_mgmt', '月次起算日シフトのセクションラベル', datetime('now')),
(2351, 'user_mgmt.month_holiday_shift_none', 'en', 'Use the calendar date as-is', 'user_mgmt', 'Holiday shift: keep calendar date', datetime('now')),
(2352, 'user_mgmt.month_holiday_shift_none', 'ja', 'カレンダー通り', 'user_mgmt', '休日シフト: カレンダー通り', datetime('now')),
(2353, 'user_mgmt.month_holiday_shift_prev', 'en', 'Shift to the preceding weekday', 'user_mgmt', 'Holiday shift: shift to previous weekday', datetime('now')),
(2354, 'user_mgmt.month_holiday_shift_prev', 'ja', '土日祝なら直前の平日', 'user_mgmt', '休日シフト: 直前の平日', datetime('now')),
(2355, 'user_mgmt.month_holiday_shift_next', 'en', 'Shift to the following weekday', 'user_mgmt', 'Holiday shift: shift to next weekday', datetime('now')),
(2356, 'user_mgmt.month_holiday_shift_next', 'ja', '土日祝なら直後の平日', 'user_mgmt', '休日シフト: 直後の平日', datetime('now')),
(2357, 'user_mgmt.month_holiday_shift_note', 'en', 'Applies to the monthly start day only. The yearly start day is fixed to the calendar date.', 'user_mgmt', 'Note about scope of holiday shift', datetime('now')),
(2358, 'user_mgmt.month_holiday_shift_note', 'ja', '月次起算日のみ適用されます。年次起算日はカレンダー通り固定です。', 'user_mgmt', '休日シフトの適用範囲注記', datetime('now')),
(2359, 'validation.invalid_month_period_holiday_shift', 'en', 'Month period holiday shift must be 0, 1, or 2', 'validation', 'Invalid month period holiday shift', datetime('now')),
(2360, 'validation.invalid_month_period_holiday_shift', 'ja', '月次起算日のシフト設定は 0 / 1 / 2 のいずれかである必要があります', 'validation', '月次起算日シフト範囲エラー', datetime('now')),
(2361, 'login.welcome', 'en', 'Welcome, {name}!', 'login', 'Login welcome message with user name placeholder', datetime('now')),
(2362, 'login.welcome', 'ja', 'ようこそ、{name}さん！', 'login', 'ログイン後のウェルカムメッセージ（{name}補間）', datetime('now')),
(2363, 'detail_mgmt.autocomplete_no_match', 'en', 'No matching product in master', 'detail_mgmt', 'Autocomplete empty-result hint when no PRODUCTS row matches the typed query', datetime('now')),
(2364, 'detail_mgmt.autocomplete_no_match', 'ja', 'マスタに一致する商品がありません', 'detail_mgmt', '商品マスタに一致候補が無い場合の autocomplete 表示', datetime('now'));

-- Translation resources for transaction_modal
-- Auto-generated from database
-- Category: transaction_modal

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(1113, 'transaction_modal.shop', 'en', 'Shop', 'transaction_modal', 'Shop label', datetime('now')),
(1114, 'transaction_modal.shop', 'ja', '店舗', 'transaction_modal', '店舗ラベル', datetime('now')),
(1115, 'transaction_modal.manage_shops', 'en', 'Manage Shops', 'transaction_modal', 'Manage shops button', datetime('now')),
(1116, 'transaction_modal.manage_shops', 'ja', '店舗管理', 'transaction_modal', '店舗管理ボタン', datetime('now'));

-- Additional menu items for admin submenu (added 2024-11-21)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1347, 'menu.master_data', 'en', 'Master Data', 'menu', 'Master data submenu', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1348, 'menu.master_data', 'ja', 'マスタ管理', 'menu', 'マスタ管理サブメニュー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1349, 'menu.reports', 'en', 'Reports', 'menu', 'Reports submenu', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1350, 'menu.reports', 'ja', '集計', 'menu', '集計サブメニュー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1351, 'menu.aggregation_daily', 'en', 'Daily Aggregation', 'menu', 'Daily aggregation menu item', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1352, 'menu.aggregation_daily', 'ja', '日次集計', 'menu', '日次集計メニュー項目', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1353, 'menu.aggregation_weekly', 'en', 'Weekly Aggregation', 'menu', 'Weekly aggregation menu item', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1354, 'menu.aggregation_weekly', 'ja', '週次集計', 'menu', '週次集計メニュー項目', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1355, 'menu.aggregation', 'en', 'Monthly Aggregation', 'menu', 'Monthly aggregation menu item', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1356, 'menu.aggregation', 'ja', '月次集計', 'menu', '月次集計メニュー項目', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1357, 'menu.aggregation_yearly', 'en', 'Yearly Aggregation', 'menu', 'Yearly aggregation menu item', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1358, 'menu.aggregation_yearly', 'ja', '年次集計', 'menu', '年次集計メニュー項目', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1359, 'menu.aggregation_period', 'en', 'Period Aggregation', 'menu', 'Period aggregation menu item', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1360, 'menu.aggregation_period', 'ja', '期間別集計', 'menu', '期間別集計メニュー項目', datetime('now'));

-- Admin access denied messages for transaction management (added 2025-01)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1127, 'transaction.admin_access_denied', 'en', 'Transaction management is not available for administrator accounts. Please login as a regular user.', 'transaction_mgmt', 'Admin access denied message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (1128, 'transaction.admin_access_denied', 'ja', '入出金管理は管理者アカウントでは利用できません。一般ユーザーでログインしてください。', 'transaction_mgmt', '管理者アクセス拒否メッセージ', datetime('now'));

-- Scheduled transaction i18n resources (予定入出金)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2053, 'transaction_mgmt.is_scheduled', 'en', 'Scheduled Transaction', 'transaction_mgmt', 'Scheduled transaction checkbox label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2054, 'transaction_mgmt.is_scheduled', 'ja', '予定取引', 'transaction_mgmt', '予定取引チェックボックスラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2055, 'transaction_mgmt.is_scheduled_desc', 'en', 'Mark as planned/scheduled', 'transaction_mgmt', 'Scheduled transaction description', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2056, 'transaction_mgmt.is_scheduled_desc', 'ja', '予定入出金として登録', 'transaction_mgmt', '予定取引の説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2057, 'transaction_mgmt.include_scheduled', 'en', 'Include Scheduled', 'transaction_mgmt', 'Include scheduled filter label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2058, 'transaction_mgmt.include_scheduled', 'ja', '予定を含む', 'transaction_mgmt', '予定を含むフィルターラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2059, 'transaction_mgmt.include_scheduled_desc', 'en', 'Show scheduled transactions', 'transaction_mgmt', 'Include scheduled filter description', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2060, 'transaction_mgmt.include_scheduled_desc', 'ja', '予定入出金を表示', 'transaction_mgmt', '予定を含むフィルターの説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2061, 'transaction_mgmt.scheduled_label', 'en', 'Scheduled', 'transaction_mgmt', 'Scheduled badge label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2062, 'transaction_mgmt.scheduled_label', 'ja', '予定', 'transaction_mgmt', '予定バッジラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2063, 'transaction_mgmt.confirm_scheduled', 'en', 'Mark this scheduled transaction as actual?', 'transaction_mgmt', 'Confirm scheduled transaction dialog', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2064, 'transaction_mgmt.confirm_scheduled', 'ja', 'この予定入出金を確定しますか？', 'transaction_mgmt', '予定確定ダイアログ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2065, 'transaction_mgmt.confirm_btn', 'en', 'Confirm', 'transaction_mgmt', 'Confirm button label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2066, 'transaction_mgmt.confirm_btn', 'ja', '確定', 'transaction_mgmt', '確定ボタンラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2067, 'transaction_mgmt.confirm_error', 'en', 'Failed to confirm scheduled transaction', 'transaction_mgmt', 'Confirm error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2068, 'transaction_mgmt.confirm_error', 'ja', '予定入出金の確定に失敗しました', 'transaction_mgmt', '確定エラーメッセージ', datetime('now'));

-- Aggregation scheduled filter and error i18n resources
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2075, 'aggregation.error_invalid_day', 'en', 'Invalid day for the specified month.', 'aggregation', 'Invalid day error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2076, 'aggregation.error_invalid_day', 'ja', '指定された月に対して無効な日です。', 'aggregation', '無効な日エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2077, 'aggregation.error_invalid_date_format', 'en', 'Invalid date format.', 'aggregation', 'Invalid date format error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2078, 'aggregation.error_invalid_date_format', 'ja', '無効な日付形式です。', 'aggregation', '無効な日付形式エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2079, 'common.not_authenticated', 'en', 'Not authenticated. Please login.', 'common', 'Not authenticated error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2080, 'common.not_authenticated', 'ja', '認証されていません。ログインしてください。', 'common', '未認証エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2081, 'aggregation.include_scheduled', 'en', 'Include Scheduled', 'aggregation', 'Include scheduled checkbox label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2082, 'aggregation.include_scheduled', 'ja', '予定を含む', 'aggregation', '予定を含むチェックボックスラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2083, 'aggregation.include_scheduled_desc', 'en', 'Include scheduled transactions', 'aggregation', 'Include scheduled checkbox description', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2084, 'aggregation.include_scheduled_desc', 'ja', '予定入出金を含む', 'aggregation', '予定を含むチェックボックス説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2085, 'aggregation.week_range_label', 'en', 'Target week', 'aggregation', 'Week range display label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2086, 'aggregation.week_range_label', 'ja', '集計対象週', 'aggregation', '週範囲表示ラベル', datetime('now'));

-- Dashboard i18n resources (added 2025-01)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2001, 'menu.dashboard', 'en', 'Dashboard', 'menu', 'Dashboard menu item', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2002, 'menu.dashboard', 'ja', 'ダッシュボード', 'menu', 'ダッシュボードメニュー項目', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2003, 'dashboard.title', 'en', 'Dashboard', 'dashboard', 'Dashboard page title', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2004, 'dashboard.title', 'ja', 'ダッシュボード', 'dashboard', 'ダッシュボードページタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2005, 'dashboard.filter', 'en', 'Filter', 'dashboard', 'Filter section header', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2006, 'dashboard.filter', 'ja', 'フィルター', 'dashboard', 'フィルターセクションヘッダー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2007, 'dashboard.year', 'en', 'Year:', 'dashboard', 'Year label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2008, 'dashboard.year', 'ja', '年:', 'dashboard', '年ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2009, 'dashboard.month', 'en', 'Month:', 'dashboard', 'Month label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2010, 'dashboard.month', 'ja', '月:', 'dashboard', '月ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2011, 'dashboard.trend_months', 'en', 'Aggregation Period:', 'dashboard', 'Aggregation period label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2012, 'dashboard.trend_months', 'ja', '集計期間:', 'dashboard', '集計期間ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2013, 'dashboard.execute', 'en', 'Execute', 'dashboard', 'Execute button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2014, 'dashboard.execute', 'ja', '集計', 'dashboard', '集計ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2015, 'dashboard.expense_by_category', 'en', 'Expense by Category', 'dashboard', 'Pie chart title', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2016, 'dashboard.expense_by_category', 'ja', 'カテゴリ別支出', 'dashboard', '円グラフタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2017, 'dashboard.category_comparison', 'en', 'Category Comparison', 'dashboard', 'Bar chart title', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2018, 'dashboard.category_comparison', 'ja', 'カテゴリ別比較', 'dashboard', '棒グラフタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2019, 'dashboard.monthly_trend', 'en', 'Monthly Trend', 'dashboard', 'Line chart title', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2020, 'dashboard.monthly_trend', 'ja', '月別推移', 'dashboard', '折れ線グラフタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2021, 'dashboard.expense', 'en', 'Expense', 'dashboard', 'Expense label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2022, 'dashboard.expense', 'ja', '支出', 'dashboard', '支出ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2023, 'dashboard.income', 'en', 'Income', 'dashboard', 'Income label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2024, 'dashboard.income', 'ja', '収入', 'dashboard', '収入ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2025, 'dashboard.balance', 'en', 'Balance', 'dashboard', 'Balance label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2026, 'dashboard.balance', 'ja', '収支', 'dashboard', '収支ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2027, 'dashboard.no_data', 'en', 'No data available', 'dashboard', 'No data message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2028, 'dashboard.no_data', 'ja', 'データがありません', 'dashboard', 'データなしメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2029, 'dashboard.loading', 'en', 'Loading...', 'dashboard', 'Loading message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2030, 'dashboard.loading', 'ja', '読み込み中...', 'dashboard', '読み込み中メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2031, 'dashboard.error_invalid_year', 'en', 'Invalid year', 'dashboard', 'Invalid year error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2032, 'dashboard.error_invalid_year', 'ja', '無効な年です', 'dashboard', '無効な年エラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2033, 'dashboard.error_invalid_month', 'en', 'Invalid month', 'dashboard', 'Invalid month error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2034, 'dashboard.error_invalid_month', 'ja', '無効な月です', 'dashboard', '無効な月エラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2035, 'dashboard.admin_access_denied', 'en', 'Dashboard is not available for administrator accounts. Please login as a regular user.', 'dashboard', 'Admin access denied message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2036, 'dashboard.admin_access_denied', 'ja', 'ダッシュボードは管理者アカウントでは利用できません。一般ユーザーでログインしてください。', 'dashboard', '管理者アクセス拒否メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2037, 'dashboard.year_suffix', 'en', '/', 'dashboard', 'Year suffix for period display', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2038, 'dashboard.year_suffix', 'ja', '年', 'dashboard', '期間表示の年サフィックス', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2039, 'dashboard.month_suffix', 'en', '', 'dashboard', 'Month suffix for period display', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2040, 'dashboard.month_suffix', 'ja', '月', 'dashboard', '期間表示の月サフィックス', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2041, 'common.back', 'en', '← Back', 'common', 'Back button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2042, 'common.back', 'ja', '← 戻る', 'common', '戻るボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2043, 'common.hide', 'en', 'Hide', 'common', 'Hide button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2044, 'common.hide', 'ja', '非表示', 'common', '非表示ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2045, 'category_mgmt.hide_confirm', 'en', 'Are you sure you want to hide this category? It will no longer appear in selection lists.', 'category_mgmt', 'Hide category confirmation', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2046, 'category_mgmt.hide_confirm', 'ja', 'この費目を非表示にしますか？選択リストに表示されなくなります。', 'category_mgmt', '費目非表示確認', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2047, 'category_mgmt.hide_confirm_with_children', 'en', 'Are you sure you want to hide this category? All sub-categories will also be hidden.', 'category_mgmt', 'Hide category with children confirmation', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2048, 'category_mgmt.hide_confirm_with_children', 'ja', 'この費目を非表示にしますか？配下の小分類もすべて非表示になります。', 'category_mgmt', '費目非表示確認（子カテゴリあり）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2049, 'common.show', 'en', 'Show', 'common', 'Show/re-enable button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2050, 'common.show', 'ja', '再表示', 'common', '再表示ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2051, 'category_mgmt.hidden', 'en', 'Hidden', 'category_mgmt', 'Hidden category label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2052, 'category_mgmt.hidden', 'ja', '非表示', 'category_mgmt', '非表示カテゴリラベル', datetime('now'));

-- v2.0.0: Header recalculation prompts (auto-recompute TOTAL_AMOUNT from details)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2087, 'detail_mgmt.header_recalc_confirm', 'en', 'The header total ({0}) differs from what the details would total ({1}).\n\nOverwrite the header with the recalculated value?', 'detail_mgmt', 'Confirm overwriting header total after detail or tax-setting change', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2088, 'detail_mgmt.header_recalc_confirm', 'ja', 'ヘッダの合計金額（{0}）が明細から計算した値（{1}）と一致しません。\n\nヘッダを再計算後の値で上書きしますか？', 'detail_mgmt', '明細編集や税方式変更後のヘッダ金額上書き確認', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2089, 'detail_mgmt.header_recalc_error', 'en', 'Failed to update the header total', 'detail_mgmt', 'Header recalculation persistence error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2090, 'detail_mgmt.header_recalc_error', 'ja', 'ヘッダ合計の更新に失敗しました', 'detail_mgmt', 'ヘッダ再計算の保存エラー', datetime('now'));

-- v2.0.0: Data maintenance section on dashboard (bulk header total recalc + rollback)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2091, 'maintenance.title', 'en', 'Data Maintenance', 'maintenance', 'Section heading on dashboard', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2092, 'maintenance.title', 'ja', 'データメンテナンス', 'maintenance', 'ダッシュボードのセクション見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2093, 'maintenance.recalc_description', 'en', 'Recalculate every transaction''s header total from its details. A backup is taken automatically before the change.', 'maintenance', 'Description of the recalc action', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2094, 'maintenance.recalc_description', 'ja', '全取引のヘッダ合計金額を明細から再計算します。実行前に自動でバックアップを作成します。', 'maintenance', '再計算機能の説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2095, 'maintenance.recalc_button', 'en', 'Recalculate All Header Totals', 'maintenance', 'Recalc button label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2096, 'maintenance.recalc_button', 'ja', 'ヘッダ合計を一括再計算', 'maintenance', '再計算ボタンラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2097, 'maintenance.rollback_button', 'en', 'Roll Back to Pre-Recalc Backup', 'maintenance', 'Rollback button label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2098, 'maintenance.rollback_button', 'ja', '再計算前の状態に戻す', 'maintenance', 'ロールバックボタンラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2099, 'maintenance.recalc_confirm', 'en', 'Recalculate every transaction''s header total from its details? A backup of the database will be taken automatically before the change.', 'maintenance', 'Recalc confirm dialog', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2100, 'maintenance.recalc_confirm', 'ja', '全取引のヘッダ合計金額を明細から再計算しますか？\n\n実行前に自動でデータベースのバックアップを作成します。', 'maintenance', '再計算確認ダイアログ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2101, 'maintenance.recalc_in_progress', 'en', 'Recalculating... Please wait.', 'maintenance', 'Recalc progress message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2102, 'maintenance.recalc_in_progress', 'ja', '再計算中です。しばらくお待ちください。', 'maintenance', '再計算進行中メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2103, 'maintenance.recalc_success', 'en', 'Recalculation complete: {0} tax-setting corrections, {1} total overwrites, {2} unchanged (out of {3} headers).', 'maintenance', 'Recalc success message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2104, 'maintenance.recalc_success', 'ja', '再計算が完了しました：税方式補正 {0} 件、合計金額上書き {1} 件、変更なし {2} 件 / 合計 {3} 件。', 'maintenance', '再計算成功メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2105, 'maintenance.recalc_error', 'en', 'Recalculation failed', 'maintenance', 'Recalc error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2106, 'maintenance.recalc_error', 'ja', '再計算に失敗しました', 'maintenance', '再計算エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2107, 'maintenance.rollback_confirm', 'en', 'Restore the header totals to their pre-recalculation values from the backup?', 'maintenance', 'Rollback confirm dialog', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2108, 'maintenance.rollback_confirm', 'ja', 'ヘッダの合計金額を再計算前の値（バックアップから）に戻しますか？', 'maintenance', 'ロールバック確認ダイアログ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2109, 'maintenance.rollback_in_progress', 'en', 'Rolling back... Please wait.', 'maintenance', 'Rollback progress message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2110, 'maintenance.rollback_in_progress', 'ja', '元に戻しています。しばらくお待ちください。', 'maintenance', 'ロールバック進行中メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2111, 'maintenance.rollback_success', 'en', 'Rolled back {0} header totals to backup values.', 'maintenance', 'Rollback success message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2112, 'maintenance.rollback_success', 'ja', '{0}件のヘッダ合計をバックアップ値に戻しました。', 'maintenance', 'ロールバック成功メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2113, 'maintenance.rollback_error', 'en', 'Rollback failed', 'maintenance', 'Rollback error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2114, 'maintenance.rollback_error', 'ja', 'ロールバックに失敗しました', 'maintenance', 'ロールバックエラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2115, 'maintenance.rollback_no_backup', 'en', 'No backup is available to roll back to.', 'maintenance', 'Rollback unavailable message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2116, 'maintenance.rollback_no_backup', 'ja', 'ロールバック先のバックアップがありません。', 'maintenance', 'ロールバック不可メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2117, 'maintenance.changelog_summary', 'en', 'View change log', 'maintenance', 'Disclosure summary for change log details', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2118, 'maintenance.changelog_summary', 'ja', '変更ログを表示', 'maintenance', '変更ログ詳細の開示見出し', datetime('now'));

-- v2.0.0: Account Balances panel on dashboard
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2119, 'dashboard.account_balances', 'en', 'Account Balances', 'dashboard', 'Account balances panel heading', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2120, 'dashboard.account_balances', 'ja', '口座別残高', 'dashboard', '口座残高パネルの見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2121, 'dashboard.balances_as_of', 'en', 'As of:', 'dashboard', 'As-of date label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2122, 'dashboard.balances_as_of', 'ja', '基準日：', 'dashboard', '基準日ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2123, 'dashboard.account_name', 'en', 'Account', 'dashboard', 'Account name column header', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2124, 'dashboard.account_name', 'ja', '口座', 'dashboard', '口座名カラム見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2127, 'dashboard.balances_loading', 'en', 'Loading...', 'dashboard', 'Loading state', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2128, 'dashboard.balances_loading', 'ja', '読み込み中...', 'dashboard', '読み込み中状態', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2129, 'dashboard.balances_empty', 'en', 'No accounts to display', 'dashboard', 'Empty balances state', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2130, 'dashboard.balances_empty', 'ja', '表示できる口座がありません', 'dashboard', '残高なし状態', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2131, 'dashboard.balances_error', 'en', 'Failed to load account balances', 'dashboard', 'Balance load error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2132, 'dashboard.balances_error', 'ja', '口座残高の取得に失敗しました', 'dashboard', '残高取得エラー', datetime('now'));

-- v2.1.0: Recurring Scheduled Transactions
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2133, 'menu.recurring_rule', 'en', 'Recurring Rule', 'menu', 'Admin menu item for recurring scheduled transactions', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2134, 'menu.recurring_rule', 'ja', '繰り返し予定', 'menu', '繰り返し予定入出金の管理メニュー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2135, 'common.reset', 'en', 'Reset', 'common', 'Reset button label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2136, 'common.reset', 'ja', 'リセット', 'common', 'リセットボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2137, 'common.tax_round_down', 'en', 'Round down', 'common', 'Tax rounding mode: floor', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2138, 'common.tax_round_down', 'ja', '切り捨て', 'common', '税丸めモード:切り捨て', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2139, 'common.tax_round_half_up', 'en', 'Half up', 'common', 'Tax rounding mode: half up', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2140, 'common.tax_round_half_up', 'ja', '四捨五入', 'common', '税丸めモード:四捨五入', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2141, 'common.tax_round_up', 'en', 'Round up', 'common', 'Tax rounding mode: ceil', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2142, 'common.tax_round_up', 'ja', '切り上げ', 'common', '税丸めモード:切り上げ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2143, 'common.tax_excluded', 'en', 'Tax-excluded', 'common', 'Total amount is exclusive of tax', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2144, 'common.tax_excluded', 'ja', '税抜', 'common', '合計金額は税抜', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2145, 'common.tax_included', 'en', 'Tax-included', 'common', 'Total amount is inclusive of tax', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2146, 'common.tax_included', 'ja', '税込', 'common', '合計金額は税込', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2147, 'recurring_rule.title', 'en', 'Recurring Rule', 'recurring_rule', 'Recurring rule page title', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2148, 'recurring_rule.title', 'ja', '繰り返し予定ルール', 'recurring_rule', '繰り返し予定ルール画面タイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2149, 'recurring_rule.section_cycle', 'en', 'Cycle', 'recurring_rule', 'Cycle section heading', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2150, 'recurring_rule.section_cycle', 'ja', '周期', 'recurring_rule', '周期セクション見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2151, 'recurring_rule.rule_name', 'en', 'Rule name (optional):', 'recurring_rule', 'Rule name field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2152, 'recurring_rule.rule_name', 'ja', 'ルール名（任意）：', 'recurring_rule', 'ルール名ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2153, 'recurring_rule.cycle_kind', 'en', 'Cycle kind:', 'recurring_rule', 'Cycle kind radio group label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2154, 'recurring_rule.cycle_kind', 'ja', 'サイクル種別：', 'recurring_rule', 'サイクル種別ラジオラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2155, 'recurring_rule.cycle_daily', 'en', 'Daily', 'recurring_rule', 'Cycle kind: every N days', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2156, 'recurring_rule.cycle_daily', 'ja', '日次', 'recurring_rule', 'サイクル種別:n日毎', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2157, 'recurring_rule.cycle_monthly', 'en', 'Monthly', 'recurring_rule', 'Cycle kind: every N months on a fixed day', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2158, 'recurring_rule.cycle_monthly', 'ja', '月次', 'recurring_rule', 'サイクル種別:n月毎の指定日', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2159, 'recurring_rule.interval', 'en', 'Interval:', 'recurring_rule', 'Interval (n) field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2160, 'recurring_rule.interval', 'ja', '間隔：', 'recurring_rule', '間隔ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2161, 'recurring_rule.anchor_date', 'en', 'Anchor date:', 'recurring_rule', 'Daily-cycle anchor field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2162, 'recurring_rule.anchor_date', 'ja', '起点日：', 'recurring_rule', '日次サイクルの起点ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2163, 'recurring_rule.day_of_month', 'en', 'Day of month (1–31):', 'recurring_rule', 'Monthly-cycle day-of-month field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2164, 'recurring_rule.day_of_month', 'ja', '日付指定（1〜31）：', 'recurring_rule', '月次サイクルの日付ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2165, 'recurring_rule.start_date', 'en', 'Start date:', 'recurring_rule', 'Period start field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2166, 'recurring_rule.start_date', 'ja', '開始日：', 'recurring_rule', '期間開始日ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2167, 'recurring_rule.end_date', 'en', 'End date:', 'recurring_rule', 'Period end field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2168, 'recurring_rule.end_date', 'ja', '終了日：', 'recurring_rule', '期間終了日ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2169, 'recurring_rule.section_header', 'en', 'Header template', 'recurring_rule', 'Header template section heading', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2170, 'recurring_rule.section_header', 'ja', 'ヘッダーテンプレート', 'recurring_rule', 'ヘッダーテンプレート見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2171, 'recurring_rule.shop', 'en', 'Shop:', 'recurring_rule', 'Shop field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2172, 'recurring_rule.shop', 'ja', '店舗：', 'recurring_rule', '店舗ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2173, 'recurring_rule.category1', 'en', 'Category 1:', 'recurring_rule', 'Major category field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2174, 'recurring_rule.category1', 'ja', 'カテゴリ1：', 'recurring_rule', '大カテゴリラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2175, 'recurring_rule.from_account', 'en', 'From account:', 'recurring_rule', 'Source account field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2176, 'recurring_rule.from_account', 'ja', '出金口座：', 'recurring_rule', '出金口座ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2177, 'recurring_rule.to_account', 'en', 'To account:', 'recurring_rule', 'Destination account field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2178, 'recurring_rule.to_account', 'ja', '入金口座：', 'recurring_rule', '入金口座ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2179, 'recurring_rule.total_amount', 'en', 'Total amount:', 'recurring_rule', 'Header total amount field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2180, 'recurring_rule.total_amount', 'ja', '合計金額：', 'recurring_rule', 'ヘッダー合計金額ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2181, 'recurring_rule.tax_rounding', 'en', 'Tax rounding:', 'recurring_rule', 'Tax rounding mode field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2182, 'recurring_rule.tax_rounding', 'ja', '税丸め：', 'recurring_rule', '税丸めモードラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2183, 'recurring_rule.tax_included', 'en', 'Tax type:', 'recurring_rule', 'Tax-included vs tax-excluded field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2184, 'recurring_rule.tax_included', 'ja', '内税/外税：', 'recurring_rule', '内税/外税ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2185, 'recurring_rule.header_memo', 'en', 'Header memo:', 'recurring_rule', 'Header memo field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2186, 'recurring_rule.header_memo', 'ja', 'ヘッダーメモ：', 'recurring_rule', 'ヘッダーメモラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2187, 'recurring_rule.section_detail', 'en', 'Detail template', 'recurring_rule', 'Detail template section heading', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2188, 'recurring_rule.section_detail', 'ja', '明細テンプレート', 'recurring_rule', '明細テンプレート見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2189, 'recurring_rule.category2', 'en', 'Category 2:', 'recurring_rule', 'Middle category field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2190, 'recurring_rule.category2', 'ja', 'カテゴリ2：', 'recurring_rule', '中カテゴリラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2191, 'recurring_rule.category3', 'en', 'Category 3:', 'recurring_rule', 'Minor category field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2192, 'recurring_rule.category3', 'ja', 'カテゴリ3：', 'recurring_rule', '小カテゴリラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2193, 'recurring_rule.item_name', 'en', 'Item name:', 'recurring_rule', 'Detail item name field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2194, 'recurring_rule.item_name', 'ja', '品目名：', 'recurring_rule', '品目名ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2195, 'recurring_rule.amount', 'en', 'Amount:', 'recurring_rule', 'Detail amount field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2196, 'recurring_rule.amount', 'ja', '金額：', 'recurring_rule', '明細金額ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2197, 'recurring_rule.tax_rate', 'en', 'Tax rate (%):', 'recurring_rule', 'Detail tax rate field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2198, 'recurring_rule.tax_rate', 'ja', '税率（%）：', 'recurring_rule', '税率ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2199, 'recurring_rule.tax_amount', 'en', 'Tax amount:', 'recurring_rule', 'Detail tax amount field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2200, 'recurring_rule.tax_amount', 'ja', '税額：', 'recurring_rule', '税額ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2201, 'recurring_rule.amount_including_tax', 'en', 'Amount (incl. tax):', 'recurring_rule', 'Detail tax-included amount field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2202, 'recurring_rule.amount_including_tax', 'ja', '税込金額：', 'recurring_rule', '税込金額ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2203, 'recurring_rule.detail_memo', 'en', 'Detail memo:', 'recurring_rule', 'Detail memo field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2204, 'recurring_rule.detail_memo', 'ja', '明細メモ：', 'recurring_rule', '明細メモラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2205, 'recurring_rule.create', 'en', 'Create rule', 'recurring_rule', 'Create rule submit button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2206, 'recurring_rule.create', 'ja', 'ルール作成', 'recurring_rule', 'ルール作成送信ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2207, 'recurring_rule.create_success', 'en', 'Created rule #{0} with {1} occurrences.', 'recurring_rule', 'Successful create message ({0} = rule_id, {1} = generated_count)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2208, 'recurring_rule.create_success', 'ja', 'ルール #{0} を作成しました。{1} 件の予定を生成しました。', 'recurring_rule', 'ルール作成成功メッセージ（{0}=rule_id, {1}=生成件数）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2209, 'recurring_rule.create_failed', 'en', 'Failed to create rule:', 'recurring_rule', 'Create failure prefix (backend error appended)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2210, 'recurring_rule.create_failed', 'ja', 'ルール作成に失敗しました：', 'recurring_rule', 'ルール作成失敗メッセージのプレフィックス、後ろにバックエンドエラーが続く', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2211, 'recurring_rule.err_category1_required', 'en', 'Category 1 is required.', 'recurring_rule', 'Validation error: category1 unselected', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2212, 'recurring_rule.err_category1_required', 'ja', 'カテゴリ1は必須です。', 'recurring_rule', '検証エラー:カテゴリ1未選択', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2213, 'recurring_rule.err_item_name_required', 'en', 'Item name is required.', 'recurring_rule', 'Validation error: item_name empty', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2214, 'recurring_rule.err_item_name_required', 'ja', '品目名は必須です。', 'recurring_rule', '検証エラー:品目名未入力', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2215, 'recurring_rule.err_day_of_month_invalid', 'en', 'Day of month must be 1–31.', 'recurring_rule', 'Validation error: day_of_month out of range', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2216, 'recurring_rule.err_day_of_month_invalid', 'ja', '日付指定は 1〜31 の範囲で入力してください。', 'recurring_rule', '検証エラー:日付指定が範囲外', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2217, 'recurring_rule.holiday_shift', 'en', 'Holiday shift:', 'recurring_rule', 'Holiday shift mode field label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2218, 'recurring_rule.holiday_shift', 'ja', '土日祝シフト：', 'recurring_rule', '土日祝シフトモードラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2219, 'recurring_rule.holiday_shift_none', 'en', 'No shift', 'recurring_rule', 'Holiday shift: keep the date as-is', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2220, 'recurring_rule.holiday_shift_none', 'ja', '変更なし', 'recurring_rule', '土日祝シフト:そのまま', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2221, 'recurring_rule.holiday_shift_prev', 'en', 'Previous business day (payday)', 'recurring_rule', 'Holiday shift: roll back to the prior business day', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2222, 'recurring_rule.holiday_shift_prev', 'ja', '前倒し（給料日想定）', 'recurring_rule', '土日祝シフト:直前の平日', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2223, 'recurring_rule.holiday_shift_next', 'en', 'Next business day (debit)', 'recurring_rule', 'Holiday shift: roll forward to the next business day', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2224, 'recurring_rule.holiday_shift_next', 'ja', '後倒し（引落想定）', 'recurring_rule', '土日祝シフト:直後の平日', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2225, 'recurring_rule.section_existing_rules', 'en', 'Existing rules', 'recurring_rule', 'Rule list section heading', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2226, 'recurring_rule.section_existing_rules', 'ja', '登録済みルール', 'recurring_rule', 'ルール一覧セクション見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2227, 'recurring_rule.col_rule_name', 'en', 'Name', 'recurring_rule', 'Rule list column: name', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2228, 'recurring_rule.col_rule_name', 'ja', '名称', 'recurring_rule', 'ルール一覧カラム:名称', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2229, 'recurring_rule.col_period', 'en', 'Cycle', 'recurring_rule', 'Rule list column: cycle', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2230, 'recurring_rule.col_period', 'ja', '周期', 'recurring_rule', 'ルール一覧カラム:周期', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2231, 'recurring_rule.col_period_range', 'en', 'Period', 'recurring_rule', 'Rule list column: start–end', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2232, 'recurring_rule.col_period_range', 'ja', '期間', 'recurring_rule', 'ルール一覧カラム:開始-終了', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2233, 'recurring_rule.col_amount', 'en', 'Amount', 'recurring_rule', 'Rule list column: amount', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2234, 'recurring_rule.col_amount', 'ja', '金額', 'recurring_rule', 'ルール一覧カラム:金額', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2235, 'recurring_rule.col_occurrences', 'en', 'Count', 'recurring_rule', 'Rule list column: occurrence count', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2236, 'recurring_rule.col_occurrences', 'ja', '件数', 'recurring_rule', 'ルール一覧カラム:生成件数', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2237, 'recurring_rule.col_actions', 'en', 'Actions', 'recurring_rule', 'Rule list column: actions', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2238, 'recurring_rule.col_actions', 'ja', '操作', 'recurring_rule', 'ルール一覧カラム:操作', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2239, 'recurring_rule.delete', 'en', 'Delete', 'recurring_rule', 'Delete row button', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2240, 'recurring_rule.delete', 'ja', '削除', 'recurring_rule', '行削除ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2241, 'recurring_rule.no_rules', 'en', 'No rules registered yet.', 'recurring_rule', 'Empty state for the rule list', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2242, 'recurring_rule.no_rules', 'ja', '登録済みルールはまだありません。', 'recurring_rule', 'ルール一覧の空状態', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2243, 'recurring_rule.delete_confirm_title', 'en', 'Delete rule', 'recurring_rule', 'Delete confirm modal title', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2244, 'recurring_rule.delete_confirm_title', 'ja', 'ルール削除', 'recurring_rule', 'ルール削除確認モーダルタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2245, 'recurring_rule.delete_confirm_message', 'en', 'Delete rule "{0}"? It currently has {1} generated occurrence(s).', 'recurring_rule', 'Delete confirm body. {0}=name, {1}=count', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2246, 'recurring_rule.delete_confirm_message', 'ja', 'ルール「{0}」を削除しますか？関連する予定取引が {1} 件あります。', 'recurring_rule', '削除確認本文。{0}=名称、{1}=件数', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2247, 'recurring_rule.delete_only_rule', 'en', 'Delete rule only
(keep transactions)', 'recurring_rule', 'Detach-mode button: keep generated occurrences', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2248, 'recurring_rule.delete_only_rule', 'ja', 'ルールのみ削除
（予定取引は残す）', 'recurring_rule', '分離モードボタン:生成済み予定は残す', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2249, 'recurring_rule.delete_rule_and_data', 'en', 'Delete rule + transactions', 'recurring_rule', 'Cascade-mode button: also drop occurrences', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2250, 'recurring_rule.delete_rule_and_data', 'ja', 'ルールと予定取引を削除', 'recurring_rule', 'カスケードモードボタン:予定も削除', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2251, 'recurring_rule.delete_success', 'en', 'Rule #{0} deleted.', 'recurring_rule', 'Successful delete message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2252, 'recurring_rule.delete_success', 'ja', 'ルール #{0} を削除しました。', 'recurring_rule', '削除成功メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2253, 'recurring_rule.delete_failed', 'en', 'Failed to delete rule:', 'recurring_rule', 'Delete failure prefix', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2254, 'recurring_rule.delete_failed', 'ja', 'ルール削除に失敗しました：', 'recurring_rule', '削除失敗メッセージのプレフィックス', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2255, 'recurring_rule.monthly_mode', 'en', 'Monthly day rule:', 'recurring_rule', 'Monthly cycle sub-mode label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2256, 'recurring_rule.monthly_mode', 'ja', '月次の日付決定方式：', 'recurring_rule', '月次サイクルのサブモードラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2257, 'recurring_rule.monthly_mode_day_of_month', 'en', 'Day of month', 'recurring_rule', 'Monthly sub-mode: fixed day of month', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2258, 'recurring_rule.monthly_mode_day_of_month', 'ja', '日付指定', 'recurring_rule', '月次サブモード:日付固定', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2259, 'recurring_rule.monthly_mode_nth_weekday', 'en', 'Nth weekday of month', 'recurring_rule', 'Monthly sub-mode: Nth weekday (e.g. 4th Thursday)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2260, 'recurring_rule.monthly_mode_nth_weekday', 'ja', '第N週指定曜日', 'recurring_rule', '月次サブモード:第N週の指定曜日（例:第4木曜）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2261, 'recurring_rule.week_of_month', 'en', 'Week of month:', 'recurring_rule', 'Nth-weekday week selector label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2262, 'recurring_rule.week_of_month', 'ja', '第何週：', 'recurring_rule', '第N週セレクタラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2263, 'recurring_rule.week_1', 'en', '1st', 'recurring_rule', 'Week 1 option', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2264, 'recurring_rule.week_1', 'ja', '第1週', 'recurring_rule', '第1週オプション', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2265, 'recurring_rule.week_2', 'en', '2nd', 'recurring_rule', 'Week 2 option', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2266, 'recurring_rule.week_2', 'ja', '第2週', 'recurring_rule', '第2週オプション', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2267, 'recurring_rule.week_3', 'en', '3rd', 'recurring_rule', 'Week 3 option', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2268, 'recurring_rule.week_3', 'ja', '第3週', 'recurring_rule', '第3週オプション', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2269, 'recurring_rule.week_4', 'en', '4th', 'recurring_rule', 'Week 4 option', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2270, 'recurring_rule.week_4', 'ja', '第4週', 'recurring_rule', '第4週オプション', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2271, 'recurring_rule.week_last', 'en', 'Last', 'recurring_rule', 'Last week option (week=5 in DB)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2272, 'recurring_rule.week_last', 'ja', '最終週', 'recurring_rule', '最終週オプション（DB値=5）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2273, 'recurring_rule.day_of_week', 'en', 'Day of week:', 'recurring_rule', 'Nth-weekday weekday selector label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2274, 'recurring_rule.day_of_week', 'ja', '曜日：', 'recurring_rule', '曜日セレクタラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2275, 'recurring_rule.weekday_mon', 'en', 'Mon', 'recurring_rule', 'Weekday: Monday (ISO 1)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2276, 'recurring_rule.weekday_mon', 'ja', '月', 'recurring_rule', '曜日:月（ISO 1）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2277, 'recurring_rule.weekday_tue', 'en', 'Tue', 'recurring_rule', 'Weekday: Tuesday (ISO 2)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2278, 'recurring_rule.weekday_tue', 'ja', '火', 'recurring_rule', '曜日:火（ISO 2）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2279, 'recurring_rule.weekday_wed', 'en', 'Wed', 'recurring_rule', 'Weekday: Wednesday (ISO 3)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2280, 'recurring_rule.weekday_wed', 'ja', '水', 'recurring_rule', '曜日:水（ISO 3）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2281, 'recurring_rule.weekday_thu', 'en', 'Thu', 'recurring_rule', 'Weekday: Thursday (ISO 4)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2282, 'recurring_rule.weekday_thu', 'ja', '木', 'recurring_rule', '曜日:木（ISO 4）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2283, 'recurring_rule.weekday_fri', 'en', 'Fri', 'recurring_rule', 'Weekday: Friday (ISO 5)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2284, 'recurring_rule.weekday_fri', 'ja', '金', 'recurring_rule', '曜日:金（ISO 5）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2285, 'recurring_rule.weekday_sat', 'en', 'Sat', 'recurring_rule', 'Weekday: Saturday (ISO 6)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2286, 'recurring_rule.weekday_sat', 'ja', '土', 'recurring_rule', '曜日:土（ISO 6）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2287, 'recurring_rule.weekday_sun', 'en', 'Sun', 'recurring_rule', 'Weekday: Sunday (ISO 7)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2288, 'recurring_rule.weekday_sun', 'ja', '日', 'recurring_rule', '曜日:日（ISO 7）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2289, 'recurring_rule.err_nth_weekday_invalid', 'en', 'Week and weekday must be selected.', 'recurring_rule', 'Validation error: NthWeekday inputs incomplete', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2290, 'recurring_rule.err_nth_weekday_invalid', 'ja', '第何週と曜日を選択してください。', 'recurring_rule', '検証エラー:第N週曜日入力不足', datetime('now'));

-- Shared bounded-field validation message (issue #37 Phase 1 foundation).
-- Placeholders: {field}, {max}, {actual}. Consumers replace before display.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2291, 'validation.max_length', 'en', '{field} must be {max} characters or fewer (currently {actual}).', 'validation', 'Generic message for any text field exceeding its max length', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2292, 'validation.max_length', 'ja', '{field}は{max}文字以内で入力してください（現在{actual}文字）。', 'validation', '文字数上限超過時の汎用メッセージ', datetime('now'));

-- Header-recalc custom modal (replaces native confirm with explicit choice; default = keep current).
-- The legacy `detail_mgmt.header_recalc_confirm` keys (2087/2088) are no longer referenced from code.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2293, 'detail_mgmt.header_recalc_title', 'en', 'Header total mismatch', 'detail_mgmt', 'Title of the header-recalc reconciliation dialog', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2294, 'detail_mgmt.header_recalc_title', 'ja', '合計金額の不一致', 'detail_mgmt', 'ヘッダ再計算ダイアログのタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2295, 'detail_mgmt.header_recalc_body', 'en', 'The header total ({0}) differs from what the details would total ({1}). If you are still adding or editing details, keep the current header total.', 'detail_mgmt', 'Body of the header-recalc reconciliation dialog', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2296, 'detail_mgmt.header_recalc_body', 'ja', 'ヘッダの合計金額（{0}）が明細から計算した値（{1}）と一致しません。明細の追加・編集を続ける場合は、現在の合計を保持してください。', 'detail_mgmt', 'ヘッダ再計算ダイアログの本文', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2297, 'detail_mgmt.header_recalc_keep', 'en', 'Keep current total (recommended)', 'detail_mgmt', 'Primary button: keep current header total', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2298, 'detail_mgmt.header_recalc_keep', 'ja', '現在の合計を保持（推奨）', 'detail_mgmt', '主ボタン:現在のヘッダ合計を保持', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2299, 'detail_mgmt.header_recalc_apply', 'en', 'Overwrite with calculated total', 'detail_mgmt', 'Secondary button: overwrite header with computed total', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2300, 'detail_mgmt.header_recalc_apply', 'ja', '計算した値で上書き', 'detail_mgmt', '副ボタン:計算値でヘッダを上書き', datetime('now'));

-- Issue #50 follow-up: i18n keys for alert→toast migration on
-- account-management / transaction-management / category-management.
-- Code adoption (the actual showToast(i18n.t(...)) swap) is in a
-- separate PR; this batch is the data-side prerequisite.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2301, 'account_mgmt.failed_to_initialize', 'en', 'Failed to initialize', 'account_mgmt', 'Initialization error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2302, 'account_mgmt.failed_to_initialize', 'ja', '初期化に失敗しました', 'account_mgmt', '初期化エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2303, 'account_mgmt.failed_to_load_templates', 'en', 'Failed to load templates', 'account_mgmt', 'Template load error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2304, 'account_mgmt.failed_to_load_templates', 'ja', 'テンプレートの読み込みに失敗しました', 'account_mgmt', 'テンプレート読み込みエラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2305, 'account_mgmt.failed_to_save', 'en', 'Failed to save account', 'account_mgmt', 'Save error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2306, 'account_mgmt.failed_to_save', 'ja', '口座の保存に失敗しました', 'account_mgmt', '保存エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2307, 'account_mgmt.failed_to_delete', 'en', 'Failed to delete account', 'account_mgmt', 'Delete error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2308, 'account_mgmt.failed_to_delete', 'ja', '口座の削除に失敗しました', 'account_mgmt', '削除エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2309, 'account_mgmt.update_success', 'en', 'Account updated successfully', 'account_mgmt', 'Update success message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2310, 'account_mgmt.update_success', 'ja', '口座を更新しました', 'account_mgmt', '更新成功メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2311, 'account_mgmt.add_success', 'en', 'Account added successfully', 'account_mgmt', 'Add success message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2312, 'account_mgmt.add_success', 'ja', '口座を追加しました', 'account_mgmt', '追加成功メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2313, 'account_mgmt.delete_success', 'en', 'Account deleted successfully', 'account_mgmt', 'Delete success message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2314, 'account_mgmt.delete_success', 'ja', '口座を削除しました', 'account_mgmt', '削除成功メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2315, 'transaction_mgmt.failed_to_save', 'en', 'Failed to save transaction', 'transaction_mgmt', 'Save error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2316, 'transaction_mgmt.failed_to_save', 'ja', '入出金の保存に失敗しました', 'transaction_mgmt', '保存エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2317, 'transaction_mgmt.failed_to_load', 'en', 'Failed to load transaction', 'transaction_mgmt', 'Load error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2318, 'transaction_mgmt.failed_to_load', 'ja', '入出金の読み込みに失敗しました', 'transaction_mgmt', '読み込みエラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2319, 'category_mgmt.failed_to_hide', 'en', 'Failed to hide category', 'category_mgmt', 'Hide error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2320, 'category_mgmt.failed_to_hide', 'ja', '費目の非表示化に失敗しました', 'category_mgmt', '非表示化エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2321, 'category_mgmt.failed_to_show', 'en', 'Failed to show category', 'category_mgmt', 'Show error message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2322, 'category_mgmt.failed_to_show', 'ja', '費目の表示化に失敗しました', 'category_mgmt', '表示化エラーメッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2365, 'detail_mgmt.open_product_master', 'en', 'Open in product master ↗', 'detail_mgmt', 'Button: jump to product master to register the typed item as a product', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2366, 'detail_mgmt.open_product_master', 'ja', '商品マスタで登録 ↗', 'detail_mgmt', '入力した品目を商品マスタに登録するためのジャンプボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2367, 'product_mgmt.back_to_detail', 'en', '← Back to detail entry', 'product_mgmt', 'Button: return to the detail entry modal after registering a product', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2368, 'product_mgmt.back_to_detail', 'ja', '← 明細入力に戻る', 'product_mgmt', '商品登録後に明細入力モーダルへ戻るためのボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2369, 'product_mgmt.open_manufacturer_master', 'en', 'Open in manufacturer master ↗', 'product_mgmt', 'Button on the product modal: jump to manufacturer master to register a new manufacturer', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2370, 'product_mgmt.open_manufacturer_master', 'ja', 'メーカーマスタで登録 ↗', 'product_mgmt', '商品モーダルのメーカー欄ジャンプボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2371, 'manufacturer_mgmt.back_to_product', 'en', '← Back to product entry', 'manufacturer_mgmt', 'Button: return to the product master modal after registering a manufacturer', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2372, 'manufacturer_mgmt.back_to_product', 'ja', '← 商品入力に戻る', 'manufacturer_mgmt', 'メーカー登録後に商品マスタモーダルへ戻るためのボタン', datetime('now'));

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2373, 'error.logout_failed', 'en', 'Logout failed', 'error', 'Logout failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2374, 'error.logout_failed', 'ja', 'ログアウトに失敗しました', 'error', 'ログアウト失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2375, 'error.quit_failed', 'en', 'Failed to quit the application', 'error', 'Quit failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2376, 'error.quit_failed', 'ja', 'アプリケーションの終了に失敗しました', 'error', '終了失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2377, 'error.load_accounts_failed', 'en', 'Failed to load accounts', 'error', 'Account load error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2378, 'error.load_accounts_failed', 'ja', '口座の読み込みに失敗しました', 'error', '口座読み込みエラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2379, 'error.load_shops_failed', 'en', 'Failed to load shops', 'error', 'Shop load error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2380, 'error.load_shops_failed', 'ja', '店舗の読み込みに失敗しました', 'error', '店舗読み込みエラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2381, 'shop_mgmt.failed_to_save', 'en', 'Failed to save shop', 'shop_mgmt', 'Save failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2382, 'shop_mgmt.failed_to_save', 'ja', '店舗の保存に失敗しました', 'shop_mgmt', '保存失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2383, 'shop_mgmt.not_found', 'en', 'Shop not found. The list has been reloaded.', 'shop_mgmt', 'Stale edit target message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2384, 'shop_mgmt.not_found', 'ja', '店舗が見つかりません。一覧を再読み込みしました。', 'shop_mgmt', '編集対象消失メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2385, 'manufacturer_mgmt.failed_to_save', 'en', 'Failed to save manufacturer', 'manufacturer_mgmt', 'Save failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2386, 'manufacturer_mgmt.failed_to_save', 'ja', 'メーカーの保存に失敗しました', 'manufacturer_mgmt', '保存失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2387, 'manufacturer_mgmt.not_found', 'en', 'Manufacturer not found. The list has been reloaded.', 'manufacturer_mgmt', 'Stale edit target message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2388, 'manufacturer_mgmt.not_found', 'ja', 'メーカーが見つかりません。一覧を再読み込みしました。', 'manufacturer_mgmt', '編集対象消失メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2389, 'product_mgmt.failed_to_save', 'en', 'Failed to save product', 'product_mgmt', 'Save failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2390, 'product_mgmt.failed_to_save', 'ja', '商品の保存に失敗しました', 'product_mgmt', '保存失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2391, 'product_mgmt.not_found', 'en', 'Product not found. The list has been reloaded.', 'product_mgmt', 'Stale edit target message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2392, 'product_mgmt.not_found', 'ja', '商品が見つかりません。一覧を再読み込みしました。', 'product_mgmt', '編集対象消失メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2393, 'category_mgmt.not_found', 'en', 'Category not found. The tree has been reloaded.', 'category_mgmt', 'Stale edit target message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2394, 'category_mgmt.not_found', 'ja', '費目が見つかりません。ツリーを再読み込みしました。', 'category_mgmt', '編集対象消失メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2395, 'recurring_rule.not_found', 'en', 'Recurring rule not found. The list has been reloaded.', 'recurring_rule', 'Stale delete target message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2396, 'recurring_rule.not_found', 'ja', '繰り返しルールが見つかりません。一覧を再読み込みしました。', 'recurring_rule', '削除対象消失メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2397, 'product_mgmt.manufacturer_not_found', 'en', 'The selected manufacturer could not be found. It may have been removed.', 'product_mgmt', 'Manufacturer ownership check failed', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2398, 'product_mgmt.manufacturer_not_found', 'ja', '選択されたメーカーが見つかりません。削除された可能性があります。', 'product_mgmt', 'メーカー所有権チェック失敗', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2399, 'account_mgmt.not_found', 'en', 'Account not found. The list has been reloaded.', 'account_mgmt', 'Stale edit target message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2400, 'account_mgmt.not_found', 'ja', '口座が見つかりません。一覧を再読み込みしました。', 'account_mgmt', '編集対象消失メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2401, 'account_mgmt.duplicate_error', 'en', 'This account code already exists.', 'account_mgmt', 'Duplicate account code error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2402, 'account_mgmt.duplicate_error', 'ja', 'この口座コードは既に登録されています。', 'account_mgmt', '重複口座コードエラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2403, 'user_mgmt.not_found', 'en', 'User not found. The list has been reloaded.', 'user_mgmt', 'Stale edit target message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2404, 'user_mgmt.not_found', 'ja', 'ユーザーが見つかりません。一覧を再読み込みしました。', 'user_mgmt', '編集対象消失メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2405, 'user_mgmt.duplicate_error', 'en', 'This username is already taken.', 'user_mgmt', 'Duplicate username error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2406, 'user_mgmt.duplicate_error', 'ja', 'このユーザー名は既に使用されています。', 'user_mgmt', '重複ユーザー名エラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2407, 'user_mgmt.admin_protected', 'en', 'The administrator account cannot be removed.', 'user_mgmt', 'Admin protected message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2408, 'user_mgmt.admin_protected', 'ja', '管理者アカウントは削除できません。', 'user_mgmt', '管理者保護メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2409, 'user_mgmt.failed_to_save', 'en', 'Failed to save user', 'user_mgmt', 'Save failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2410, 'user_mgmt.failed_to_save', 'ja', 'ユーザーの保存に失敗しました', 'user_mgmt', '保存失敗メッセージ', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2411, 'category_mgmt.duplicate_error', 'en', 'This category name already exists.', 'category_mgmt', 'Duplicate category name error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2412, 'category_mgmt.duplicate_error', 'ja', 'この費目名は既に存在します。', 'category_mgmt', '重複費目名エラー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2413, 'category_mgmt.failed_to_save', 'en', 'Failed to save category', 'category_mgmt', 'Save failure message', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2414, 'category_mgmt.failed_to_save', 'ja', '費目の保存に失敗しました', 'category_mgmt', '保存失敗メッセージ', datetime('now'));

-- PR2c: P3 #21 — replace hardcoded English strings in transaction /
-- transaction-detail management screens with i18n resources. Every key
-- registered here is the message *prefix* only; when a screen displays
-- "prefix: <backend detail>", the JS concatenates ": " + formatApiError(err)
-- at the call site (matches the existing transaction_mgmt.confirm_error /
-- delete_error / failed_to_load pattern), so keys stay simple and no
-- `{placeholder}` interpolation is needed.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2415, 'transaction_mgmt.load_transactions_failed', 'en', 'Failed to load transactions', 'transaction_mgmt', 'Transaction list load failure prefix (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2416, 'transaction_mgmt.load_transactions_failed', 'ja', '取引一覧の読み込みに失敗しました', 'transaction_mgmt', '取引一覧読み込み失敗プレフィックス (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2417, 'detail_mgmt.error_no_transaction_id', 'en', 'No transaction ID provided', 'detail_mgmt', 'Missing transaction_id query param (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2418, 'detail_mgmt.error_no_transaction_id', 'ja', '取引IDが指定されていません', 'detail_mgmt', 'transaction_id クエリパラメータ欠落 (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2419, 'detail_mgmt.error_initialization_failed', 'en', 'Initialization failed', 'detail_mgmt', 'Outer catch prefix on the detail screen (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2420, 'detail_mgmt.error_initialization_failed', 'ja', '初期化に失敗しました', 'detail_mgmt', '明細画面の外側 catch プレフィックス (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2421, 'detail_mgmt.error_category_not_loaded', 'en', 'Category code not loaded. Please refresh the page.', 'detail_mgmt', 'category1_code missing when opening the modal (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2422, 'detail_mgmt.error_category_not_loaded', 'ja', 'カテゴリコードが読み込まれていません。ページを更新してください。', 'detail_mgmt', 'モーダルを開いた時点で category1_code 未設定 (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2423, 'detail_mgmt.error_load_categories_failed', 'en', 'Failed to load categories', 'detail_mgmt', 'get_category_tree_with_lang failure prefix (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2424, 'detail_mgmt.error_load_categories_failed', 'ja', 'カテゴリの読み込みに失敗しました', 'detail_mgmt', 'get_category_tree_with_lang 失敗プレフィックス (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2425, 'detail_mgmt.error_load_header_failed', 'en', 'Failed to load transaction header', 'detail_mgmt', 'get_transaction_header_with_info failure prefix (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2426, 'detail_mgmt.error_load_header_failed', 'ja', '取引ヘッダーの読み込みに失敗しました', 'detail_mgmt', 'get_transaction_header_with_info 失敗プレフィックス (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2427, 'detail_mgmt.error_load_detail_failed', 'en', 'Failed to load detail', 'detail_mgmt', 'edit/delete detail load failure prefix (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2428, 'detail_mgmt.error_load_detail_failed', 'ja', '明細の読み込みに失敗しました', 'detail_mgmt', '編集/削除時の明細読み込み失敗プレフィックス (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2429, 'detail_mgmt.error_detail_not_found', 'en', 'Detail not found', 'detail_mgmt', 'Stale detail_id passed to edit/delete flow (PR2c)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2430, 'detail_mgmt.error_detail_not_found', 'ja', '明細が見つかりません', 'detail_mgmt', '編集/削除時に detail_id が既に無効 (PR2c)', datetime('now'));

-- PR14 (Fable-5 #21) — auth-specific error resources for the
-- login/setup screens. Previously the frontend concatenated
-- `i18n.t('error.login_failed') + ': ' + error` where `error` was the
-- raw English string from the backend, producing a mixed-language
-- toast. The auth commands now return structured ApiError codes
-- (`auth_invalid_credentials` / `auth_setup_completed`) and the
-- frontend maps them to these keys directly.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2431, 'error.invalid_credentials', 'en', 'Invalid username or password.', 'error', 'Login failed: wrong credentials (PR14)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2432, 'error.invalid_credentials', 'ja', 'ユーザー名またはパスワードが正しくありません。', 'error', 'ログイン失敗: 認証情報不正 (PR14)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2433, 'error.setup_completed', 'en', 'Setup has already been completed.', 'error', 'Registration refused: setup done (PR14)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2434, 'error.setup_completed', 'ja', 'セットアップは既に完了しています。', 'error', '登録拒否: セットアップ済み (PR14)', datetime('now'));

-- ============================================================================
-- Master delete-lock toasts (PR: master-delete-lock)
-- Each master's delete flow now rejects removal when the row is still
-- referenced elsewhere (`ApiError::in_use`). The frontend classifier
-- (`res/js/master-crud.js`) maps `err.code === 'in_use'` to the
-- per-master key so the wording can name the specific reference source
-- (transactions & recurring rules for shops / accounts; products for
-- manufacturers; transaction details for products).
-- ============================================================================
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2435, 'shop_mgmt.delete_in_use', 'en', 'Cannot delete this shop because it is still used by transactions or recurring rules. Disable it instead.', 'shop_mgmt', 'Delete-lock toast when shop is referenced', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2436, 'shop_mgmt.delete_in_use', 'ja', 'この店舗は取引・繰り返し予定で使用中のため削除できません。代わりに無効化してください。', 'shop_mgmt', '削除ロック時のトースト（参照中）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2437, 'manufacturer_mgmt.delete_in_use', 'en', 'Cannot delete this manufacturer because it is still used by products. Disable it instead.', 'manufacturer_mgmt', 'Delete-lock toast when manufacturer is referenced', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2438, 'manufacturer_mgmt.delete_in_use', 'ja', 'このメーカーは商品マスタで使用中のため削除できません。代わりに無効化してください。', 'manufacturer_mgmt', '削除ロック時のトースト（参照中）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2439, 'product_mgmt.delete_in_use', 'en', 'Cannot delete this product because it is still used by transaction details. Disable it instead.', 'product_mgmt', 'Delete-lock toast when product is referenced', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2440, 'product_mgmt.delete_in_use', 'ja', 'この商品は明細で使用中のため削除できません。代わりに無効化してください。', 'product_mgmt', '削除ロック時のトースト（参照中）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2441, 'account_mgmt.delete_in_use', 'en', 'Cannot delete this account because it is still used by transactions or recurring rules. Disable it instead.', 'account_mgmt', 'Delete-lock toast when account is referenced', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2442, 'account_mgmt.delete_in_use', 'ja', 'この口座は取引・繰り返し予定で使用中のため削除できません。代わりに無効化してください。', 'account_mgmt', '削除ロック時のトースト（参照中）', datetime('now'));

-- ============================================================================
-- Password change: current-password prompt + error copy (Fable-5 review #1/#5)
-- The edit modal now asks for the current password before changing it so
-- the backend can re-encrypt every ENCRYPTED_FIELDS row with the old key
-- and commit the new hash + new ciphertext together (change_password_in_tx).
-- ============================================================================
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2443, 'user_mgmt.current_password', 'en', 'Current password:', 'user_mgmt', 'Current-password label on the user edit modal', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2444, 'user_mgmt.current_password', 'ja', '現在のパスワード:', 'user_mgmt', 'ユーザー編集モーダルの現在のパスワードラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2445, 'error.current_password_required', 'en', 'Please enter your current password to change it.', 'error', 'Frontend guard when new password is set but old password is blank', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2446, 'error.current_password_required', 'ja', 'パスワードを変更するには現在のパスワードを入力してください。', 'error', '新パスワード指定時に旧パスワード未入力のガード', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2447, 'error.old_password_incorrect', 'en', 'Current password is incorrect.', 'error', 'Surface for SecurityError::InvalidPassword on password change', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2448, 'error.old_password_incorrect', 'ja', '現在のパスワードが正しくありません。', 'error', 'パスワード変更時の旧パスワード不一致の表示', datetime('now'));

-- ============================================================================
-- TRANSFER from/to validation toast (Fable-5 review #20)
-- The transaction save flow now rejects TRANSFER with the same source
-- and destination account (a self-transfer nets to zero but used to
-- inflate the dashboard balance because ACCOUNT_BALANCES_AS_OF only
-- counted the +TO arm). The frontend catches it first so the user
-- sees a specific toast instead of the raw ApiError message.
-- ============================================================================
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2449, 'transaction_mgmt.transfer_same_account', 'en', 'Transfer source and destination accounts must be different.', 'transaction_mgmt', 'Frontend guard against TRANSFER with FROM == TO', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2450, 'transaction_mgmt.transfer_same_account', 'ja', '振替元口座と振替先口座は別の口座を指定してください。', 'transaction_mgmt', 'TRANSFER で FROM==TO のフロント側ガード', datetime('now'));

-- ============================================================================
-- Tax-included auto-correction notice (Fable-5 review #8)
-- The detail form used to warn "rounding may not match" and still let
-- the user save three inconsistent numbers; it now derives `tax` from
-- the authoritative `round(excluded * rate)` formula and rewrites the
-- tax-included input to `excluded + tax`, so the DB never sees the
-- inconsistent triple. The modal wording changes from "warning" to
-- "auto-adjusted to N". Old keys 1287-1290 stay in the file as a dead
-- fallback (safe: nothing references them any more).
-- ============================================================================
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2451, 'detail_mgmt.rounding_auto_correct_title', 'en', 'Tax-included amount auto-adjusted', 'detail_mgmt', 'Auto-correct notice title (Fable-5 #8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2452, 'detail_mgmt.rounding_auto_correct_title', 'ja', '税込金額を自動調整しました', 'detail_mgmt', '自動調整通知のタイトル (Fable-5 #8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2453, 'detail_mgmt.rounding_auto_correct_message', 'en', 'The typed amount {userInput} cannot be represented exactly under the current rounding setting — adjusted to {calculated} (diff: {diff}).', 'detail_mgmt', 'Auto-correct notice body (Fable-5 #8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2454, 'detail_mgmt.rounding_auto_correct_message', 'ja', '入力された税込金額 {userInput} は現在の丸め設定では整数表現できないため、{calculated} に自動調整しました（差: {diff}）。', 'detail_mgmt', '自動調整通知の本文 (Fable-5 #8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2455, 'aggregation.error_generic', 'en', 'An unexpected error occurred while aggregating.', 'aggregation', 'Generic aggregation error banner shown when the backend error has no recognisable shape (Fable-5 #9)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2456, 'aggregation.error_generic', 'ja', '集計中に予期しないエラーが発生しました。', 'aggregation', '認識できない形状のバックエンドエラーが返った時に集計バナーに出す汎用エラー (Fable-5 #9)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2457, 'common.error_amount_not_integer', 'en', 'Enter a whole number — no decimals, commas, or full-width digits.', 'common', 'Money-field strict integer validation error, shared across detail / transaction / recurring-rule submit paths (Fable-5 #10)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2458, 'common.error_amount_not_integer', 'ja', '整数で入力してください（小数点・カンマ・全角数字は使えません）。', 'common', '明細 / 入出金 / 繰り返し予定の送信経路で共通利用する、金額フィールドの厳密整数バリデーションエラー (Fable-5 #10)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2459, 'error.username_required', 'en', 'Please enter a username.', 'error', 'Registration / setup: blank or whitespace-only username (latent-audit L25)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2460, 'error.username_required', 'ja', 'ユーザー名を入力してください。', 'error', '登録・初回セットアップで空または空白のみのユーザー名 (潜在監査 L25)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2461, 'error.username_duplicate', 'en', 'This username is already taken.', 'error', 'Registration / setup: username already exists (latent-audit L25)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2462, 'error.username_duplicate', 'ja', 'このユーザー名は既に使われています。', 'error', '登録・初回セットアップでユーザー名が重複 (潜在監査 L25)', datetime('now'));
-- Latent-audit M2: category1 of a header with details cannot change.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2463, 'transaction_mgmt.category1_has_details', 'en', 'The category cannot be changed while the transaction has details. Delete the details first.', 'transaction_mgmt', 'Toast when changing the category1 of a header that has details (latent-audit M2)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2464, 'transaction_mgmt.category1_has_details', 'ja', '明細がある取引は大分類を変更できません。明細を削除してから変更してください。', 'transaction_mgmt', '明細があるヘッダーの大分類変更を拒否したときのトースト (潜在監査 M2)', datetime('now'));
-- Latent-audit M10: group of detail-less transactions in category2/3 / product aggregation.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2465, 'aggregation.no_details', 'en', '(No details)', 'aggregation', 'Group of transactions without details in category2/3 and product aggregation (latent-audit M10)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2466, 'aggregation.no_details', 'ja', '（明細なし）', 'aggregation', '中分類・小分類・商品別集計で明細のない取引をまとめるグループ (潜在監査 M10)', datetime('now'));
-- Latent-audit M15 / M18: recurring rule period outside the years with holiday data.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2467, 'recurring_rule.period_out_of_range', 'en', 'The period must be between {start} and {end}.', 'recurring_rule', 'Recurring rule period outside the years with holiday data (latent-audit M15 / M18)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2468, 'recurring_rule.period_out_of_range', 'ja', '期間は {start} 〜 {end} の範囲で指定してください。', 'recurring_rule', '繰り返し予定の期間が祝日データのある年の範囲外 (潜在監査 M15 / M18)', datetime('now'));
-- Latent-audit M14: monthly day-of-month falls back to the month end; explicit end-of-month mode.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2469, 'recurring_rule.monthly_mode_end_of_month', 'en', 'End of month', 'recurring_rule', 'Monthly mode: always the last day of the month (latent-audit M14)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2470, 'recurring_rule.monthly_mode_end_of_month', 'ja', '月末', 'recurring_rule', '月次モード: 常に月末 (潜在監査 M14)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2471, 'recurring_rule.day_of_month_or_end_hint', 'en', 'In a month without that day, the last day of the month is used.', 'recurring_rule', 'Hint under the day-of-month input (latent-audit M14)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2472, 'recurring_rule.day_of_month_or_end_hint', 'ja', 'その日がない月は月末になります。', 'recurring_rule', '日付指定欄の下の説明 (潜在監査 M14)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2473, 'recurring_rule.holiday_shift_too_long', 'en', 'Non-business days continue for more than 14 days in this period, so the holiday shift cannot be calculated. Please review the holiday settings.', 'recurring_rule', 'Recurring rule refused: a holiday shift would move an occurrence more than 14 days', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2474, 'recurring_rule.holiday_shift_too_long', 'ja', '休日が 14 日以上続く期間があるため、休日シフトを計算できません。休日の設定を見直してください。', 'recurring_rule', '繰り返し予定の作成拒否: 休日シフトで発生日が 14 日を超えてずれる', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2475, 'recurring_rule.err_dates_required', 'en', 'Enter both the start date and the end date.', 'recurring_rule', 'Recurring rule submitted with an empty start or end date (latent-scan2 R8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2476, 'recurring_rule.err_dates_required', 'ja', '開始日と終了日を入力してください。', 'recurring_rule', '繰り返し予定の開始日または終了日が未入力 (潜在スキャン2 R8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2477, 'recurring_rule.err_start_after_end', 'en', 'The start date must be on or before the end date.', 'recurring_rule', 'Recurring rule start date after the end date (latent-scan2 R8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2478, 'recurring_rule.err_start_after_end', 'ja', '開始日は終了日以前の日付にしてください。', 'recurring_rule', '繰り返し予定の開始日が終了日より後 (潜在スキャン2 R8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2479, 'recurring_rule.err_anchor_after_end', 'en', 'The anchor date must be on or before the end date.', 'recurring_rule', 'Daily recurring rule anchor date after the end date (latent-scan2 R8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2480, 'recurring_rule.err_anchor_after_end', 'ja', '起点日は終了日以前の日付にしてください。', 'recurring_rule', '日次の繰り返し予定の起点日が終了日より後 (潜在スキャン2 R8)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2481, 'account_mgmt.failed_to_load', 'en', 'Failed to load accounts', 'account_mgmt', 'Account list load error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2482, 'account_mgmt.failed_to_load', 'ja', '口座の読み込みに失敗しました', 'account_mgmt', '口座一覧の読み込みエラー', datetime('now'));
-- Latent-scan2 C2: File menu item on the transaction detail screen (was only in the legacy sql/add_detail_mgmt_i18n.sql).
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2483, 'menu.back_to_transactions', 'en', 'Back to Transactions', 'menu', 'Back to transaction list menu item', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2484, 'menu.back_to_transactions', 'ja', '入出金管理に戻る', 'menu', '入出金管理に戻るメニュー項目', datetime('now'));
-- Latent-scan2 C3: Account Balances column header; dashboard.balance stays the chart's income-minus-expense label (収支).
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2485, 'dashboard.account_balance', 'en', 'Balance', 'dashboard', 'Balance column header', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2486, 'dashboard.account_balance', 'ja', '残高', 'dashboard', '残高カラム見出し', datetime('now'));
-- Latent-scan2 C5: the only general user cannot be deleted (the admin would otherwise land on user setup at every login).
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2487, 'user_mgmt.last_general_user', 'en', 'The last general user cannot be deleted.', 'user_mgmt', 'Last general user delete refused', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2488, 'user_mgmt.last_general_user', 'ja', '最後の一般ユーザーは削除できません。', 'user_mgmt', '最後の一般ユーザー削除拒否', datetime('now'));
-- Latent-scan2 T6: "Manage details" with unsaved header edits saves them first, after this confirm.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2489, 'transaction_mgmt.save_before_details_confirm', 'en', 'The header changes will be saved before moving to Manage Details. Continue?', 'transaction_mgmt', 'Confirm saving header edits before manage details', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2490, 'transaction_mgmt.save_before_details_confirm', 'ja', 'ヘッダーの変更を保存してから明細管理へ移動します。よろしいですか？', 'transaction_mgmt', '明細管理へ移動する前のヘッダー保存確認', datetime('now'));
-- Detail item-name field: short placeholder and full tooltip saying that typing (or focusing) lists registered products.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2491, 'detail_mgmt.item_name_placeholder', 'en', 'Type to search', 'detail_mgmt', 'Short placeholder of the detail item-name field (product suggestions)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2492, 'detail_mgmt.item_name_placeholder', 'ja', '入力で候補を表示', 'detail_mgmt', '明細の品名欄の短いプレースホルダー (商品候補の案内)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2493, 'detail_mgmt.item_name_hint', 'en', 'Type a name, or click the field, to list registered products', 'detail_mgmt', 'Tooltip of the detail item-name field (product suggestions)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2494, 'detail_mgmt.item_name_hint', 'ja', '入力すると(または欄をクリックすると)登録済みの商品が候補に出ます', 'detail_mgmt', '明細の品名欄のツールチップ (商品候補の案内)', datetime('now'));

-- Account a category needs (EXPENSE: From, INCOME: To, TRANSFER: both): inline messages under the empty account field, and the toast for the backend's account_required code.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2495, 'transaction_mgmt.from_account_required', 'en', 'Choose the From account.', 'transaction_mgmt', 'Validation error: From account left Unspecified for an expense or transfer', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2496, 'transaction_mgmt.from_account_required', 'ja', '出金する口座を選択してください。', 'transaction_mgmt', '検証エラー:支出・振替で出金側の口座が未指定', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2497, 'transaction_mgmt.to_account_required', 'en', 'Choose the To account.', 'transaction_mgmt', 'Validation error: To account left Unspecified for an income or transfer', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2498, 'transaction_mgmt.to_account_required', 'ja', '入金する口座を選択してください。', 'transaction_mgmt', '検証エラー:収入・振替で入金側の口座が未指定', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2499, 'transaction_mgmt.account_required', 'en', 'Choose the accounts this category needs.', 'transaction_mgmt', 'Backend account_required error', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2500, 'transaction_mgmt.account_required', 'ja', 'この費目に必要な口座を選択してください。', 'transaction_mgmt', 'バックエンドの account_required エラー', datetime('now'));

-- Transaction list: a row whose category needs an account left Unspecified (saved before the account check) — the label on the missing side and the hint under the accounts.
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2501, 'transaction_mgmt.account_missing_label', 'en', 'No account', 'transaction_mgmt', 'List label for a needed account left Unspecified', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2502, 'transaction_mgmt.account_missing_label', 'ja', '口座未指定', 'transaction_mgmt', '一覧: 必要な口座が未指定', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2503, 'transaction_mgmt.account_missing_hint', 'en', 'Not in any account balance. Choose the account with Edit.', 'transaction_mgmt', 'List hint under a row with a needed account left Unspecified', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2504, 'transaction_mgmt.account_missing_hint', 'ja', '口座別残高に反映されていません。編集から口座を指定してください。', 'transaction_mgmt', '一覧: 必要な口座が未指定の行の補足', datetime('now'));

-- Recurring rules list: cycle labels for weekly / yearly rules (latent-audit L16; the window cannot create them yet, the backend accepts them)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2505, 'recurring_rule.cycle_weekly', 'en', 'Weekly', 'recurring_rule', 'Cycle kind: every N weeks', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2506, 'recurring_rule.cycle_weekly', 'ja', '週次', 'recurring_rule', 'サイクル種別:n週毎', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2507, 'recurring_rule.cycle_yearly', 'en', 'Yearly', 'recurring_rule', 'Cycle kind: every N years', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2508, 'recurring_rule.cycle_yearly', 'ja', '年次', 'recurring_rule', 'サイクル種別:n年毎', datetime('now'));
-- User management: the administrator sets a new password for a general user who forgot theirs (latent-audit L23)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2509, 'user_mgmt.reset_password_hint', 'en', 'To set a new password for a user who forgot theirs, enter it below. Leave it blank to keep the current password.', 'user_mgmt', 'Note above the password fields when the administrator edits another user', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2510, 'user_mgmt.reset_password_hint', 'ja', 'パスワードを忘れたユーザーには、下に新しいパスワードを入力して設定できます。空欄のままなら変更しません。', 'user_mgmt', '管理者が他のユーザーを編集するときのパスワード欄の案内', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2511, 'user_mgmt.reset_password_encrypted_data', 'en', 'This user has encrypted data, so a new password cannot be set here. The data could only be read with the old password.', 'user_mgmt', 'Password reset refused because the user has encrypted data', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2512, 'user_mgmt.reset_password_encrypted_data', 'ja', 'このユーザーには暗号化されたデータがあるため、ここでは新しいパスワードを設定できません。そのデータは元のパスワードでしか読めません。', 'user_mgmt', '暗号化データがあるためパスワード再設定を断ったときのメッセージ', datetime('now'));
-- Shop management: return to the transaction window from the side trip
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2513, 'shop_mgmt.back_to_transaction', 'en', '← Back to transaction entry', 'shop_mgmt', 'Button: return to the transaction window from the shop master side trip', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2514, 'shop_mgmt.back_to_transaction', 'ja', '← 入出金入力に戻る', 'shop_mgmt', '店舗マスタへの寄り道から入出金ウィンドウへ戻るボタン', datetime('now'));
-- Native number-field validation bubbles (min / max / step / unreadable number) shown in the UI language
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2515, 'validation.number', 'en', 'Please enter a number.', 'validation', 'Number field: the input cannot be read as a number (native badInput)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2516, 'validation.number', 'ja', '数値を入力してください。', 'validation', '数値欄に数値として読めない値が入っている（ブラウザ標準の badInput）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2517, 'validation.min_value', 'en', 'Please enter a value of {min} or more.', 'validation', 'Number field: value below the min attribute (native rangeUnderflow)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2518, 'validation.min_value', 'ja', '{min} 以上の値を入力してください。', 'validation', '数値欄の値が min 未満（ブラウザ標準の rangeUnderflow）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2519, 'validation.max_value', 'en', 'Please enter a value of {max} or less.', 'validation', 'Number field: value above the max attribute (native rangeOverflow)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2520, 'validation.max_value', 'ja', '{max} 以下の値を入力してください。', 'validation', '数値欄の値が max 超過（ブラウザ標準の rangeOverflow）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2521, 'validation.integer', 'en', 'Please enter a whole number.', 'validation', 'Number field: value is not a whole number (native stepMismatch)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2522, 'validation.integer', 'ja', '整数で入力してください。', 'validation', '数値欄の値が整数でない（ブラウザ標準の stepMismatch）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2523, 'validation.date_incomplete', 'en', 'Please enter the full date.', 'validation', 'Date field: only some parts of the date are filled in (native badInput)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2524, 'validation.date_incomplete', 'ja', '日付をすべて入力してください。', 'validation', '日付欄の一部だけが入力されている（ブラウザ標準の badInput）', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2525, 'validation.datetime_incomplete', 'en', 'Please enter the full date and time.', 'validation', 'Date-time field: only some parts are filled in (native badInput)', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2526, 'validation.datetime_incomplete', 'ja', '日付と時刻をすべて入力してください。', 'validation', '日時欄の一部だけが入力されている（ブラウザ標準の badInput）', datetime('now'));
-- Transaction cancellation (a whole expense + the refund the app creates for it)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2527, 'transaction_mgmt.cancel_register_btn', 'en', 'Register Cancellation', 'transaction_mgmt', 'Button in the edit window: cancel this expense as a whole', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2528, 'transaction_mgmt.cancel_register_btn', 'ja', '取引のキャンセルを登録', 'transaction_mgmt', '編集ウィンドウのボタン：この支出を取引全体でキャンセルする', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2529, 'transaction_mgmt.cancel_dialog_title', 'en', 'Cancel This Transaction', 'transaction_mgmt', 'Title of the cancellation dialog', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2530, 'transaction_mgmt.cancel_dialog_title', 'ja', '取引のキャンセル', 'transaction_mgmt', 'キャンセル登録ダイアログの見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2531, 'transaction_mgmt.cancel_dialog_desc', 'en', 'This cancels the whole expense and registers a refund of the same amount into the account it was paid from. The expense and the refund are both left out of the totals, and they cancel each other out in the account balance. Partial refunds are not supported.', 'transaction_mgmt', 'Explanation in the cancellation dialog', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2532, 'transaction_mgmt.cancel_dialog_desc', 'ja', 'この支出を取引全体でキャンセルし、同じ金額の返金（入金）を支払元の口座に登録します。支出と返金の2件は集計から外れ、口座残高では相殺されます。一部だけの返金には対応していません。', 'transaction_mgmt', 'キャンセル登録ダイアログの説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2533, 'transaction_mgmt.cancel_refund_date', 'en', 'Refund Date:', 'transaction_mgmt', 'Label of the refund date field', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2534, 'transaction_mgmt.cancel_refund_date', 'ja', '返金日時:', 'transaction_mgmt', '返金日時欄のラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2535, 'transaction_mgmt.cancel_confirm_btn', 'en', 'Register', 'transaction_mgmt', 'Button that registers the cancellation', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2536, 'transaction_mgmt.cancel_confirm_btn', 'ja', '登録する', 'transaction_mgmt', 'キャンセルを登録するボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2537, 'transaction_mgmt.cancel_dialog_close', 'en', 'Close', 'transaction_mgmt', 'Button that closes the cancellation dialog without registering', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2538, 'transaction_mgmt.cancel_dialog_close', 'ja', '閉じる', 'transaction_mgmt', '登録せずにキャンセル登録ダイアログを閉じるボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2539, 'transaction_mgmt.cancel_success', 'en', 'The cancellation was registered.', 'transaction_mgmt', 'Toast after a cancellation is registered', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2540, 'transaction_mgmt.cancel_success', 'ja', '取引のキャンセルを登録しました。', 'transaction_mgmt', 'キャンセル登録後のトースト', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2541, 'transaction_mgmt.cancel_failed', 'en', 'Failed to register the cancellation', 'transaction_mgmt', 'Prefix of the error toast when the cancellation fails', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2542, 'transaction_mgmt.cancel_failed', 'ja', 'キャンセルの登録に失敗しました', 'transaction_mgmt', 'キャンセル登録失敗時のトーストの前半', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2543, 'transaction_mgmt.cancelled_label', 'en', 'Cancelled', 'transaction_mgmt', 'Badge on a cancelled expense in the list', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2544, 'transaction_mgmt.cancelled_label', 'ja', 'キャンセル済', 'transaction_mgmt', '一覧でキャンセル済みの支出に付ける印', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2545, 'transaction_mgmt.refund_label', 'en', 'Refund', 'transaction_mgmt', 'Badge on the refund of a cancelled expense in the list', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2546, 'transaction_mgmt.refund_label', 'ja', 'キャンセル返金', 'transaction_mgmt', '一覧でキャンセル返金の入金に付ける印', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2547, 'transaction_mgmt.cancelled_status', 'en', 'This expense is cancelled (refund date: {date}). Its amount, category and account cannot be changed. To undo the cancellation, delete the refund.', 'transaction_mgmt', 'Note in the edit window of a cancelled expense', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2548, 'transaction_mgmt.cancelled_status', 'ja', 'この支出はキャンセル済みです（返金日時: {date}）。金額・種別・口座は変更できません。キャンセルを取り消すには、返金の取引を削除してください。', 'transaction_mgmt', 'キャンセル済みの支出の編集ウィンドウに出す説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2549, 'transaction_mgmt.refund_status', 'en', 'This income is the refund of the expense on {date}. Its amount, category and account cannot be changed. Deleting it undoes the cancellation.', 'transaction_mgmt', 'Note in the edit window of a refund', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2550, 'transaction_mgmt.refund_status', 'ja', 'この入金は {date} の支出のキャンセル返金です。金額・種別・口座は変更できません。この返金を削除すると、キャンセルが取り消されます。', 'transaction_mgmt', 'キャンセル返金の編集ウィンドウに出す説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2551, 'transaction_mgmt.cancellation_not_allowed', 'en', 'Only an actual (not scheduled) expense that is not cancelled yet can be cancelled.', 'transaction_mgmt', 'Error: the transaction cannot be cancelled', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2552, 'transaction_mgmt.cancellation_not_allowed', 'ja', 'キャンセルできるのは、予定ではない支出で、まだキャンセルしていないものだけです。', 'transaction_mgmt', 'エラー：この取引はキャンセルできない', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2553, 'transaction_mgmt.cancellation_date_before_expense', 'en', 'The refund date cannot be before the date of the expense.', 'transaction_mgmt', 'Error: the refund date is before the expense', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2554, 'transaction_mgmt.cancellation_date_before_expense', 'ja', '返金日時は、支出の日時より前にはできません。', 'transaction_mgmt', 'エラー：返金日時が支出より前', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2555, 'transaction_mgmt.cancellation_locked', 'en', 'A cancelled expense and its refund cannot have their amount, category, account or scheduled setting changed, and the refund cannot be dated before the expense.', 'transaction_mgmt', 'Error: an edit would change a cancelled pair', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2556, 'transaction_mgmt.cancellation_locked', 'ja', 'キャンセル済みの支出とその返金は、金額・種別・口座・予定の設定を変更できません。返金日時を支出より前にすることもできません。', 'transaction_mgmt', 'エラー：キャンセル済みの組を崩す編集', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2557, 'transaction_mgmt.delete_cancelled_confirm', 'en', 'Deleting this cancelled expense also deletes its refund. Are you sure?', 'transaction_mgmt', 'Delete confirmation for a cancelled expense', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2558, 'transaction_mgmt.delete_cancelled_confirm', 'ja', 'このキャンセル済みの支出を削除すると、その返金の取引も一緒に削除されます。よろしいですか？', 'transaction_mgmt', 'キャンセル済みの支出の削除確認', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2559, 'transaction_mgmt.delete_refund_confirm', 'en', 'Deleting this refund undoes the cancellation, and the expense is counted in the totals again. Are you sure?', 'transaction_mgmt', 'Delete confirmation for a refund', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2560, 'transaction_mgmt.delete_refund_confirm', 'ja', 'この返金を削除すると、元の支出のキャンセルが取り消され、支出が再び集計に含まれます。よろしいですか？', 'transaction_mgmt', 'キャンセル返金の削除確認', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2561, 'transaction_mgmt.cancel_save_first', 'en', 'Save or undo your changes before registering the cancellation.', 'transaction_mgmt', 'Error: the edit window has unsaved changes', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2562, 'transaction_mgmt.cancel_save_first', 'ja', 'キャンセルを登録する前に、変更を保存するか元に戻してください。', 'transaction_mgmt', 'エラー：編集ウィンドウに未保存の変更がある', datetime('now'));
-- Transaction list description (first detail's item name)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2563, 'transaction_mgmt.summary_label', 'en', 'Description', 'transaction_mgmt', 'List column: item name of the first detail', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2564, 'transaction_mgmt.summary_label', 'ja', '摘要', 'transaction_mgmt', '一覧の列：先頭の明細の品名', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2565, 'transaction_mgmt.summary_etc', 'en', 'etc.', 'transaction_mgmt', 'After the description when the transaction has more than one detail', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2566, 'transaction_mgmt.summary_etc', 'ja', 'etc.', 'transaction_mgmt', '明細が複数あるとき摘要の後ろに付ける', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2567, 'detail_mgmt.back_to_list', 'en', '← Back to transaction list', 'detail_mgmt', 'Detail screen button that returns to the transaction list', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2568, 'detail_mgmt.back_to_list', 'ja', '← 入出金一覧に戻る', 'detail_mgmt', '入出金一覧に戻る明細画面のボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2569, 'recovery.code_title', 'en', 'Write down your recovery code', 'recovery', 'Title of the panel that shows the administrator recovery code once', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2570, 'recovery.code_title', 'ja', '復旧コードを書き留めてください', 'recovery', '管理者の復旧コードを1回だけ表示する画面のタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2571, 'recovery.code_description', 'en', 'If you forget the administrator password, this code is the only way to set a new one. It is shown only now. Keep it on paper, away from this computer.', 'recovery', 'Why the recovery code must be written down', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2572, 'recovery.code_description', 'ja', '管理者のパスワードを忘れたとき、新しいパスワードを設定できるのはこのコードだけです。表示されるのは今だけです。紙に書いて、このパソコンとは別の場所に保管してください。', 'recovery', '復旧コードを書き留める理由', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2573, 'recovery.code_done', 'en', 'I have written it down', 'recovery', 'Button that closes the recovery code panel', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2574, 'recovery.code_done', 'ja', '書き留めました', 'recovery', '復旧コードの画面を閉じるボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2575, 'recovery.forgot_link', 'en', 'Forgot the administrator password?', 'recovery', 'Login screen link to the administrator password reset', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2576, 'recovery.forgot_link', 'ja', '管理者のパスワードを忘れた場合', 'recovery', 'ログイン画面から管理者パスワードの再設定へのリンク', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2577, 'recovery.title', 'en', 'Reset Administrator Password', 'recovery', 'Title of the administrator password reset form', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2578, 'recovery.title', 'ja', '管理者パスワードの再設定', 'recovery', '管理者パスワード再設定フォームのタイトル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2579, 'recovery.username', 'en', 'Administrator name:', 'recovery', 'Administrator name label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2580, 'recovery.username', 'ja', '管理者のユーザー名:', 'recovery', '管理者のユーザー名ラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2581, 'recovery.code_label', 'en', 'Recovery code:', 'recovery', 'Recovery code label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2582, 'recovery.code_label', 'ja', '復旧コード:', 'recovery', '復旧コードのラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2583, 'recovery.new_password', 'en', 'New password (minimum 16 characters):', 'recovery', 'New password label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2584, 'recovery.new_password', 'ja', '新しいパスワード (最低16文字):', 'recovery', '新しいパスワードのラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2585, 'recovery.new_password_confirm', 'en', 'New password (Confirm):', 'recovery', 'New password confirmation label', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2586, 'recovery.new_password_confirm', 'ja', '新しいパスワード (確認):', 'recovery', '新しいパスワード確認のラベル', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2587, 'recovery.submit', 'en', 'Set New Password', 'recovery', 'Submit button of the administrator password reset', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2588, 'recovery.submit', 'ja', '新しいパスワードを設定', 'recovery', '管理者パスワード再設定の送信ボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2589, 'recovery.back', 'en', 'Back to login', 'recovery', 'Button back to the login form', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2590, 'recovery.back', 'ja', 'ログインに戻る', 'recovery', 'ログイン画面に戻るボタン', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2591, 'recovery.success', 'en', 'The password was set. Please log in with the new password.', 'recovery', 'Administrator password reset succeeded', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2592, 'recovery.success', 'ja', 'パスワードを設定しました。新しいパスワードでログインしてください。', 'recovery', '管理者パスワードの再設定に成功', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2593, 'recovery.invalid', 'en', 'The name or recovery code is not correct.', 'recovery', 'Wrong administrator name or recovery code', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2594, 'recovery.invalid', 'ja', 'ユーザー名または復旧コードが正しくありません。', 'recovery', '管理者名または復旧コードの誤り', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2595, 'recovery.code_required', 'en', 'Please enter the recovery code.', 'recovery', 'Recovery code is empty', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2596, 'recovery.code_required', 'ja', '復旧コードを入力してください。', 'recovery', '復旧コードが空', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2597, 'login.password_reset_notice', 'en', 'The administrator reset your password on {date}. Please set a new password of your own in User Management.', 'login', 'Shown at login until the user replaces a password the administrator set', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2598, 'login.password_reset_notice', 'ja', '管理者があなたのパスワードを再設定しました（{date}）。ユーザー管理から自分の新しいパスワードに変更してください。', 'login', '管理者が再設定したパスワードを本人が変えるまでログイン時に表示', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2599, 'recovery.failed', 'en', 'The password could not be set', 'recovery', 'Administrator password reset failed for another reason', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2600, 'recovery.failed', 'ja', 'パスワードを設定できませんでした', 'recovery', '管理者パスワードの再設定がほかの理由で失敗', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2601, 'user_mgmt.reset_log_title', 'en', 'Password Reset Record', 'user_mgmt', 'Title of the password reset record section', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2602, 'user_mgmt.reset_log_title', 'ja', 'パスワード再設定の記録', 'user_mgmt', 'パスワード再設定の記録の見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2603, 'user_mgmt.reset_log_description', 'en', 'Each time the administrator set a new password for someone. This record cannot be changed or deleted.', 'user_mgmt', 'Explains the password reset record', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2604, 'user_mgmt.reset_log_description', 'ja', '管理者がほかの人に新しいパスワードを設定した記録です。この記録は変更も削除もできません。', 'user_mgmt', 'パスワード再設定の記録の説明', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2605, 'user_mgmt.reset_log_date', 'en', 'Date', 'user_mgmt', 'Reset record column: when', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2606, 'user_mgmt.reset_log_date', 'ja', '日時', 'user_mgmt', '再設定の記録の列：日時', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2607, 'user_mgmt.reset_log_admin', 'en', 'Administrator', 'user_mgmt', 'Reset record column: who reset', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2608, 'user_mgmt.reset_log_admin', 'ja', '管理者', 'user_mgmt', '再設定の記録の列：再設定した管理者', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2609, 'user_mgmt.reset_log_target', 'en', 'User', 'user_mgmt', 'Reset record column: whose password', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2610, 'user_mgmt.reset_log_target', 'ja', 'ユーザー', 'user_mgmt', '再設定の記録の列：対象のユーザー', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2611, 'user_mgmt.reset_log_empty', 'en', 'No password has been reset.', 'user_mgmt', 'Reset record is empty', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2612, 'user_mgmt.reset_log_empty', 'ja', 'パスワードの再設定はまだありません。', 'user_mgmt', '再設定の記録が空', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2613, 'error.admin_login_required', 'en', 'The administrator needs to log in first. After updating the app, your data becomes available once the administrator has logged in.', 'error', 'Upgrade: a general user logged in before the administrator', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2614, 'error.admin_login_required', 'ja', '先に管理者がログインする必要があります。アプリの更新後は、管理者が一度ログインするとログインできるようになります。', 'error', '更新後、管理者より先に一般ユーザーがログインした', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2615, 'error.common_database_missing', 'en', 'The common file (KakeiBonCommon.sqlite3) is missing although users'' data files exist. Restore the .kakeibon folder from a backup.', 'error', 'Setup refused: user data files exist but the common database is missing', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2616, 'error.common_database_missing', 'ja', 'ユーザーのデータファイルはありますが、共通ファイル（KakeiBonCommon.sqlite3）がありません。バックアップから .kakeibon フォルダを戻してください。', 'error', '初期設定を断った: ユーザーのデータファイルはあるが共通ファイルがない', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2617, 'admin.common_database_missing_title', 'en', 'The common file is missing', 'admin', 'Title shown instead of first-run setup when the common database is missing', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2618, 'admin.common_database_missing_title', 'ja', '共通ファイルが見つかりません', 'admin', '共通ファイルがないとき、初期設定の代わりに出す見出し', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2619, 'admin.common_database_missing_message', 'en', 'The .kakeibon folder has users'' data files (the users folder) but not the common file KakeiBonCommon.sqlite3, which holds the users and their keys. Without it the data cannot be opened. Quit the app and restore the whole .kakeibon folder from a backup. To start over instead, move the users folder somewhere else and restart the app.', 'admin', 'Explains how to recover when the common database is missing', datetime('now'));
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES (2620, 'admin.common_database_missing_message', 'ja', '.kakeibon フォルダに、ユーザーのデータファイル（users フォルダ）はありますが、ユーザーと鍵を記録している共通ファイル KakeiBonCommon.sqlite3 がありません。このままではデータを開けません。アプリを終了して、バックアップから .kakeibon フォルダを丸ごと戻してください。最初からやり直す場合は、users フォルダを別の場所に移してから、アプリを再起動してください。', 'admin', '共通ファイルがないときの戻し方の説明', datetime('now'));
