-- Translation resources for admin
-- Auto-generated from database
-- Category: admin

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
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
(112, 'admin.registration_success', 'ja', '管理者の登録に成功しました！ログインしてください。', 'admin', '登録成功メッセージ', datetime('now'));

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT) VALUES
(2617, 'admin.common_database_missing_title', 'en', 'The common file is missing', 'admin', 'Title shown instead of first-run setup when the common database is missing', datetime('now')),
(2618, 'admin.common_database_missing_title', 'ja', '共通ファイルが見つかりません', 'admin', '共通ファイルがないとき、初期設定の代わりに出す見出し', datetime('now')),
(2619, 'admin.common_database_missing_message', 'en', 'The .kakeibon folder has users'' data files (the users folder) but not the common file KakeiBonCommon.sqlite3, which holds the users and their keys. Without it the data cannot be opened. Quit the app and restore the whole .kakeibon folder from a backup. To start over instead, move the users folder somewhere else and restart the app.', 'admin', 'Explains how to recover when the common database is missing', datetime('now')),
(2620, 'admin.common_database_missing_message', 'ja', '.kakeibon フォルダに、ユーザーのデータファイル（users フォルダ）はありますが、ユーザーと鍵を記録している共通ファイル KakeiBonCommon.sqlite3 がありません。このままではデータを開けません。アプリを終了して、バックアップから .kakeibon フォルダを丸ごと戻してください。最初からやり直す場合は、users フォルダを別の場所に移してから、アプリを再起動してください。', 'admin', '共通ファイルがないときの戻し方の説明', datetime('now'));
