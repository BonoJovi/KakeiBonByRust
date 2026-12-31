# 口座管理API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

口座管理画面（account-management.html）が使うコマンドです。管理者を含め、扱えるのは自分の口座だけです。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## 口座テンプレートAPI

### get_account_templates

口座の種類の一覧を返します。

**パラメータ:** なし

**戻り値:** `Vec<AccountTemplate>`

**動作:**
- `CASH`、`BANK`、`CREDIT`、`EMONEY`、`OTHER`、`NONE`（指定なし）の6つで固定です。

---

## 口座管理API

### get_accounts

自分の口座の一覧を返します。

**パラメータ:**
- `include_disabled` (bool): `true` なら無効のものも含める

**戻り値:** `Vec<Account>`

### get_account_balances_as_of

指定した日の終わりの、口座ごとの残高を返します。ダッシュボードが使います。

**パラメータ:**
- `as_of_date` (String): 基準日（`YYYY-MM-DD`）。この日を含む

**戻り値:** `Vec<AccountBalance>`

**動作:**
- 初期残高に、確定済みの入出金を加減した値です。予定は含みません。
- 無効の口座は、残高が0でないときだけ返します。

### add_account

口座を追加します。

**パラメータ:**
- `account_code` (String): 口座コード（50文字以内）。前後の空白を除き、大文字にして保存
- `account_name` (String): 口座名（128文字以内）
- `template_code` (String): 口座テンプレートのコード
- `initial_balance` (i64): 初期残高（円）
- `is_disabled` (`Option<i64>`): 0=有効、1=無効。省略時は 0

**戻り値:** `String`：`"Account added successfully"`

**動作:**
- 同じコードの無効な口座があれば、新しい内容で上書きして使い直します。

**エラー:**
- `duplicate_code`: 同じコードの有効な口座がある
- `validation`: 空欄、長すぎる、または `NONE` を指定した

### update_account

口座の内容を変えます。

**パラメータ:**
- `account_code` (String): 対象の口座コード。コード自体は変えられない
- `account_name` (String): 新しい口座名
- `template_code` (String): 口座テンプレートのコード
- `initial_balance` (i64): 初期残高（円）
- `display_order` (i64): 表示順
- `is_disabled` (i64): 0=有効、1=無効

**戻り値:** `String`：`"Account updated successfully"`

**エラー:**
- `not_found`: 口座がない
- `validation`: 入力が正しくない、または `NONE` を指定した

### delete_account

口座を削除します。

**パラメータ:**
- `account_code` (String): 口座コード

**戻り値:** `String`：`"Account deleted successfully"`

**動作:**
- 物理削除です。使用中の口座は消せないので、代わりに無効にします。

**エラー:**
- `in_use`: 入出金または繰り返し予定で使っている
- `not_found`: 口座がない

---

## データ構造

### AccountTemplate

```rust
pub struct AccountTemplate {
    pub template_id: i64,
    pub template_code: String,
    pub template_name_ja: String,
    pub template_name_en: String,
    pub display_order: i64,
    pub entry_dt: String,
}
```

### Account

```rust
pub struct Account {
    pub account_id: i64,
    pub user_id: i64,
    pub account_code: String,
    pub account_name: String,
    pub template_code: String,
    pub initial_balance: i64,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### AccountBalance

```rust
pub struct AccountBalance {
    pub account_code: String,
    pub account_name: String,
    pub balance: i64,
    pub display_order: i64,
    pub is_disabled: i64,
}
```

---

## 実装ファイル

- `src/commands/account.rs`
- `src/services/account.rs`
- `src/types/account.rs`
