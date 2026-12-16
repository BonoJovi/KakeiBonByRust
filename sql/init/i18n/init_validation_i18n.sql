-- Translation resources for validation
-- Auto-generated from database
-- Category: validation

INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(715, 'validation.required', 'en', 'Please fill out this field', 'validation', 'Required field validation message', datetime('now')),
(716, 'validation.required', 'ja', 'このフィールドを入力してください', 'validation', '必須フィールドのバリデーションメッセージ', datetime('now')),
(2343, 'validation.invalid_period_start_day', 'en', 'Start day must be between 1 and 31', 'validation', 'Invalid period start day', datetime('now')),
(2344, 'validation.invalid_period_start_day', 'ja', '起算日は 1〜31 の範囲で指定してください', 'validation', '起算日範囲エラー', datetime('now')),
(2345, 'validation.invalid_period_start_month', 'en', 'Start month must be between 1 and 12', 'validation', 'Invalid period start month', datetime('now')),
(2346, 'validation.invalid_period_start_month', 'ja', '起算月は 1〜12 の範囲で指定してください', 'validation', '起算月範囲エラー', datetime('now')),
(2359, 'validation.invalid_month_period_holiday_shift', 'en', 'Month period holiday shift must be 0, 1, or 2', 'validation', 'Invalid month period holiday shift', datetime('now')),
(2360, 'validation.invalid_month_period_holiday_shift', 'ja', '月次起算日のシフト設定は 0 / 1 / 2 のいずれかである必要があります', 'validation', '月次起算日シフト範囲エラー', datetime('now'));

-- Native number-field validation bubbles (min / max / step / unreadable number)
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2515, 'validation.number', 'en', 'Please enter a number.', 'validation', 'Number field: the input cannot be read as a number (native badInput)', datetime('now')),
(2516, 'validation.number', 'ja', '数値を入力してください。', 'validation', '数値欄に数値として読めない値が入っている（ブラウザ標準の badInput）', datetime('now')),
(2517, 'validation.min_value', 'en', 'Please enter a value of {min} or more.', 'validation', 'Number field: value below the min attribute (native rangeUnderflow)', datetime('now')),
(2518, 'validation.min_value', 'ja', '{min} 以上の値を入力してください。', 'validation', '数値欄の値が min 未満（ブラウザ標準の rangeUnderflow）', datetime('now')),
(2519, 'validation.max_value', 'en', 'Please enter a value of {max} or less.', 'validation', 'Number field: value above the max attribute (native rangeOverflow)', datetime('now')),
(2520, 'validation.max_value', 'ja', '{max} 以下の値を入力してください。', 'validation', '数値欄の値が max 超過（ブラウザ標準の rangeOverflow）', datetime('now')),
(2521, 'validation.integer', 'en', 'Please enter a whole number.', 'validation', 'Number field: value is not a whole number (native stepMismatch)', datetime('now')),
(2522, 'validation.integer', 'ja', '整数で入力してください。', 'validation', '数値欄の値が整数でない（ブラウザ標準の stepMismatch）', datetime('now')),
(2523, 'validation.date_incomplete', 'en', 'Please enter the full date.', 'validation', 'Date field: only some parts of the date are filled in (native badInput)', datetime('now')),
(2524, 'validation.date_incomplete', 'ja', '日付をすべて入力してください。', 'validation', '日付欄の一部だけが入力されている（ブラウザ標準の badInput）', datetime('now')),
(2525, 'validation.datetime_incomplete', 'en', 'Please enter the full date and time.', 'validation', 'Date-time field: only some parts are filled in (native badInput)', datetime('now')),
(2526, 'validation.datetime_incomplete', 'ja', '日付と時刻をすべて入力してください。', 'validation', '日時欄の一部だけが入力されている（ブラウザ標準の badInput）', datetime('now'));
