-- Translation resources for login
-- Auto-generated from database
-- Category: login

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(301, 'login.title', 'en', 'Login', 'login', 'Login page title', datetime('now')),
(302, 'login.title', 'ja', 'ログイン', 'login', 'ログインページタイトル', datetime('now')),
(303, 'login.username', 'en', 'Username:', 'login', 'Username label', datetime('now')),
(304, 'login.username', 'ja', 'ユーザー名:', 'login', 'ユーザー名ラベル', datetime('now')),
(305, 'login.password', 'en', 'Password:', 'login', 'Password label', datetime('now')),
(306, 'login.password', 'ja', 'パスワード:', 'login', 'パスワードラベル', datetime('now')),
(307, 'login.button', 'en', 'Login', 'login', 'Login button text', datetime('now')),
(308, 'login.button', 'ja', 'ログイン', 'login', 'ログインボタンテキスト', datetime('now')),
(309, 'login.success', 'en', 'Login successful!', 'login', 'Login success message', datetime('now')),
(310, 'login.success', 'ja', 'ログインに成功しました！', 'login', 'ログイン成功メッセージ', datetime('now'));

-- Administrator recovery code and password reset notice
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2569, 'recovery.code_title', 'en', 'Write down your recovery code', 'recovery', 'Title of the panel that shows the administrator recovery code once', datetime('now')),
(2570, 'recovery.code_title', 'ja', '復旧コードを書き留めてください', 'recovery', '管理者の復旧コードを1回だけ表示する画面のタイトル', datetime('now')),
(2571, 'recovery.code_description', 'en', 'If you forget the administrator password, this code is the only way to set a new one. It is shown only now. Keep it on paper, away from this computer.', 'recovery', 'Why the recovery code must be written down', datetime('now')),
(2572, 'recovery.code_description', 'ja', '管理者のパスワードを忘れたとき、新しいパスワードを設定できるのはこのコードだけです。表示されるのは今だけです。紙に書いて、このパソコンとは別の場所に保管してください。', 'recovery', '復旧コードを書き留める理由', datetime('now')),
(2573, 'recovery.code_done', 'en', 'I have written it down', 'recovery', 'Button that closes the recovery code panel', datetime('now')),
(2574, 'recovery.code_done', 'ja', '書き留めました', 'recovery', '復旧コードの画面を閉じるボタン', datetime('now')),
(2575, 'recovery.forgot_link', 'en', 'Forgot the administrator password?', 'recovery', 'Login screen link to the administrator password reset', datetime('now')),
(2576, 'recovery.forgot_link', 'ja', '管理者のパスワードを忘れた場合', 'recovery', 'ログイン画面から管理者パスワードの再設定へのリンク', datetime('now')),
(2577, 'recovery.title', 'en', 'Reset Administrator Password', 'recovery', 'Title of the administrator password reset form', datetime('now')),
(2578, 'recovery.title', 'ja', '管理者パスワードの再設定', 'recovery', '管理者パスワード再設定フォームのタイトル', datetime('now')),
(2579, 'recovery.username', 'en', 'Administrator name:', 'recovery', 'Administrator name label', datetime('now')),
(2580, 'recovery.username', 'ja', '管理者のユーザー名:', 'recovery', '管理者のユーザー名ラベル', datetime('now')),
(2581, 'recovery.code_label', 'en', 'Recovery code:', 'recovery', 'Recovery code label', datetime('now')),
(2582, 'recovery.code_label', 'ja', '復旧コード:', 'recovery', '復旧コードのラベル', datetime('now')),
(2583, 'recovery.new_password', 'en', 'New password (minimum 16 characters):', 'recovery', 'New password label', datetime('now')),
(2584, 'recovery.new_password', 'ja', '新しいパスワード (最低16文字):', 'recovery', '新しいパスワードのラベル', datetime('now')),
(2585, 'recovery.new_password_confirm', 'en', 'New password (Confirm):', 'recovery', 'New password confirmation label', datetime('now')),
(2586, 'recovery.new_password_confirm', 'ja', '新しいパスワード (確認):', 'recovery', '新しいパスワード確認のラベル', datetime('now')),
(2587, 'recovery.submit', 'en', 'Set New Password', 'recovery', 'Submit button of the administrator password reset', datetime('now')),
(2588, 'recovery.submit', 'ja', '新しいパスワードを設定', 'recovery', '管理者パスワード再設定の送信ボタン', datetime('now')),
(2589, 'recovery.back', 'en', 'Back to login', 'recovery', 'Button back to the login form', datetime('now')),
(2590, 'recovery.back', 'ja', 'ログインに戻る', 'recovery', 'ログイン画面に戻るボタン', datetime('now')),
(2591, 'recovery.success', 'en', 'The password was set. Please log in with the new password.', 'recovery', 'Administrator password reset succeeded', datetime('now')),
(2592, 'recovery.success', 'ja', 'パスワードを設定しました。新しいパスワードでログインしてください。', 'recovery', '管理者パスワードの再設定に成功', datetime('now')),
(2593, 'recovery.invalid', 'en', 'The name or recovery code is not correct.', 'recovery', 'Wrong administrator name or recovery code', datetime('now')),
(2594, 'recovery.invalid', 'ja', 'ユーザー名または復旧コードが正しくありません。', 'recovery', '管理者名または復旧コードの誤り', datetime('now')),
(2595, 'recovery.code_required', 'en', 'Please enter the recovery code.', 'recovery', 'Recovery code is empty', datetime('now')),
(2596, 'recovery.code_required', 'ja', '復旧コードを入力してください。', 'recovery', '復旧コードが空', datetime('now')),
(2597, 'login.password_reset_notice', 'en', 'The administrator reset your password on {date}. Please set a new password of your own in User Management.', 'login', 'Shown at login until the user replaces a password the administrator set', datetime('now')),
(2598, 'login.password_reset_notice', 'ja', '管理者があなたのパスワードを再設定しました（{date}）。ユーザー管理から自分の新しいパスワードに変更してください。', 'login', '管理者が再設定したパスワードを本人が変えるまでログイン時に表示', datetime('now')),
(2599, 'recovery.failed', 'en', 'The password could not be set', 'recovery', 'Administrator password reset failed for another reason', datetime('now')),
(2600, 'recovery.failed', 'ja', 'パスワードを設定できませんでした', 'recovery', '管理者パスワードの再設定がほかの理由で失敗', datetime('now'));
