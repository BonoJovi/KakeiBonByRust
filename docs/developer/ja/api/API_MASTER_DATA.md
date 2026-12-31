# マスタデータ管理API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

店舗・メーカー・商品の管理画面（shop-management.html、manufacturer-management.html、product-management.html）が使うコマンドです。扱えるのは自分のデータだけです。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## 店舗管理API

### get_shops

店舗の一覧を返します。

**パラメータ:**
- `include_disabled` (bool): `true` なら無効のものも含める

**戻り値:** `Vec<Shop>`

### add_shop

店舗を追加します。

**パラメータ:**
- `shop_name` (String): 店舗名（128文字以内）
- `memo` (`Option<String>`): メモ（1000文字以内）
- `is_disabled` (`Option<i64>`): 0=有効、1=無効。省略時は 0

**戻り値:** `String`：`"Shop added successfully"`

**エラー:**
- `duplicate_name`: 同じ名前の店舗がある（無効のものも含む）

### update_shop

店舗の内容を変えます。

**パラメータ:**
- `shop_id` (i64): 店舗ID
- `shop_name` (String): 店舗名（128文字以内）
- `memo` (`Option<String>`): メモ（1000文字以内）
- `display_order` (i64): 表示順
- `is_disabled` (i64): 0=有効、1=無効

**戻り値:** `String`：`"Shop updated successfully"`

**エラー:**
- `duplicate_name`: 同じ名前の店舗がある（無効のものも含む）
- `not_found`: 店舗がない

### delete_shop

店舗を削除します。

**パラメータ:**
- `shop_id` (i64): 店舗ID

**戻り値:** `String`：`"Shop deleted successfully"`

**動作:**
- 物理削除です。使用中の店舗は消せないので、代わりに無効にします。

**エラー:**
- `in_use`: 入出金または繰り返し予定で使っている
- `not_found`: 店舗がない

---

## メーカー管理API

### get_manufacturers

メーカーの一覧を返します。

**パラメータ:**
- `include_disabled` (bool): `true` なら無効のものも含める

**戻り値:** `Vec<Manufacturer>`

### add_manufacturer

メーカーを追加します。

**パラメータ:**
- `manufacturer_name` (String): メーカー名（128文字以内）
- `memo` (`Option<String>`): メモ（1000文字以内）
- `is_disabled` (`Option<i64>`): 0=有効、1=無効。省略時は 0

**戻り値:** `String`：`"Manufacturer added successfully"`

**エラー:**
- `duplicate_name`: 同じ名前のメーカーがある（無効のものも含む）

### update_manufacturer

メーカーの内容を変えます。

**パラメータ:**
- `manufacturer_id` (i64): メーカーID
- `manufacturer_name` (String): メーカー名（128文字以内）
- `memo` (`Option<String>`): メモ（1000文字以内）
- `display_order` (i64): 表示順
- `is_disabled` (i64): 0=有効、1=無効

**戻り値:** `String`：`"Manufacturer updated successfully"`

**エラー:**
- `duplicate_name`: 同じ名前のメーカーがある（無効のものも含む）
- `not_found`: メーカーがない

### delete_manufacturer

メーカーを削除します。

**パラメータ:**
- `manufacturer_id` (i64): メーカーID

**戻り値:** `String`：`"Manufacturer deleted successfully"`

**動作:**
- 物理削除です。使用中のメーカーは消せないので、代わりに無効にします。

**エラー:**
- `in_use`: 商品（無効のものも含む）が参照している
- `not_found`: メーカーがない

---

## 商品管理API

### get_products

商品の一覧を返します。

**パラメータ:**
- `include_disabled` (bool): `true` なら無効のものも含める

**戻り値:** `Vec<Product>`

### add_product

商品を追加します。

**パラメータ:**
- `product_name` (String): 商品名（128文字以内）
- `manufacturer_id` (`Option<i64>`): メーカーID。`null` ならメーカーなし
- `memo` (`Option<String>`): メモ（1000文字以内）
- `is_disabled` (`Option<i64>`): 0=有効、1=無効。省略時は 0

**戻り値:** `String`：`"Product added successfully"`

**エラー:**
- `duplicate_name`: 同じ名前の商品がある（無効のものも含む）
- `manufacturer_not_found`: メーカーがない、または自分のものではない

### update_product

商品の内容を変えます。

**パラメータ:**
- `product_id` (i64): 商品ID
- `product_name` (String): 商品名（128文字以内）
- `manufacturer_id` (`Option<i64>`): メーカーID。`null` ならメーカーなし
- `memo` (`Option<String>`): メモ（1000文字以内）
- `display_order` (i64): 表示順
- `is_disabled` (i64): 0=有効、1=無効

**戻り値:** `String`：`"Product updated successfully"`

**エラー:**
- `duplicate_name`: 同じ名前の商品がある（無効のものも含む）
- `not_found`: 商品がない
- `manufacturer_not_found`: メーカーがない、または自分のものではない

### delete_product

商品を削除します。

**パラメータ:**
- `product_id` (i64): 商品ID

**戻り値:** `String`：`"Product deleted successfully"`

**動作:**
- 物理削除です。使用中の商品は消せないので、代わりに無効にします。

**エラー:**
- `in_use`: 入出金の明細で使っている
- `not_found`: 商品がない

### search_products_by_name

明細の品名欄に出す商品の候補を返します。

**パラメータ:**
- `query` (String): 品名の一部。空なら全商品が対象
- `category1_code` (`Option<String>`): 入力中の明細の大分類
- `category2_code` (`Option<String>`): 入力中の明細の中分類
- `category3_code` (`Option<String>`): 入力中の明細の小分類

**戻り値:** `Vec<Product>`：最大20件

**動作:**
- 費目は並び順だけに使います。同じ費目で使った商品、ほかで使った商品（どちらも新しい順）、未使用の商品（名前順）の順に並びます。
- `%` と `_` もそのままの文字として探します。

---

## データ構造

### Shop

```rust
pub struct Shop {
    pub shop_id: i64,
    pub user_id: i64,
    pub shop_name: String,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### Manufacturer

```rust
pub struct Manufacturer {
    pub manufacturer_id: i64,
    pub user_id: i64,
    pub manufacturer_name: String,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

### Product

```rust
pub struct Product {
    pub product_id: i64,
    pub user_id: i64,
    pub product_name: String,
    pub manufacturer_id: Option<i64>,
    pub manufacturer_name: Option<String>,
    pub memo: Option<String>,
    pub display_order: i64,
    pub is_disabled: i64,
    pub entry_dt: String,
    pub update_dt: Option<String>,
}
```

---

## 実装ファイル

- `src/commands/manufacturer.rs`
- `src/commands/product.rs`
- `src/commands/shop.rs`
- `src/services/master_data.rs`
- `src/services/shop.rs`
- `src/services/manufacturer.rs`
- `src/services/product.rs`
- `src/types/shop.rs`
- `src/types/manufacturer.rs`
- `src/types/product.rs`
