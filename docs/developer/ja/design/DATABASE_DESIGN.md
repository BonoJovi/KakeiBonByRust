# データベース設計

**最終更新**: 2026-12-31 JST

## 概要

KakeiBon のデータは、全ユーザーで共有する共通ファイルと、ユーザーごとの暗号化したファイルに分かれています。どのファイルも同じテーブルの形で作り（`Database::migrate_all`）、共通ファイルにはユーザーと鍵、ユーザーごとのファイルにはその人の家計簿の行だけが入ります。暗号化の仕組みは[セキュリティ設計](../../../design/SECURITY_DESIGN.md#データファイルの暗号化)を見てください。この資料は、アプリが起動時に作るテーブルを、移行（マイグレーション）まで済ませた形で説明します。

| 項目 | 内容 |
|------|------|
| ファイル | 共通: `~/.kakeibon/KakeiBonCommon.sqlite3`（`src/db.rs` の `get_common_db_path`）。ユーザーごと: `~/.kakeibon/users/<USER_ID>.sqlite3`（`src/user_database.rs`、SQLCipher）。旧版の `KakeiBonDB.sqlite3`（`get_db_path`）は移行が済むまで残る |
| 方式 | WAL。外部キー制約は接続ごとに有効にする（`PRAGMA foreign_keys = ON`） |
| テーブルの定義 | `res/sql/dbaccess.sql`（新規作成）と `src/db.rs`（既存DBの移行） |
| SQL | すべて `src/sql_queries.rs` に置き、プリペアドステートメントで実行する |

### 起動時の流れ

1. `res/sql/dbaccess.sql` をまとめて実行し、ないテーブルと初期データ（文言、口座の種類）を作る。文言は上書きされるので、直した文言は既存のDBにも届く
2. `src/db.rs` の移行を順に実行する。どれも、済んでいれば何もしない
   - `migrate_transactions`: 明細に USER_ID、CATEGORY1_CODE、AMOUNT_INCLUDING_TAX、PRODUCT_ID を持たせる（テーブルを作り直す）。ヘッダーに IS_SCHEDULED を足す
   - `migrate_recurring`: ヘッダーに RULE_ID を足し、USERS に祝日の地域と週の始まりを足す。祝日データを作り直す
   - `migrate_period_customization`、`migrate_period_holiday_shift`: USERS に集計の起算日の列を足す
   - `migrate_encryption_salt`: USERS に ENCRYPTION_SALT を足し、既存のユーザーに乱数を入れる
   - `migrate_shops_unique`、`migrate_shops_user_id_cascade`: 店舗名の重複をまとめ、ユーザー削除で店舗も消えるようにする
   - `cleanup_orphan_user_categories`: 削除済みユーザーの費目を消す

テーブルの形を変えるときは、`dbaccess.sql` だけでなく、既存のDBのための移行を `src/db.rs` に足します。

### 共通の決まり

- ほぼすべてのテーブルに `USER_ID` があり、データはユーザーごとに分かれています。コマンドはログイン中のユーザーのデータだけを読み書きします
- 金額は円単位の整数です
- 日時は文字列（`YYYY-MM-DD HH:MM:SS`）です
- 使わなくなったマスタは、削除ではなく `IS_DISABLED = 1` で隠せます
- 「指定なし」は、口座では `NONE` という口座コード、店舗や商品では NULL で表します

---

## テーブル一覧

| テーブル | 内容 |
|---|---|
| [USERS](#users-テーブル) | ユーザー・セキュリティ: ユーザー。管理者1人と一般ユーザー |
| [ENCRYPTED_FIELDS](#encrypted_fields-テーブル) | ユーザー・セキュリティ: 暗号化の対象にした項目の一覧。初期状態では空 |
| [CATEGORY1](#category1-テーブル) | 費目: 大分類。ユーザーごとに EXPENSE、INCOME、TRANSFER の3件 |
| [CATEGORY2](#category2-テーブル) | 費目: 中分類 |
| [CATEGORY3](#category3-テーブル) | 費目: 小分類 |
| [ACCOUNT_TEMPLATES](#account_templates-テーブル) | 口座・マスタ: 口座の種類。CASH、BANK、CREDIT、EMONEY、OTHER、NONE の6件で固定 |
| [ACCOUNTS](#accounts-テーブル) | 口座・マスタ: 口座。コードはユーザーの中で一意 |
| [SHOPS](#shops-テーブル) | 口座・マスタ: 店舗。名前はユーザーの中で一意 |
| [MANUFACTURERS](#manufacturers-テーブル) | 口座・マスタ: メーカー。名前はユーザーの中で一意 |
| [PRODUCTS](#products-テーブル) | 口座・マスタ: 商品。名前はユーザーの中で一意 |
| [MEMOS](#memos-テーブル) | 入出金: 入出金と繰り返し予定のメモ。同じ本文は使い回す |
| [TRANSACTIONS_HEADER](#transactions_header-テーブル) | 入出金: 入出金のヘッダー。1件の入出金に1行 |
| [TRANSACTIONS_DETAIL](#transactions_detail-テーブル) | 入出金: 入出金の明細。ヘッダー1件に0行以上 |
| [TRANSACTION_CANCELLATIONS](#transaction_cancellations-テーブル) | 入出金: キャンセルした支出と、その返金（収入）の組 |
| [RECALCULATION_JOURNALS](#recalculation_journals-テーブル) | 入出金: 合計の一括再計算で変えた内容（元に戻すため） |
| [RECURRING_RULES](#recurring_rules-テーブル) | 繰り返し予定: 繰り返し予定のルール |
| [RECURRING_RULE_DETAILS](#recurring_rule_details-テーブル) | 繰り返し予定: 繰り返し予定の明細のひな形。ルール1件に1行 |
| [HOLIDAYS_STANDARD](#holidays_standard-テーブル) | 祝日: 日本の祝日。起動のたびに今年の前5年から後10年までを作り直す |
| [HOLIDAYS_USER_CUSTOM](#holidays_user_custom-テーブル) | 祝日: ユーザーが追加した休日。休日のずらしの判定に使う。追加する画面はまだない |
| [I18N_RESOURCES](#i18n_resources-テーブル) | 国際化: 画面の文言（日本語と英語） |
| [CATEGORY1_I18N](#category1_i18n-テーブル) | 国際化: 大分類の言語別の名前 |
| [CATEGORY2_I18N](#category2_i18n-テーブル) | 国際化: 中分類の言語別の名前 |
| [CATEGORY3_I18N](#category3_i18n-テーブル) | 国際化: 小分類の言語別の名前 |

---

## ユーザー・セキュリティ

### USERS テーブル

ユーザー。管理者1人と一般ユーザー。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_ID | INTEGER | ○ | 主キー。ユーザーID |
| NAME | VARCHAR(128) | ○ | ユーザー名（一意） |
| PAW | VARCHAR(128) | ○ | パスワードのArgon2ハッシュ |
| ROLE | INTEGER | ○ | 0=管理者、1=一般ユーザー |
| HOLIDAY_LOCALE | TEXT |  | 祝日の地域（今は JP のみ）（既定値 'JP'） |
| WEEK_START_DAY | INTEGER |  | 週の始まり（今は使っていない）（既定値 1） |
| MONTH_PERIOD_START_DAY | INTEGER |  | 月次集計の起算日（1〜31）（既定値 1） |
| MONTH_PERIOD_HOLIDAY_SHIFT | INTEGER |  | 起算日が土日祝のとき: 0=ずらさない、1=直前の平日、2=直後の平日（既定値 0） |
| YEAR_PERIOD_START_MONTH | INTEGER |  | 年次集計の起算月（1〜12）（既定値 1） |
| YEAR_PERIOD_START_DAY | INTEGER |  | 年次集計の起算日（1〜31）（既定値 1） |
| ENCRYPTION_SALT | BLOB |  | 暗号鍵を作るための16バイトの乱数 |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 一意: (NAME)

### ENCRYPTED_FIELDS テーブル

暗号化の対象にした項目の一覧。初期状態では空。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| FIELD_ID | INTEGER | ○ | 主キー。ID |
| TABLE_NAME | VARCHAR(128) | ○ | テーブル名 |
| COLUMN_NAME | VARCHAR(128) | ○ | カラム名 |
| DESCRIPTION | VARCHAR(256) |  | 説明 |
| IS_ACTIVE | INTEGER | ○ | 1=有効（既定値 1） |
| ENTRY_DT | DATETIME | ○ | 作成日時 |

- 一意: (TABLE_NAME, COLUMN_NAME)

---

## 費目

### CATEGORY1 テーブル

大分類。ユーザーごとに EXPENSE、INCOME、TRANSFER の3件。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_ID | INTEGER | ○ | 主キー。持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(64) | ○ | 主キー。大分類コード（EXPENSE / INCOME / TRANSFER） |
| DISPLAY_ORDER | INTEGER | ○ | 表示順 |
| CATEGORY1_NAME | VARCHAR(128) | ○ | 名前（言語別の名前は CATEGORY1_I18N） |
| IS_DISABLED | INTEGER | ○ | 0=有効、1=無効（非表示）（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- インデックス: `idx_category1_disabled` (USER_ID, IS_DISABLED)
- インデックス: `idx_category1_order` (USER_ID, DISPLAY_ORDER)

### CATEGORY2 テーブル

中分類。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_ID | INTEGER | ○ | 主キー。持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(64) | ○ | 主キー。大分類コード（EXPENSE / INCOME / TRANSFER） |
| CATEGORY2_CODE | VARCHAR(64) | ○ | 主キー。中分類コード（例: C2_E_1） |
| DISPLAY_ORDER | INTEGER | ○ | 表示順 |
| CATEGORY2_NAME | VARCHAR(128) | ○ | 名前（言語別の名前は CATEGORY2_I18N） |
| IS_DISABLED | INTEGER | ○ | 0=有効、1=無効（非表示）（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE)、削除時 CASCADE
- インデックス: `idx_category2_disabled` (USER_ID, IS_DISABLED)
- インデックス: `idx_category2_order` (USER_ID, CATEGORY1_CODE, DISPLAY_ORDER)
- インデックス: `idx_category2_parent` (USER_ID, CATEGORY1_CODE)

### CATEGORY3 テーブル

小分類。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_ID | INTEGER | ○ | 主キー。持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(64) | ○ | 主キー。大分類コード（EXPENSE / INCOME / TRANSFER） |
| CATEGORY2_CODE | VARCHAR(64) | ○ | 主キー。中分類コード（例: C2_E_1） |
| CATEGORY3_CODE | VARCHAR(64) | ○ | 主キー。小分類コード（例: C3_E_1_1） |
| DISPLAY_ORDER | INTEGER | ○ | 表示順 |
| CATEGORY3_NAME | VARCHAR(128) | ○ | 名前（言語別の名前は CATEGORY3_I18N） |
| IS_DISABLED | INTEGER | ○ | 0=有効、1=無効（非表示）（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) → CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE)、削除時 CASCADE
- インデックス: `idx_category3_disabled` (USER_ID, IS_DISABLED)
- インデックス: `idx_category3_order` (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, DISPLAY_ORDER)
- インデックス: `idx_category3_parent` (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE)

---

## 口座・マスタ

### ACCOUNT_TEMPLATES テーブル

口座の種類。CASH、BANK、CREDIT、EMONEY、OTHER、NONE の6件で固定。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| TEMPLATE_ID | INTEGER | ○ | 主キー。ID |
| TEMPLATE_CODE | VARCHAR(50) | ○ | 種類のコード（一意） |
| TEMPLATE_NAME_JA | TEXT | ○ | 日本語名 |
| TEMPLATE_NAME_EN | TEXT | ○ | 英語名 |
| DISPLAY_ORDER | INTEGER |  | 表示順 |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |

- 一意: (TEMPLATE_CODE)

### ACCOUNTS テーブル

口座。コードはユーザーの中で一意。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| ACCOUNT_ID | INTEGER | ○ | 主キー。ID |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| ACCOUNT_CODE | VARCHAR(50) | ○ | 口座コード（大文字）。NONE は「指定なし」 |
| ACCOUNT_NAME | TEXT | ○ | 口座名 |
| TEMPLATE_CODE | VARCHAR(50) | ○ | 種類（ACCOUNT_TEMPLATES.TEMPLATE_CODE） |
| INITIAL_BALANCE | INTEGER |  | 初期残高（円）（既定値 0） |
| DISPLAY_ORDER | INTEGER |  | 表示順 |
| IS_DISABLED | INTEGER |  | 0=有効、1=無効（非表示）（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (TEMPLATE_CODE) → ACCOUNT_TEMPLATES(TEMPLATE_CODE)
- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_accounts_template` (TEMPLATE_CODE)
- インデックス: `idx_accounts_user_order` (USER_ID, DISPLAY_ORDER)
- インデックス: `idx_accounts_user` (USER_ID, ACCOUNT_CODE)
- 一意: (USER_ID, ACCOUNT_CODE)

### SHOPS テーブル

店舗。名前はユーザーの中で一意。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| SHOP_ID | INTEGER | ○ | 主キー。店舗（SHOPS.SHOP_ID） |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| SHOP_NAME | TEXT | ○ | 店舗名 |
| MEMO | TEXT |  | メモ |
| DISPLAY_ORDER | INTEGER | ○ | 表示順（既定値 0） |
| IS_DISABLED | INTEGER |  | 0=有効、1=無効（非表示）（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_shops_user_unique_name` (USER_ID, SHOP_NAME) 一意
- インデックス: `idx_shops_user` (USER_ID, DISPLAY_ORDER)
- 一意: (USER_ID, SHOP_NAME)

### MANUFACTURERS テーブル

メーカー。名前はユーザーの中で一意。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| MANUFACTURER_ID | INTEGER | ○ | 主キー。ID |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| MANUFACTURER_NAME | TEXT | ○ | メーカー名 |
| MEMO | TEXT |  | メモ |
| DISPLAY_ORDER | INTEGER | ○ | 表示順（既定値 0） |
| IS_DISABLED | INTEGER |  | 0=有効、1=無効（非表示）（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_manufacturers_user` (USER_ID, DISPLAY_ORDER)
- 一意: (USER_ID, MANUFACTURER_NAME)

### PRODUCTS テーブル

商品。名前はユーザーの中で一意。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| PRODUCT_ID | INTEGER | ○ | 主キー。ID |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| PRODUCT_NAME | TEXT | ○ | 商品名 |
| MANUFACTURER_ID | INTEGER |  | メーカー。メーカーを消すと NULL |
| MEMO | TEXT |  | メモ |
| DISPLAY_ORDER | INTEGER | ○ | 表示順（既定値 0） |
| IS_DISABLED | INTEGER |  | 0=有効、1=無効（非表示）（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (MANUFACTURER_ID) → MANUFACTURERS(MANUFACTURER_ID)、削除時 SET NULL
- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_products_manufacturer` (MANUFACTURER_ID)
- インデックス: `idx_products_user` (USER_ID, DISPLAY_ORDER)
- 一意: (USER_ID, PRODUCT_NAME)

---

## 入出金

### MEMOS テーブル

入出金と繰り返し予定のメモ。同じ本文は使い回す。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| MEMO_ID | INTEGER | ○ | 主キー。メモ（MEMOS.MEMO_ID） |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| MEMO_TEXT | TEXT | ○ | 本文（空文字は不可） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_memos_text` (USER_ID, MEMO_TEXT)
- インデックス: `idx_memos_user` (USER_ID)

### TRANSACTIONS_HEADER テーブル

入出金のヘッダー。1件の入出金に1行。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| TRANSACTION_ID | INTEGER | ○ | 主キー。入出金ID |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| SHOP_ID | INTEGER |  | 店舗（SHOPS.SHOP_ID） |
| CATEGORY1_CODE | VARCHAR(50) | ○ | 大分類コード（EXPENSE / INCOME / TRANSFER） |
| FROM_ACCOUNT_CODE | VARCHAR(50) | ○ | 出金元の口座コード。使わないときは NONE |
| TO_ACCOUNT_CODE | VARCHAR(50) | ○ | 入金先の口座コード。使わないときは NONE |
| TRANSACTION_DATE | DATETIME | ○ | 日時（YYYY-MM-DD HH:MM:SS） |
| TOTAL_AMOUNT | INTEGER | ○ | 合計金額（円） |
| TAX_ROUNDING_TYPE | INTEGER |  | 税の端数処理: 0=切り捨て、1=四捨五入、2=切り上げ（既定値 0） |
| TAX_INCLUDED_TYPE | INTEGER | ○ | 0=税込、1=税抜（既定値 1） |
| MEMO_ID | INTEGER |  | メモ（MEMOS.MEMO_ID） |
| IS_DISABLED | INTEGER |  | 書き換える処理がなく、常に0（既定値 0） |
| IS_SCHEDULED | INTEGER |  | 0=確定、1=予定（既定値 0） |
| RULE_ID | INTEGER |  | 作った繰り返し予定。手入力なら NULL。ルールを消すと NULL |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (RULE_ID) → RECURRING_RULES(RULE_ID)、削除時 SET NULL
- 参照: (MEMO_ID) → MEMOS(MEMO_ID)
- 参照: (USER_ID, TO_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- 参照: (USER_ID, FROM_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- 参照: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE)
- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_transactions_header_date` (TRANSACTION_DATE)
- インデックス: `idx_transactions_header_category` (CATEGORY1_CODE)
- インデックス: `idx_transactions_header_accounts` (FROM_ACCOUNT_CODE, TO_ACCOUNT_CODE)
- インデックス: `idx_transactions_header_user` (USER_ID, TRANSACTION_DATE)

### TRANSACTIONS_DETAIL テーブル

入出金の明細。ヘッダー1件に0行以上。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| DETAIL_ID | INTEGER | ○ | 主キー。明細ID |
| TRANSACTION_ID | INTEGER | ○ | ヘッダー。ヘッダーを消すと一緒に消える |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(50) | ○ | 大分類コード。ヘッダーと同じ |
| CATEGORY2_CODE | VARCHAR(50) |  | 中分類コード（例: C2_E_1） |
| CATEGORY3_CODE | VARCHAR(50) |  | 小分類コード（例: C3_E_1_1） |
| ITEM_NAME | TEXT | ○ | 品名（空文字は不可） |
| AMOUNT | INTEGER | ○ | 税抜の金額（円） |
| TAX_AMOUNT | INTEGER |  | 税額（円）（既定値 0） |
| TAX_RATE | INTEGER |  | 税率（%）（既定値 8） |
| AMOUNT_INCLUDING_TAX | INTEGER |  | 税込の金額（円） |
| PRODUCT_ID | INTEGER |  | 商品。商品を消すと NULL |
| MEMO_ID | INTEGER |  | メモ（MEMOS.MEMO_ID） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (MEMO_ID) → MEMOS(MEMO_ID)
- 参照: (PRODUCT_ID) → PRODUCTS(PRODUCT_ID)、削除時 SET NULL
- 参照: (TRANSACTION_ID) → TRANSACTIONS_HEADER(TRANSACTION_ID)、削除時 CASCADE

### TRANSACTION_CANCELLATIONS テーブル

キャンセルした支出と、その返金（収入）の組。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| CANCELLATION_ID | INTEGER | ○ | 主キー。ID |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| EXPENSE_TRANSACTION_ID | INTEGER | ○ | キャンセルした支出（一意） |
| REFUND_TRANSACTION_ID | INTEGER | ○ | 返金（一意） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |

- 参照: (REFUND_TRANSACTION_ID) → TRANSACTIONS_HEADER(TRANSACTION_ID)、削除時 CASCADE
- 参照: (EXPENSE_TRANSACTION_ID) → TRANSACTIONS_HEADER(TRANSACTION_ID)、削除時 CASCADE
- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_transaction_cancellations_user` (USER_ID)
- 一意: (REFUND_TRANSACTION_ID)
- 一意: (EXPENSE_TRANSACTION_ID)

### RECALCULATION_JOURNALS テーブル

合計の一括再計算1回で変えた内容。元に戻すときに使います。金額を含むので、バックアップ横の平文ファイルではなく、本人の暗号化されたデータベースの中に置きます。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| BACKUP_NAME | TEXT | ○ | 主キー。再計算の前に取ったバックアップのファイル名 |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| JOURNAL | TEXT | ○ | 変えたヘッダーの変更前と変更後（JSON） |
| ENTRY_DT | DATETIME | | 作成日時（既定値 CURRENT_TIMESTAMP） |

- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE

---

## 繰り返し予定

### RECURRING_RULES テーブル

繰り返し予定のルール。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| RULE_ID | INTEGER | ○ | 主キー。ルールID |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| RULE_NAME | TEXT |  | ルール名 |
| PERIOD_UNIT | TEXT | ○ | 周期の単位（DAY / WEEK / MONTH / YEAR） |
| PERIOD_INTERVAL | INTEGER | ○ | 間隔（1〜999） |
| ANCHOR_DATE | DATE |  | DAY のときの起点の日 |
| DAY_OF_WEEK | INTEGER |  | 曜日（1=月 〜 7=日） |
| MONTH_DAY_RULE_TYPE | TEXT |  | 月の中の日の決め方（DAY / DAY_OR_END / END / NTH_WEEKDAY） |
| DAY_OF_MONTH | INTEGER |  | 日（1〜31） |
| WEEK_OF_MONTH | INTEGER |  | 第何週か（1〜5、5は最終週） |
| MONTH_OF_YEAR | INTEGER |  | YEAR のときの月（1〜12） |
| HOLIDAY_SHIFT_TYPE | INTEGER |  | 土日祝のとき: 0=ずらさない、1=直前の平日、2=直後の平日（既定値 0） |
| START_DATE | DATE | ○ | 開始日 |
| END_DATE | DATE | ○ | 終了日 |
| SHOP_ID | INTEGER |  | 店舗（SHOPS.SHOP_ID） |
| CATEGORY1_CODE | VARCHAR(50) | ○ | 大分類コード（EXPENSE / INCOME / TRANSFER） |
| FROM_ACCOUNT_CODE | VARCHAR(50) | ○ | 出金元の口座コード。使わないときは NONE |
| TO_ACCOUNT_CODE | VARCHAR(50) | ○ | 入金先の口座コード。使わないときは NONE |
| TOTAL_AMOUNT | INTEGER | ○ | 合計金額（円） |
| TAX_ROUNDING_TYPE | INTEGER |  | 税の端数処理: 0=切り捨て、1=四捨五入、2=切り上げ（既定値 0） |
| TAX_INCLUDED_TYPE | INTEGER | ○ | 0=税込、1=税抜（既定値 1） |
| MEMO_ID | INTEGER |  | メモ（MEMOS.MEMO_ID） |
| IS_DISABLED | INTEGER |  | 書き換える処理がなく、常に0（既定値 0） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID, TO_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- 参照: (USER_ID, FROM_ACCOUNT_CODE) → ACCOUNTS(USER_ID, ACCOUNT_CODE)
- 参照: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE)
- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_recurring_rules_user` (USER_ID, IS_DISABLED)

### RECURRING_RULE_DETAILS テーブル

繰り返し予定の明細のひな形。ルール1件に1行。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| RULE_DETAIL_ID | INTEGER | ○ | 主キー。ID |
| RULE_ID | INTEGER | ○ | ルール（一意）。ルールを消すと一緒に消える |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(50) | ○ | 大分類コード（EXPENSE / INCOME / TRANSFER） |
| CATEGORY2_CODE | VARCHAR(50) |  | 中分類コード（例: C2_E_1） |
| CATEGORY3_CODE | VARCHAR(50) |  | 小分類コード（例: C3_E_1_1） |
| ITEM_NAME | TEXT | ○ | 品名（空文字は不可） |
| AMOUNT | INTEGER | ○ | 税抜の金額（円） |
| TAX_AMOUNT | INTEGER |  | 税額（円）（既定値 0） |
| TAX_RATE | INTEGER |  | 税率（%）（既定値 8） |
| AMOUNT_INCLUDING_TAX | INTEGER |  | 税込の金額（円） |
| MEMO_ID | INTEGER |  | メモ（MEMOS.MEMO_ID） |
| ENTRY_DT | DATETIME | ○ | 作成日時（既定値 datetime('now')） |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (MEMO_ID) → MEMOS(MEMO_ID)
- 参照: (RULE_ID) → RECURRING_RULES(RULE_ID)、削除時 CASCADE
- 一意: (RULE_ID)

---

## 祝日

### HOLIDAYS_STANDARD テーブル

日本の祝日。起動のたびに今年の前5年から後10年までを作り直す。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| STANDARD_HOLIDAY_ID | INTEGER | ○ | 主キー。ID |
| LOCALE | TEXT | ○ | 地域（JP） |
| HOLIDAY_DATE | DATE | ○ | 日付（YYYY-MM-DD） |
| HOLIDAY_NAME | TEXT | ○ | 祝日名 |

- インデックス: `idx_holidays_standard_locale_date` (LOCALE, HOLIDAY_DATE)
- 一意: (LOCALE, HOLIDAY_DATE)

### HOLIDAYS_USER_CUSTOM テーブル

ユーザーが追加した休日。休日のずらしの判定に使う。追加する画面はまだない。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_HOLIDAY_ID | INTEGER | ○ | 主キー。ID |
| USER_ID | INTEGER | ○ | 持ち主のユーザー（USERS.USER_ID） |
| HOLIDAY_DATE | DATE | ○ | 日付（YYYY-MM-DD） |
| HOLIDAY_NAME | TEXT | ○ | 祝日名 |

- 参照: (USER_ID) → USERS(USER_ID)、削除時 CASCADE
- インデックス: `idx_holidays_user_custom_user_date` (USER_ID, HOLIDAY_DATE)
- 一意: (USER_ID, HOLIDAY_DATE)

---

## 国際化

### I18N_RESOURCES テーブル

画面の文言（日本語と英語）。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| RESOURCE_ID | INTEGER | ○ | 主キー。ID。追加するときは最大値を確かめる |
| RESOURCE_KEY | VARCHAR(256) | ○ | キー（例: common.save） |
| LANG_CODE | VARCHAR(10) | ○ | 言語コード（ja / en） |
| RESOURCE_VALUE | TEXT | ○ | 訳文 |
| CATEGORY | VARCHAR(64) |  | 分類 |
| DESCRIPTION | VARCHAR(512) |  | 説明 |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- インデックス: `idx_i18n_category` (CATEGORY)
- インデックス: `idx_i18n_lang_key` (LANG_CODE, RESOURCE_KEY)
- 一意: (RESOURCE_KEY, LANG_CODE)

### CATEGORY1_I18N テーブル

大分類の言語別の名前。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_ID | INTEGER | ○ | 主キー。持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(64) | ○ | 主キー。大分類コード（EXPENSE / INCOME / TRANSFER） |
| LANG_CODE | VARCHAR(10) | ○ | 主キー。言語コード（ja / en） |
| CATEGORY1_NAME_I18N | VARCHAR(256) | ○ | その言語での名前 |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID, CATEGORY1_CODE) → CATEGORY1(USER_ID, CATEGORY1_CODE)、削除時 CASCADE
- インデックス: `idx_category1_i18n_lang` (LANG_CODE)

### CATEGORY2_I18N テーブル

中分類の言語別の名前。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_ID | INTEGER | ○ | 主キー。持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(64) | ○ | 主キー。大分類コード（EXPENSE / INCOME / TRANSFER） |
| CATEGORY2_CODE | VARCHAR(64) | ○ | 主キー。中分類コード（例: C2_E_1） |
| LANG_CODE | VARCHAR(10) | ○ | 主キー。言語コード（ja / en） |
| CATEGORY2_NAME_I18N | VARCHAR(256) | ○ | その言語での名前 |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE) → CATEGORY2(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE)、削除時 CASCADE
- インデックス: `idx_category2_i18n_lang` (LANG_CODE)

### CATEGORY3_I18N テーブル

小分類の言語別の名前。

| カラム | 型 | 必須 | 説明 |
|---|---|---|---|
| USER_ID | INTEGER | ○ | 主キー。持ち主のユーザー（USERS.USER_ID） |
| CATEGORY1_CODE | VARCHAR(64) | ○ | 主キー。大分類コード（EXPENSE / INCOME / TRANSFER） |
| CATEGORY2_CODE | VARCHAR(64) | ○ | 主キー。中分類コード（例: C2_E_1） |
| CATEGORY3_CODE | VARCHAR(64) | ○ | 主キー。小分類コード（例: C3_E_1_1） |
| LANG_CODE | VARCHAR(10) | ○ | 主キー。言語コード（ja / en） |
| CATEGORY3_NAME_I18N | VARCHAR(256) | ○ | その言語での名前 |
| ENTRY_DT | DATETIME | ○ | 作成日時 |
| UPDATE_DT | DATETIME |  | 更新日時 |

- 参照: (USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE) → CATEGORY3(USER_ID, CATEGORY1_CODE, CATEGORY2_CODE, CATEGORY3_CODE)、削除時 CASCADE
- インデックス: `idx_category3_i18n_lang` (LANG_CODE)

---

## 関連ドキュメント

- [APIリファレンス](../api/API_COMMON.md)
- [セキュリティ設計](../../../design/SECURITY_DESIGN.md)
- [データベース移行ガイド](../guides/DATABASE_MIGRATION.md)
