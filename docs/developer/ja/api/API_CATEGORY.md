# 費目管理API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

費目管理画面（category-management.html）が使うコマンドです。費目は大分類・中分類・小分類の3階層で、ログイン中のユーザーのものだけを扱います。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## 費目ツリー取得API

### get_category_tree_with_lang

表示中の費目をツリーで返します。

**パラメータ:**
- `lang_code` (String): 名前の言語（`ja` / `en`）

**戻り値:** `Value`：[費目ツリー](#費目ツリー) の配列

### get_category_tree_all_with_lang

非表示の費目も含めてツリーで返します。

**パラメータ:**
- `lang_code` (String): 名前の言語（`ja` / `en`）

**戻り値:** `Value`：[費目ツリー](#費目ツリー) の配列。中分類と小分類に `is_disabled` が付く

---

## 中分類管理API

### add_category2

中分類を追加します。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `name_ja` (String): 日本語名（128文字以内）
- `name_en` (String): 英語名（128文字以内）

**戻り値:** `String`：新しいコード（例: `C2_E_21`）

**エラー:**
- `duplicate_name`: 同じ親の下に同じ名前がある（日本語名・英語名のどちらか）
- `not_found`: 対象の費目がない

### get_category2_for_edit

編集用に中分類の日本語名と英語名を返します。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード

**戻り値:** `CategoryForEdit`

**エラー:**
- `not_found`: 対象の費目がない

### update_category2

中分類の名前を変えます。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `name_ja` (String): 日本語名（128文字以内）
- `name_en` (String): 英語名（128文字以内）

**戻り値:** なし

**エラー:**
- `duplicate_name`: 同じ親の下に同じ名前がある（日本語名・英語名のどちらか）
- `not_found`: 対象の費目がない

### move_category2_up

中分類を1つ上へ動かします。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード

**戻り値:** なし

**動作:**
- 表示中の隣の費目と入れ替えます。端にあるときは何もしません。

**エラー:**
- `not_found`: 対象の費目がない

### move_category2_down

中分類を1つ下へ動かします。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード

**戻り値:** なし

**動作:**
- 表示中の隣の費目と入れ替えます。端にあるときは何もしません。

**エラー:**
- `not_found`: 対象の費目がない

### disable_category2

中分類と、その下の小分類をすべて非表示にします。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード

**戻り値:** なし

**エラー:**
- `not_found`: 対象の費目がない

### enable_category2

非表示の中分類を再び表示します。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード

**戻り値:** なし

**動作:**
- 下の小分類もすべて表示に戻ります。中分類より前に個別に隠した小分類も含みます。
- すでに表示中なら何もしません。

**エラー:**
- `not_found`: 対象の費目がない

---

## 小分類管理API

### add_category3

小分類を追加します。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `name_ja` (String): 日本語名（128文字以内）
- `name_en` (String): 英語名（128文字以内）

**戻り値:** `String`：新しいコード（例: `C3_E_1_12`）

**エラー:**
- `duplicate_name`: 同じ親の下に同じ名前がある（日本語名・英語名のどちらか）
- `not_found`: 対象の費目がない

### get_category3_for_edit

編集用に小分類の日本語名と英語名を返します。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `category3_code` (String): 小分類コード

**戻り値:** `CategoryForEdit`

**エラー:**
- `not_found`: 対象の費目がない

### update_category3

小分類の名前を変えます。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `category3_code` (String): 小分類コード
- `name_ja` (String): 日本語名（128文字以内）
- `name_en` (String): 英語名（128文字以内）

**戻り値:** なし

**エラー:**
- `duplicate_name`: 同じ親の下に同じ名前がある（日本語名・英語名のどちらか）
- `not_found`: 対象の費目がない

### move_category3_up

小分類を1つ上へ動かします。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `category3_code` (String): 小分類コード

**戻り値:** なし

**動作:**
- 表示中の隣の費目と入れ替えます。端にあるときは何もしません。

**エラー:**
- `not_found`: 対象の費目がない

### move_category3_down

小分類を1つ下へ動かします。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `category3_code` (String): 小分類コード

**戻り値:** なし

**動作:**
- 表示中の隣の費目と入れ替えます。端にあるときは何もしません。

**エラー:**
- `not_found`: 対象の費目がない

### disable_category3

小分類を非表示にします。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `category3_code` (String): 小分類コード

**戻り値:** なし

**エラー:**
- `not_found`: 対象の費目がない

### enable_category3

非表示の小分類を再び表示します。

**パラメータ:**
- `category1_code` (String): 大分類コード（`EXPENSE` / `INCOME` / `TRANSFER`）
- `category2_code` (String): 中分類コード
- `category3_code` (String): 小分類コード

**戻り値:** なし

**エラー:**
- `not_found`: 対象の費目がない

---

## 費目ツリー

大分類が並び、それぞれの `children` に中分類、その `children` に小分類が入ります。

```javascript
[{
    category1: { category1_code: "EXPENSE", category1_name_i18n: "支出", display_order: 1 },
    children: [{
        category2: { category2_code: "C2_E_1", category2_name_i18n: "食費", display_order: 1 },
        children: [
            { category3_code: "C3_E_1_1", category3_name_i18n: "...", display_order: 1 }
        ]
    }]
}]
```

大分類は `EXPENSE`（支出）、`INCOME`（収入）、`TRANSFER`（振替）の3つに固定で、追加・変更・削除はできません。費目を物理削除するコマンドはなく、使わない費目は非表示にします。

---

## データ構造

### CategoryForEdit

```rust
pub struct CategoryForEdit {
    pub code: String,
    pub name_ja: String,
    pub name_en: String,
}
```

---

## 実装ファイル

- `src/commands/category.rs`
- `src/services/category.rs`
- `res/sql/default_categories_seed.sql`
- `src/types/category.rs`
