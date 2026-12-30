# Master Data Management API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the shop, manufacturer and product screens (shop-management.html, manufacturer-management.html, product-management.html). Everyone works only on their own data.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## Shop API

### get_shops

Lists the shops.

**Parameters:**
- `include_disabled` (bool): `true` also returns disabled ones

**Returns:** `Vec<Shop>`

### add_shop

Adds a shop.

**Parameters:**
- `shop_name` (String): Shop name (128 characters or less)
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `is_disabled` (`Option<i64>`): 0=enabled, 1=disabled. Defaults to 0

**Returns:** `String`: `"Shop added successfully"`

**Errors:**
- `duplicate_name`: Another shop already has that name, enabled or disabled

### update_shop

Changes a shop.

**Parameters:**
- `shop_id` (i64): Shop id
- `shop_name` (String): Shop name (128 characters or less)
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `display_order` (i64): Display order
- `is_disabled` (i64): 0=enabled, 1=disabled

**Returns:** `String`: `"Shop updated successfully"`

**Errors:**
- `duplicate_name`: Another shop already has that name, enabled or disabled
- `not_found`: No such shop

### delete_shop

Deletes a shop.

**Parameters:**
- `shop_id` (i64): Shop id

**Returns:** `String`: `"Shop deleted successfully"`

**Behavior:**
- The row is really removed. A shop in use cannot be deleted, so disable it instead.

**Errors:**
- `in_use`: A transaction or recurring rule uses it
- `not_found`: No such shop

---

## Manufacturer API

### get_manufacturers

Lists the manufacturers.

**Parameters:**
- `include_disabled` (bool): `true` also returns disabled ones

**Returns:** `Vec<Manufacturer>`

### add_manufacturer

Adds a manufacturer.

**Parameters:**
- `manufacturer_name` (String): Manufacturer name (128 characters or less)
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `is_disabled` (`Option<i64>`): 0=enabled, 1=disabled. Defaults to 0

**Returns:** `String`: `"Manufacturer added successfully"`

**Errors:**
- `duplicate_name`: Another manufacturer already has that name, enabled or disabled

### update_manufacturer

Changes a manufacturer.

**Parameters:**
- `manufacturer_id` (i64): Manufacturer id
- `manufacturer_name` (String): Manufacturer name (128 characters or less)
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `display_order` (i64): Display order
- `is_disabled` (i64): 0=enabled, 1=disabled

**Returns:** `String`: `"Manufacturer updated successfully"`

**Errors:**
- `duplicate_name`: Another manufacturer already has that name, enabled or disabled
- `not_found`: No such manufacturer

### delete_manufacturer

Deletes a manufacturer.

**Parameters:**
- `manufacturer_id` (i64): Manufacturer id

**Returns:** `String`: `"Manufacturer deleted successfully"`

**Behavior:**
- The row is really removed. A manufacturer in use cannot be deleted, so disable it instead.

**Errors:**
- `in_use`: A product, enabled or disabled, refers to it
- `not_found`: No such manufacturer

---

## Product API

### get_products

Lists the products.

**Parameters:**
- `include_disabled` (bool): `true` also returns disabled ones

**Returns:** `Vec<Product>`

### add_product

Adds a product.

**Parameters:**
- `product_name` (String): Product name (128 characters or less)
- `manufacturer_id` (`Option<i64>`): Manufacturer id. `null` for none
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `is_disabled` (`Option<i64>`): 0=enabled, 1=disabled. Defaults to 0

**Returns:** `String`: `"Product added successfully"`

**Errors:**
- `duplicate_name`: Another product already has that name, enabled or disabled
- `manufacturer_not_found`: The manufacturer does not exist or is not yours

### update_product

Changes a product.

**Parameters:**
- `product_id` (i64): Product id
- `product_name` (String): Product name (128 characters or less)
- `manufacturer_id` (`Option<i64>`): Manufacturer id. `null` for none
- `memo` (`Option<String>`): Memo (1000 characters or less)
- `display_order` (i64): Display order
- `is_disabled` (i64): 0=enabled, 1=disabled

**Returns:** `String`: `"Product updated successfully"`

**Errors:**
- `duplicate_name`: Another product already has that name, enabled or disabled
- `not_found`: No such product
- `manufacturer_not_found`: The manufacturer does not exist or is not yours

### delete_product

Deletes a product.

**Parameters:**
- `product_id` (i64): Product id

**Returns:** `String`: `"Product deleted successfully"`

**Behavior:**
- The row is really removed. A product in use cannot be deleted, so disable it instead.

**Errors:**
- `in_use`: A transaction detail uses it
- `not_found`: No such product

### search_products_by_name

Returns product suggestions for the item name of a detail.

**Parameters:**
- `query` (String): Part of the name. Empty matches every product
- `category1_code` (`Option<String>`): Category 1 of the detail being entered
- `category2_code` (`Option<String>`): Category 2 of the detail being entered
- `category3_code` (`Option<String>`): Category 3 of the detail being entered

**Returns:** `Vec<Product>`: At most 20 entries

**Behavior:**
- The categories only affect the order: products used in the same category, then other used products (both by most recent use), then unused ones by name.
- `%` and `_` match literally.

---

## Data structures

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

## Implementation files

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
