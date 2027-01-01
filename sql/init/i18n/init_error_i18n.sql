-- Translation resources for error
-- Auto-generated from database
-- Category: error

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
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
(657, 'error.load_users_failed', 'en', 'Failed to load users', 'error', 'Load users error', datetime('now')),
(658, 'error.load_users_failed', 'ja', 'ユーザーの読み込みに失敗しました', 'error', 'ユーザー読み込みエラー', datetime('now')),
(659, 'error.save_user_failed', 'en', 'Failed to save user', 'error', 'Save user error', datetime('now')),
(660, 'error.save_user_failed', 'ja', 'ユーザーの保存に失敗しました', 'error', 'ユーザー保存エラー', datetime('now')),
(661, 'error.delete_user_failed', 'en', 'Failed to delete user', 'error', 'Delete user error', datetime('now')),
(662, 'error.delete_user_failed', 'ja', 'ユーザーの削除に失敗しました', 'error', 'ユーザー削除エラー', datetime('now')),
(701, 'error.category_name_required', 'en', 'Please enter at least one name (Japanese or English)', 'error', 'Category name required error', datetime('now')),
(702, 'error.category_name_required', 'ja', '名前を少なくとも1つ入力してください（日本語または英語）', 'error', '費目名必須エラー', datetime('now')),
(703, 'error.category_save_failed', 'en', 'Failed to save', 'error', 'Category save error', datetime('now')),
(704, 'error.category_save_failed', 'ja', '保存に失敗しました', 'error', '費目保存エラー', datetime('now')),
(705, 'error.category_move_failed', 'en', 'Failed to move category', 'error', 'Category move error', datetime('now')),
(706, 'error.category_move_failed', 'ja', '費目の移動に失敗しました', 'error', '費目移動エラー', datetime('now')),
(707, 'error.category_load_failed', 'en', 'Failed to load categories', 'error', 'Category load error', datetime('now')),
(708, 'error.category_load_failed', 'ja', '費目の読み込みに失敗しました', 'error', '費目読み込みエラー', datetime('now')),
(709, 'error.language_change_failed', 'en', 'Failed to change language', 'error', 'Language change error', datetime('now')),
(710, 'error.language_change_failed', 'ja', '言語の変更に失敗しました', 'error', '言語変更エラー', datetime('now')),
(711, 'error.font_size_change_failed', 'en', 'Failed to change font size', 'error', 'Font size change error', datetime('now')),
(712, 'error.font_size_change_failed', 'ja', 'フォントサイズの変更に失敗しました', 'error', 'フォントサイズ変更エラー', datetime('now')),
(713, 'error.font_size_apply_failed', 'en', 'Failed to apply font size', 'error', 'Font size apply error', datetime('now')),
(714, 'error.font_size_apply_failed', 'ja', 'フォントサイズの適用に失敗しました', 'error', 'フォントサイズ適用エラー', datetime('now')),
(719, 'error.category_duplicate_name', 'en', 'Category name "{0}" already exists', 'error', 'Duplicate category name error', datetime('now')),
(720, 'error.category_duplicate_name', 'ja', '費目名「{0}」は既に存在します', 'error', '重複費目名エラー', datetime('now')),
(2373, 'error.logout_failed', 'en', 'Logout failed', 'error', 'Logout failure message', datetime('now')),
(2374, 'error.logout_failed', 'ja', 'ログアウトに失敗しました', 'error', 'ログアウト失敗メッセージ', datetime('now')),
(2375, 'error.quit_failed', 'en', 'Failed to quit the application', 'error', 'Quit failure message', datetime('now')),
(2376, 'error.quit_failed', 'ja', 'アプリケーションの終了に失敗しました', 'error', '終了失敗メッセージ', datetime('now')),
(2377, 'error.load_accounts_failed', 'en', 'Failed to load accounts', 'error', 'Account load error', datetime('now')),
(2378, 'error.load_accounts_failed', 'ja', '口座の読み込みに失敗しました', 'error', '口座読み込みエラー', datetime('now')),
(2379, 'error.load_shops_failed', 'en', 'Failed to load shops', 'error', 'Shop load error', datetime('now')),
(2380, 'error.load_shops_failed', 'ja', '店舗の読み込みに失敗しました', 'error', '店舗読み込みエラー', datetime('now'));

-- Password-change errors (Fable-5 review #1/#5).
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2445, 'error.current_password_required', 'en', 'Please enter your current password to change it.', 'error', 'Frontend guard when new password is set but old password is blank', datetime('now')),
(2446, 'error.current_password_required', 'ja', 'パスワードを変更するには現在のパスワードを入力してください。', 'error', '新パスワード指定時に旧パスワード未入力のガード', datetime('now')),
(2447, 'error.old_password_incorrect', 'en', 'Current password is incorrect.', 'error', 'Surface for SecurityError::InvalidPassword on password change', datetime('now')),
(2448, 'error.old_password_incorrect', 'ja', '現在のパスワードが正しくありません。', 'error', 'パスワード変更時の旧パスワード不一致の表示', datetime('now'));

-- Latent-audit L25: registration / setup username errors
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2459, 'error.username_required', 'en', 'Please enter a username.', 'error', 'Registration / setup: blank or whitespace-only username (latent-audit L25)', datetime('now')),
(2460, 'error.username_required', 'ja', 'ユーザー名を入力してください。', 'error', '登録・初回セットアップで空または空白のみのユーザー名 (潜在監査 L25)', datetime('now')),
(2461, 'error.username_duplicate', 'en', 'This username is already taken.', 'error', 'Registration / setup: username already exists (latent-audit L25)', datetime('now')),
(2462, 'error.username_duplicate', 'ja', 'このユーザー名は既に使われています。', 'error', '登録・初回セットアップでユーザー名が重複 (潜在監査 L25)', datetime('now')),
(2613, 'error.admin_login_required', 'en', 'The administrator needs to log in first. After updating the app, your data becomes available once the administrator has logged in.', 'error', 'Upgrade: a general user logged in before the administrator', datetime('now')),
(2614, 'error.admin_login_required', 'ja', '先に管理者がログインする必要があります。アプリの更新後は、管理者が一度ログインするとログインできるようになります。', 'error', '更新後、管理者より先に一般ユーザーがログインした', datetime('now'));

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES
(2615, 'error.common_database_missing', 'en', 'The common file (KakeiBonCommon.sqlite3) is missing although users'' data files exist. Restore the .kakeibon folder from a backup.', 'error', 'Setup refused: user data files exist but the common database is missing', datetime('now')),
(2616, 'error.common_database_missing', 'ja', 'ユーザーのデータファイルはありますが、共通ファイル（KakeiBonCommon.sqlite3）がありません。バックアップから .kakeibon フォルダを戻してください。', 'error', '初期設定を断った: ユーザーのデータファイルはあるが共通ファイルがない', datetime('now'));
