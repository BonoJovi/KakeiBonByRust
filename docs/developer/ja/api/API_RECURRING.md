# 繰り返し予定API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

繰り返し予定の画面（recurring-rule.html）が使うコマンドです。ルールを1件登録すると、期間内の予定の入出金をまとめて作ります。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## 繰り返し予定API

### create_recurring_rule

ルールを保存し、期間内の予定をすべて作ります。

**パラメータ:**
- `request` (SaveRecurringRuleRequest): `SaveRecurringRuleRequest`。中の項目は snake_case のまま渡す

**戻り値:** `CreateRecurringRuleResult`

**動作:**
- 合計金額は明細から計算します。
- ルールと予定は1つのトランザクションで保存します。

**エラー:**
- `account_required`: 費目に必要な口座が `NONE`（支出は出金元、収入は入金先、振替は両方が必要）
- `transfer_same_account`: 振替の出金元と入金先が同じ
- `recurring_period_out_of_range`: 期間が `get_recurring_period_limits` の範囲の外
- `recurring_holiday_shift_too_long`: 休日が続き、14日を超えてずらすことになる
- `validation`: そのほかの入力が正しくない

### get_recurring_period_limits

ルールに指定できる期間の範囲を返します。

**パラメータ:** なし

**戻り値:** `Value`：`first` と `last`（`YYYY-MM-DD`）を持つオブジェクト

**動作:**
- 祝日データがある年に限ります。

### list_recurring_rules

登録済みのルールを、残っている予定の件数を付けて返します。

**パラメータ:** なし

**戻り値:** `Vec<RecurringRuleSummary>`

### delete_recurring_rule

ルールを削除します。

**パラメータ:**
- `rule_id` (i64): ルールのID
- `cascade` (bool): `true` なら、まだ予定のままの入出金も削除する。`false` なら予定を残す

**戻り値:** なし

**動作:**
- 確定済みの入出金は、どちらの場合も残ります。

**エラー:**
- `not_found`: ルールがない

---

## 周期の指定

`period_interval` は間隔です（1〜999）。たとえば `MONTH` で 2 なら2か月ごとになります。

| `period_unit` | 必要な項目 |
|---------------|-----------|
| `DAY` | `anchor_date`（起点の日）。休日のずらしは使えない |
| `WEEK` | `day_of_week`（1=月 〜 7=日） |
| `MONTH` | `month_day_rule_type` |
| `YEAR` | `month_of_year`（1〜12）と `month_day_rule_type` |

| `month_day_rule_type` | 発生する日 |
|-----------------------|-----------|
| `DAY` | `day_of_month` の日。その日がない月は飛ばす |
| `DAY_OR_END` | `day_of_month` の日。その日がない月は月末 |
| `END` | 月末 |
| `NTH_WEEKDAY` | 第 `week_of_month` 週の `day_of_week` 曜日。5 は最終週 |

`holiday_shift_type` は、発生日が土日祝のときの動きです（0=ずらさない、1=直前の平日、2=直後の平日）。

---

## データ構造

### SaveRecurringRuleRequest

```rust
pub struct SaveRecurringRuleRequest {
    pub rule_name: Option<String>,
    pub period_unit: String,
    pub period_interval: u32,
    pub anchor_date: Option<String>,
    pub day_of_week: Option<u32>,
    pub month_day_rule_type: Option<String>,
    pub day_of_month: Option<u32>,
    pub week_of_month: Option<u32>,
    pub month_of_year: Option<u32>,
    pub holiday_shift_type: i32,
    pub start_date: String,
    pub end_date: String,
    pub shop_id: Option<i64>,
    pub category1_code: String,
    pub from_account_code: String,
    pub to_account_code: String,
    pub tax_rounding_type: i64,
    pub tax_included_type: i64,
    pub header_memo: Option<String>,
    pub detail: SaveRecurringRuleDetailRequest,
}
```

### SaveRecurringRuleDetailRequest

```rust
pub struct SaveRecurringRuleDetailRequest {
    pub category1_code: String,
    pub category2_code: Option<String>,
    pub category3_code: Option<String>,
    pub item_name: String,
    pub amount: i64,
    pub tax_amount: i64,
    pub tax_rate: i32,
    pub amount_including_tax: Option<i64>,
    pub product_id: Option<i64>,
    pub detail_memo: Option<String>,
}
```

### CreateRecurringRuleResult

```rust
pub struct CreateRecurringRuleResult {
    pub rule_id: i64,
    pub generated_count: usize,
    pub first_transaction_id: Option<i64>,
}
```

### RecurringRuleSummary

```rust
pub struct RecurringRuleSummary {
    pub rule_id: i64,
    pub rule_name: Option<String>,
    pub period_unit: String,
    pub period_interval: i64,
    pub start_date: String,
    pub end_date: String,
    pub total_amount: i64,
    pub holiday_shift_type: i32,
    pub occurrence_count: i64,
}
```

---

## 実装ファイル

- `src/commands/recurring.rs`
- `src/services/recurring.rs`
- `src/services/holiday.rs`
- `src/types/recurring.rs`
