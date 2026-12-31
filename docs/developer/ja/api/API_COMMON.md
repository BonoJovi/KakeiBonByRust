# 共通API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

複数の画面で使うコマンドと、すべてのAPIに共通する決まりを説明します。

---

## 呼び出しの決まり

### 引数の名前

このリファレンスは、引数を Rust 側の名前（snake_case）で書いています。JavaScript から呼ぶときは camelCase で渡します。戻り値の項目名は snake_case のままです。

```javascript
const shops = await invoke('get_shops', { includeDisabled: false });
console.log(shops[0].shop_name);
```

型が `Option<...>` の引数は、省略するか `null` を渡せます。

### エラーの形

多くのコマンドは、失敗すると `ApiError` を返します。画面は `code` を見て、表示言語のメッセージを選びます。

```javascript
{ code: "duplicate_name", message: "Shop name already exists", entity: "shop" }
```

セッション、国際化、設定、集計などの一部のコマンドは、文字列のエラーを返します。

| `code` | 意味 |
|--------|------|
| `duplicate_name` | 同じ名前がすでにある |
| `duplicate_code` | 同じコードがすでにある |
| `not_found` | 対象がない、または自分のものではない |
| `manufacturer_not_found` | 商品に指定したメーカーがない |
| `admin_protected` | 管理者には使えない操作 |
| `in_use` | ほかのデータが使っているので削除できない |
| `validation` | 入力が正しくない、未ログイン、または権限がない |
| `database` | データベースのエラー |
| `auth_invalid_credentials` | ユーザー名またはパスワードが違う |
| `auth_setup_completed` | 初回セットアップは済んでいる |
| `old_password_incorrect` | 今のパスワードが違う |
| `transfer_same_account` | 振替の出金元と入金先が同じ |
| `account_required` | 費目に必要な口座が選ばれていない |
| `recurring_period_out_of_range` | 繰り返し予定の期間が範囲の外 |
| `recurring_holiday_shift_too_long` | 休日のずらしが14日を超える |
| `category1_has_details` | 明細があるので大分類を変えられない |
| `last_general_user` | 最後の一般ユーザーは削除できない |
| `password_reset_encrypted_data` | 暗号化データがあるのでパスワードを再設定できない |
| `cancellation_not_allowed` | キャンセルできない入出金 |
| `cancellation_date_before_expense` | 返金日が支出日より前 |
| `cancellation_locked` | キャンセルの対になっているので変えられない |

---

## セッション管理API

### get_current_session_user

ログイン中のユーザーを返します。

**パラメータ:** なし

**戻り値:** `Option<User>`：未ログインなら `null`

### is_session_authenticated

ログイン済みかどうかを返します。

**パラメータ:** なし

**戻り値:** `bool`

### clear_session

ユーザーと画面の状態をすべて消します（ログアウト）。

**パラメータ:** なし

**戻り値:** なし

### set_session_source_screen

マスタ画面へ寄り道するとき、戻り先の画面を記録します。

**パラメータ:**
- `source_screen` (String): 画面名。使えるのは `transaction_mgmt` だけ（`consts::VALID_SOURCE_SCREENS`）

**戻り値:** なし

### get_session_source_screen

記録した戻り先の画面を返します。

**パラメータ:** なし

**戻り値:** `Option<String>`：未設定なら `null`

### clear_session_source_screen

記録した戻り先の画面を消します。

**パラメータ:** なし

**戻り値:** なし

### set_session_category1_code

選択中の大分類を記録します。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）

**戻り値:** なし

### get_session_category1_code

記録した大分類を返します。

**パラメータ:** なし

**戻り値:** `Option<String>`：未設定なら `null`

### clear_session_category1_code

記録した大分類を消します。

**パラメータ:** なし

**戻り値:** なし

### set_session_modal_state

寄り道の前に、入力途中のモーダルの内容を記録します。

**パラメータ:**
- `modal_state` (String): 画面側で組み立てた文字列（JSON）。バックエンドは中身を見ません

**戻り値:** なし

### get_session_modal_state

記録したモーダルの内容を返します。

**パラメータ:** なし

**戻り値:** `Option<String>`：未設定なら `null`

### clear_session_modal_state

記録したモーダルの内容を消します。

**パラメータ:** なし

**戻り値:** なし

---

## 国際化 (I18n) API

### get_translations

指定した言語の翻訳をすべて返します。画面の `i18n.js` が使います。

**パラメータ:**
- `language` (String): 言語コード（`ja` / `en`）

**戻り値:** `HashMap<String, String>`：キーと訳文の対応表

