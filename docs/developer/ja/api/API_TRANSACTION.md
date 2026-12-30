# 入出金管理API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

入出金管理画面と明細画面（transaction-management.html、transaction-detail-management.html）が使うコマンドです。1件の入出金は、ヘッダー1件と明細0件以上でできています。扱えるのは自分のデータだけです。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## 一覧・削除API

### get_transactions

条件に合う入出金を新しい順に返します。

**パラメータ:**
- `start_date` (`Option<String>`): 開始日
- `end_date` (`Option<String>`): 終了日。`YYYY-MM-DD` ならその日の終わりまで含む
- `category1_code` (`Option<String>`): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (`Option<String>`): 中分類コード。この費目の明細を持つものに絞る
- `category3_code` (`Option<String>`): 小分類コード。この費目の明細を持つものに絞る
- `min_amount` (`Option<i64>`): 合計金額の下限
- `max_amount` (`Option<i64>`): 合計金額の上限
- `keyword` (`Option<String>`): ヘッダーと明細のメモに含まれる文字
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`
- `page` (i64): ページ番号（1から）
- `per_page` (i64): 1ページの件数（1〜500に丸める）

**戻り値:** `TransactionListResponse`

### delete_transaction

入出金を明細ごと削除します。

**パラメータ:**
- `transaction_id` (i64): 入出金のID

**戻り値:** なし

**動作:**
- 物理削除です。
- キャンセル済みの支出を消すと、対の返金も消えます。返金だけを消すと、キャンセルが取り消されて支出が元に戻ります。

**エラー:**
- `not_found`: 入出金がない

### cancel_transaction

支出を全額キャンセルします。同じ金額の返金（収入）を作り、支出と対にします。

**パラメータ:**
- `transaction_id` (i64): キャンセルする支出のID
- `refund_date` (String): 返金の日時（`YYYY-MM-DD HH:MM:SS`）

**戻り値:** `i64`：作った返金のID

**動作:**
- 対になった2件は、すべての集計から外れます。口座残高には両方とも含まれ、差し引き0になります。
- 一部だけの返金はできません。

**エラー:**
- `cancellation_not_allowed`: 確定済みの支出ではない、またはすでに対になっている
- `cancellation_date_before_expense`: 返金日が支出日より前

---

## ヘッダー管理API

### save_transaction_header

入出金のヘッダーを登録します。

**パラメータ:**
- `shop_id` (`Option<i64>`): 店舗ID
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `from_account_code` (String): 出金元の口座コード。使わない側は `NONE`
- `to_account_code` (String): 入金先の口座コード。使わない側は `NONE`
- `transaction_date` (String): 日時（`YYYY-MM-DD HH:MM:SS`）
- `total_amount` (i64): 合計金額（0〜999,999,999）
- `tax_rounding_type` (i64): 税の端数処理: 0=切り捨て、1=四捨五入、2=切り上げ
- `tax_included_type` (i64): 0=税込、1=税抜
- `memo` (`Option<String>`): メモ（1000文字以内）
- `is_scheduled` (`Option<i64>`): 1なら予定、0なら確定。省略時は 0

**戻り値:** `i64`：登録した入出金のID

**エラー:**
- `account_required`: 費目に必要な口座が `NONE`（支出は出金元、収入は入金先、振替は両方が必要）
- `transfer_same_account`: 振替の出金元と入金先が同じ
- `validation`: 日時、金額、区分、店舗のどれかが正しくない

### get_transaction_header

編集用にヘッダー1件を返します。

**パラメータ:**
- `transaction_id` (i64): 入出金のID

**戻り値:** `Value`：`TransactionHeader` の項目に `memo`（メモの本文）、`cancel_role`、`cancel_partner_date` を加えたオブジェクト

**エラー:**
- `not_found`: 入出金がない

### get_transaction_header_with_info

店舗名と口座名を付けてヘッダー1件を返します。明細画面が使います。

**パラメータ:**
- `transaction_id` (i64): 入出金のID

**戻り値:** `TransactionHeaderWithInfo`

**エラー:**
- `not_found`: 入出金がない

### select_transaction_headers

複数のヘッダーをまとめて返します。今の画面からは使っていません。

**パラメータ:**
- `transaction_ids` (`Vec<i64>`): IDの配列。見つからないIDは飛ばす

**戻り値:** `Vec<TransactionHeader>`

### update_transaction_header

ヘッダーの内容を変えます。

**パラメータ:**
- `transaction_id` (i64): 入出金のID
- `shop_id` (`Option<i64>`): 店舗ID
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `from_account_code` (String): 出金元の口座コード。使わない側は `NONE`
- `to_account_code` (String): 入金先の口座コード。使わない側は `NONE`
- `transaction_date` (String): 日時（`YYYY-MM-DD HH:MM:SS`）
- `total_amount` (i64): 合計金額（0〜999,999,999）
- `tax_rounding_type` (i64): 税の端数処理: 0=切り捨て、1=四捨五入、2=切り上げ
- `tax_included_type` (i64): 0=税込、1=税抜
- `memo` (`Option<String>`): メモ（1000文字以内）
- `is_scheduled` (`Option<i64>`): 1なら予定、0なら確定。省略時は変えない

**戻り値:** なし

**エラー:**
- `account_required`: 費目に必要な口座が `NONE`（支出は出金元、収入は入金先、振替は両方が必要）
- `transfer_same_account`: 振替の出金元と入金先が同じ
- `category1_has_details`: 明細があるのに大分類を変えようとした
- `cancellation_locked`: キャンセルの対になっているものの金額、大分類、口座、予定の区分、日付の前後を変えようとした
- `not_found`: 入出金がない

### confirm_scheduled_transaction

予定を確定にします。

**パラメータ:**
- `transaction_id` (i64): 入出金のID

**戻り値:** なし

**エラー:**
- `account_required`: 費目に必要な口座が `NONE`
- `not_found`: 予定の入出金がない

---

## 明細管理API

### get_transaction_details

明細の一覧を、費目名・商品名・メモを付けて返します。

**パラメータ:**
- `transaction_id` (i64): 入出金のID

**戻り値:** `Vec<TransactionDetailWithInfo>`

### add_transaction_detail

明細を追加します。

**パラメータ:**
- `transaction_id` (i64): 入出金のID
- `category1_code` (String): 大分類コード。ヘッダーと同じでなければならない
- `category2_code` (`Option<String>`): 中分類コード
- `category3_code` (`Option<String>`): 小分類コード
- `item_name` (String): 品名（200文字以内、必須）
- `amount` (i64): 税抜の金額（0〜999,999,999）
- `tax_rate` (i32): 税率（0〜100 %）
- `tax_amount` (i64): 税額
- `amount_including_tax` (`Option<i64>`): 税込の金額
- `product_id` (`Option<i64>`): 商品ID
- `memo` (`Option<String>`): メモ（1000文字以内）

**戻り値:** `i64`：追加した明細のID

**エラー:**
- `validation`: 品名、金額、税率、商品、大分類のどれかが正しくない
- `not_found`: 入出金がない

### update_transaction_detail

明細の内容を変えます。

**パラメータ:**
- `detail_id` (i64): 明細のID
- `category1_code` (String): 大分類コード。ヘッダーと同じでなければならない
- `category2_code` (`Option<String>`): 中分類コード
- `category3_code` (`Option<String>`): 小分類コード
- `item_name` (String): 品名（200文字以内、必須）
- `amount` (i64): 税抜の金額（0〜999,999,999）
- `tax_rate` (i32): 税率（0〜100 %）
- `tax_amount` (i64): 税額
- `amount_including_tax` (`Option<i64>`): 税込の金額
- `product_id` (`Option<i64>`): 商品ID
- `memo` (`Option<String>`): メモ（1000文字以内）

**戻り値:** なし

**エラー:**
- `validation`: 入力が正しくない
- `not_found`: 明細がない

### delete_transaction_detail

明細を削除します。

**パラメータ:**
- `detail_id` (i64): 明細のID

**戻り値:** なし

**エラー:**
- `not_found`: 明細がない

---

## 合計の再計算API

### compute_recommended_transaction_total

明細から計算した、ヘッダーの合計金額を返します。保存はしません。

**パラメータ:**
- `transaction_id` (i64): 入出金のID

**戻り値:** `Option<i64>`：明細がなければ `null`

### update_transaction_header_total

ヘッダーの合計金額だけを変えます。

**パラメータ:**
- `transaction_id` (i64): 入出金のID
- `total_amount` (i64): 新しい合計金額（0〜999,999,999）

**戻り値:** なし

**エラー:**
- `cancellation_locked`: キャンセルの対になっている
- `not_found`: 入出金がない

### recalculate_all_transaction_totals

自分の入出金すべての合計を明細から計算し直します。ダッシュボードが使います。

**パラメータ:** なし

**戻り値:** `RecalculationSummary`

**動作:**
- 先にデータベースファイルの写しを取ります。途中で失敗したら何も変えません。
- 税の設定を直せば今の合計に合うときは、合計を残して税の設定を直します。

### restore_totals_from_backup

直前の再計算を取り消します。

**パラメータ:**
- `backup_path` (String): `recalculate_all_transaction_totals` が返した `backup_path`

**戻り値:** `RestoreSummary`

**動作:**
- 再計算で変わったヘッダーの合計と税の設定だけを戻します。その後に編集したものはそのままです。

---

## データ構造

### TransactionHeader

```rust
pub struct TransactionHeader {
    pub transaction_id: i64,
    pub user_id: i64,
    pub shop_id: Option<i64>,
    pub transaction_date: String,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub memo_id: Option<i64>,
    pub is_disabled: i64,
    pub is_scheduled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### TransactionHeaderWithInfo

```rust
pub struct TransactionHeaderWithInfo {
    pub transaction_id: i64,
    pub user_id: i64,
    pub shop_id: Option<i64>,
    pub shop_name: Option<String>,
    pub transaction_date: String,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub from_account_name: Option<String>,
    pub to_account_name: Option<String>,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub memo_id: Option<i64>,
    pub memo_text: Option<String>,
    pub is_disabled: i64,
    pub is_scheduled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
    pub cancel_role: Option<String>,
    pub cancel_partner_date: Option<String>,
}
```

### TransactionDetailWithInfo

```rust
pub struct TransactionDetailWithInfo {
    pub detail_id: i64,
    pub transaction_id: i64,
    pub user_id: i64,
    pub category1_code: String,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
    pub category1_name: Option<String>,
    pub category2_name: Option<String>,
    pub category3_name: Option<String>,
    pub item_name: String,
    pub amount: i64,
    pub tax_amount: i64,
    pub tax_rate: i32,
    pub amount_including_tax: Option<i64>,
    pub product_id: Option<i64>,
    pub product_name: Option<String>,
    pub manufacturer_name: Option<String>,
    pub memo_id: Option<i64>,
    pub memo_text: Option<String>,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### Transaction

```rust
pub struct Transaction {
    pub transaction_id: i64,
    pub user_id: i64,
    pub transaction_date: String,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub total_amount: i64,
    pub tax_rounding_type: i64,
    pub memo_id: Option<i64>,
    pub is_scheduled: i64,
    pub category1_name: Option<String>,
    pub from_account_name: Option<String>,
    pub to_account_name: Option<String>,
    pub memo_text: Option<String>,
    pub cancel_role: Option<String>,
    pub first_item_name: Option<String>,
    pub detail_count: i64,
}
```

### TransactionListResponse

```rust
pub struct TransactionListResponse {
    pub transactions: Vec<Transaction>,
    pub total_count: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}
```

### RecalculationSummary

```rust
pub struct RecalculationSummary {
    pub total_headers: i64,
    pub settings_corrected: i64,
    pub total_overwritten: i64,
    pub skipped: i64,
    pub backup_path: String,
    pub changes: Vec<RecalculationChangeEntry>,
}
```

### RecalculationChangeEntry

```rust
pub struct RecalculationChangeEntry {
    pub transaction_date: String,
    pub detail_amounts: Vec<i64>,
    pub total_amount_before: i64,
    pub total_amount_after: i64,
    pub tax_rounding_type_before: i64,
    pub tax_rounding_type_after: i64,
    pub tax_included_type_before: i64,
    pub tax_included_type_after: i64,
    pub change_type: String,
}
```

### RestoreSummary

```rust
pub struct RestoreSummary {
    pub restored: i64,
}
```

---

## 実装ファイル

- `src/commands/transaction.rs`
- `src/commands/transaction_detail.rs`
- `src/services/transaction.rs`
- `src/types/transaction.rs`
