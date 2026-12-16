-- Translation resources for shop_mgmt
-- Auto-generated from database
-- Category: shop_mgmt

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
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
(1101, 'shop_mgmt.shop_list', 'en', 'Shop List', 'shop_mgmt', 'Shop list section title', datetime('now')),
(1102, 'shop_mgmt.shop_list', 'ja', '店舗一覧', 'shop_mgmt', '店舗一覧セクションタイトル', datetime('now')),
(1103, 'shop_mgmt.delete_shop', 'en', 'Delete Shop', 'shop_mgmt', 'Delete shop modal title', datetime('now')),
(1104, 'shop_mgmt.delete_shop', 'ja', '店舗削除', 'shop_mgmt', '店舗削除モーダルタイトル', datetime('now'));

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2381, 'shop_mgmt.failed_to_save', 'en', 'Failed to save shop', 'shop_mgmt', 'Save failure message', datetime('now')),
(2382, 'shop_mgmt.failed_to_save', 'ja', '店舗の保存に失敗しました', 'shop_mgmt', '保存失敗メッセージ', datetime('now')),
(2383, 'shop_mgmt.not_found', 'en', 'Shop not found. The list has been reloaded.', 'shop_mgmt', 'Stale edit target message', datetime('now')),
(2384, 'shop_mgmt.not_found', 'ja', '店舗が見つかりません。一覧を再読み込みしました。', 'shop_mgmt', '編集対象消失メッセージ', datetime('now'));

-- Return to the transaction window from the side trip
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2513, 'shop_mgmt.back_to_transaction', 'en', '← Back to transaction entry', 'shop_mgmt', 'Button: return to the transaction window from the shop master side trip', datetime('now')),
(2514, 'shop_mgmt.back_to_transaction', 'ja', '← 入出金入力に戻る', 'shop_mgmt', '店舗マスタへの寄り道から入出金ウィンドウへ戻るボタン', datetime('now'));
