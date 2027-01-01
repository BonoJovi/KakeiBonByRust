# 集計API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

集計画面（aggregation*.html）とダッシュボード（dashboard.html）が使うコマンドです。どのコマンドも `AggregationResult` の配列を、金額の大きい順に返します。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## 集計API一覧

### get_monthly_aggregation

1か月分を集計します。

**パラメータ:**
- `year` (i32): 年
- `month` (u32): 月（1〜12）
- `group_by` (String): 集計軸（[下の表](#集計軸)）
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`

**戻り値:** `Vec<AggregationResult>`

**動作:**
- 期間は、ユーザーの起算日と休日のずらしの設定に従います（`get_monthly_period_bounds` と同じ）。

### get_monthly_aggregation_by_category

費目で絞り込んで1か月分を集計します。今の画面からは使っていません。

**パラメータ:**
- `year` (i32): 年
- `month` (u32): 月（1〜12）
- `group_by` (String): 集計軸（[下の表](#集計軸)）
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (`Option<String>`): 中分類コード
- `category3_code` (`Option<String>`): 小分類コード。中分類も指定したときだけ使う
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`

**戻り値:** `Vec<AggregationResult>`

### get_daily_aggregation

1日分を集計します。

**パラメータ:**
- `date` (String): 日付（`YYYY-MM-DD`）
- `group_by` (String): 集計軸（[下の表](#集計軸)）
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`

**戻り値:** `Vec<AggregationResult>`

### get_weekly_aggregation

年と週番号で1週間分を集計します。今の画面からは使っていません。

**パラメータ:**
- `year` (i32): 年
- `week` (u32): ISO 8601 の週番号（1〜53）
- `week_start` (String): 週の始まり（`sunday` / `monday`）
- `group_by` (String): 集計軸（[下の表](#集計軸)）
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`

**戻り値:** `Vec<AggregationResult>`

**動作:**
- 日曜始まりのときは、同じ番号の週が1日早く始まります。その年にない週番号はエラーです。

### get_weekly_aggregation_by_date

指定した日を含む1週間分を集計します。

**パラメータ:**
- `reference_date` (String): 週に含まれる日（`YYYY-MM-DD`）
- `week_start` (String): 週の始まり（`sunday` / `monday`）
- `group_by` (String): 集計軸（[下の表](#集計軸)）
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`

**戻り値:** `Vec<AggregationResult>`

### get_period_aggregation

任意の期間を集計します。

**パラメータ:**
- `start_date` (String): 開始日（`YYYY-MM-DD`）。この日を含む
- `end_date` (String): 終了日（`YYYY-MM-DD`）。この日を含む
- `group_by` (String): 集計軸（[下の表](#集計軸)）
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`

**戻り値:** `Vec<AggregationResult>`

**動作:**
- 開始日が終了日より後ならエラーです。

### get_yearly_aggregation

1年分を集計します。

**パラメータ:**
- `year` (i32): 年（1900〜2100）
- `group_by` (String): 集計軸（[下の表](#集計軸)）
- `include_scheduled` (`Option<bool>`): `true` なら予定も含める。省略時は `false`

**戻り値:** `Vec<AggregationResult>`

**動作:**
- 期間は、ユーザーの年次の起算月と起算日に従います。

---

## 集計軸

`group_by` に指定できる値です。

| 値 | まとめる単位 |
|----|------------|
| `category1` | 大分類 |
| `category2` | 中分類 |
| `category3` | 小分類 |
| `account` | 口座 |
| `shop` | 店舗 |
| `product` | 商品 |
| `date` | 日付 |

## 集計の決まり

- 支出はマイナス、収入はプラスで数えます。振替は0ですが、口座別では出金元がマイナス、入金先がプラスになります。
- キャンセルした支出とその返金は、どの集計にも入りません。
- 中分類・小分類・商品別は明細から計算します。明細のない入出金は、ヘッダーの合計を「明細なし」としてまとめます。
- 名前は現在の表示言語です。指定なしの口座・店舗・商品は `group_name` が空文字になり、画面側で「指定なし」と表示します。

## エラー

このAPIのエラーは `ApiError` ではなく文字列です（例: `"Invalid group_by value: ..."`）。画面では `aggregation-common.js` が表示言語の文に置き換えます。

---

## データ構造

### AggregationResult

```rust
pub struct AggregationResult {
    pub group_key: String,
    pub group_name: String,
    pub total_amount: i64,
    pub count: i64,
    pub avg_amount: i64,
}
```

---

## 実装ファイル

- `src/commands/aggregation.rs`
- `src/services/aggregation.rs`
- `src/services/period.rs`
- `src/types/aggregation.rs`