### get_i18n_resource

現在の言語設定で、キー1つの訳文を返します。

**パラメータ:**
- `key` (String): リソースキー（例: `common.save`）

**戻り値:** `String`

**動作:**
- 現在の言語に訳がなければ、日本語の訳を返します。それもなければエラーです。

### get_i18n_resources_by_category

現在の言語設定で、カテゴリに属する訳文をまとめて返します。

**パラメータ:**
- `category` (String): リソースのカテゴリ名

**戻り値:** `HashMap<String, String>`：キーと訳文の対応表

### get_available_languages

翻訳がある言語コードの一覧を返します。

**パラメータ:** なし

**戻り値:** `Vec<String>`：例: `["en", "ja"]`

### get_language_names

言語コードと表示名の組を、コード順で返します。

**パラメータ:** なし

**戻り値:** `Vec<(String, String)>`：例: `[["en", "English"], ["ja", "日本語"]]`

**動作:**
- 名前は各言語自身の表記です。現在の言語設定では変わりません。

---

## 暗号化管理API

### list_encrypted_fields

暗号化の対象として登録された項目を返します。管理者専用です。

**パラメータ:** なし

**戻り値:** `Vec<Value>`：`field_id`、`table_name`、`column_name`、`description`、`is_active` を持つオブジェクトの配列

**動作:**
- 今の画面からは使っていません。登録済みの項目も初期状態ではありません。

### register_encrypted_field

暗号化の対象にする項目を登録します。管理者専用です。

**パラメータ:**
- `table_name` (String): テーブル名
- `column_name` (String): カラム名
- `description` (`Option<String>`): 説明

**戻り値:** `i64`：登録した項目のID

**動作:**
- 登録できるのは、`USER_ID` を持つテーブル（`USERS` を除く）の TEXT カラムで、まだ値が1件も入っていないものだけです。
- 今の画面からは使っていません。

---

## システムAPI

### test_db_connection

データベースにつながるかを確かめます。

**パラメータ:** なし

**戻り値:** `String`：`"Database connection successful!"`

### center_window

ウィンドウを画面の中央に移します。

**パラメータ:** なし

**戻り値:** なし

### fit_window_to_monitor

Linux 用。ウィンドウを指定した大きさにし、今あるモニターの中央に置きます。ほかのOSでは何もしません。

**パラメータ:**
- `width` (f64): 希望する幅（論理ピクセル）
- `height` (f64): 希望する高さ（論理ピクセル）

**戻り値:** なし

**動作:**
- 最大化または全画面のときは何もしません。
- 大きさはモニターに収まるように調整します（最小 800×600）。

### fit_window_to_monitor_windows

`fit_window_to_monitor` の Windows 版です。ほかのOSでは何もしません。

**パラメータ:**
- `width` (f64): 希望する幅（論理ピクセル）
- `height` (f64): 希望する高さ（論理ピクセル）

**戻り値:** なし

### deactivate_fcitx_ime

Linux の fcitx5 を直接入力に切り替えます。ログイン画面のユーザー名欄で使います。

**パラメータ:** なし

**戻り値:** なし

**動作:**
- fcitx5 がない環境やほかのOSでは、何もせず成功を返します。

### handle_quit

アプリを終了します。

**パラメータ:** なし

**戻り値:** なし

---

## バリデーションAPI

### validate_password_frontend

パスワードの決まりを満たすかを確かめます。

**パラメータ:**
- `password` (String): 確かめるパスワード

**戻り値:** なし

**動作:**
- 空でないこと、16文字以上（`MIN_PASSWORD_LENGTH`）であることを確かめます。

### validate_passwords_frontend

パスワードの決まりと、確認用との一致を確かめます。

**パラメータ:**
- `password` (String): パスワード
- `password_confirm` (String): 確認用パスワード

**戻り値:** なし

---

## データ構造

### User

```rust
pub struct User {
    pub user_id: i64,
    pub name: String,
    pub role: i64,
}
```

### SessionInfo

```rust
pub struct SessionInfo {
    pub source_screen: Option<String>,
    pub category1_code: Option<String>,
    pub modal_state: Option<String>,
}
```

---

## 実装ファイル

- `src/commands/auth.rs`
- `src/commands/encryption.rs`
- `src/commands/i18n.rs`
- `src/commands/session.rs`
- `src/commands/window.rs`
- `src/api_error.rs`
- `src/validation.rs`
- `src/services/session.rs`
- `src/services/i18n.rs`
- `src/services/encryption.rs`
- `src/types/auth.rs`
- `src/types/session.rs`
