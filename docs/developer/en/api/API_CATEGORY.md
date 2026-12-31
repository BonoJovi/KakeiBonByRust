# Category Management API Reference

**Last Updated**: 2026-12-31 JST

## Overview

Commands used by the category management screen (category-management.html). Categories have three levels, and every command works on the logged-in user's own categories.

See the [Common API](./API_COMMON.md) for how to pass arguments and for the error format.

---

## Category tree API

### get_category_tree_with_lang

Returns the visible categories as a tree.

**Parameters:**
- `lang_code` (String): Language of the names (`ja` / `en`)

**Returns:** `Value`: Array of [category tree](#category-tree) nodes

### get_category_tree_all_with_lang

Returns the tree including hidden categories.

**Parameters:**
- `lang_code` (String): Language of the names (`ja` / `en`)

**Returns:** `Value`: Array of [category tree](#category-tree) nodes. Category 2 and 3 also have `is_disabled`

---

## Category 2 API

### add_category2

Adds a category 2.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `name_ja` (String): Japanese name (128 characters or less)
- `name_en` (String): English name (128 characters or less)

**Returns:** `String`: New code (e.g. `C2_E_21`)

**Errors:**
- `duplicate_name`: The same parent already has that Japanese or English name
- `not_found`: No such category

### get_category2_for_edit

Returns the Japanese and English names of a category 2 for editing.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code

**Returns:** `CategoryForEdit`

**Errors:**
- `not_found`: No such category

### update_category2

Renames a category 2.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `name_ja` (String): Japanese name (128 characters or less)
- `name_en` (String): English name (128 characters or less)

**Returns:** None

**Errors:**
- `duplicate_name`: The same parent already has that Japanese or English name
- `not_found`: No such category

### move_category2_up

Moves a category 2 up.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code

**Returns:** None

**Behavior:**
- Swaps with the nearest visible sibling. Does nothing at the end of the list.

**Errors:**
- `not_found`: No such category

### move_category2_down

Moves a category 2 down.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code

**Returns:** None

**Behavior:**
- Swaps with the nearest visible sibling. Does nothing at the end of the list.

**Errors:**
- `not_found`: No such category

### disable_category2

Hides a category 2 and every category 3 under it.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code

**Returns:** None

**Errors:**
- `not_found`: No such category

### enable_category2

Shows a hidden category 2 again.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code

**Returns:** None

**Behavior:**
- Every category 3 under it is shown again too, including one that was hidden on its own earlier.
- Does nothing when it is already visible.

**Errors:**
- `not_found`: No such category

---

## Category 3 API

### add_category3

Adds a category 3.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `name_ja` (String): Japanese name (128 characters or less)
- `name_en` (String): English name (128 characters or less)

**Returns:** `String`: New code (e.g. `C3_E_1_12`)

**Errors:**
- `duplicate_name`: The same parent already has that Japanese or English name
- `not_found`: No such category

### get_category3_for_edit

Returns the Japanese and English names of a category 3 for editing.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `category3_code` (String): Category 3 code

**Returns:** `CategoryForEdit`

**Errors:**
- `not_found`: No such category

### update_category3

Renames a category 3.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `category3_code` (String): Category 3 code
- `name_ja` (String): Japanese name (128 characters or less)
- `name_en` (String): English name (128 characters or less)

**Returns:** None

**Errors:**
- `duplicate_name`: The same parent already has that Japanese or English name
- `not_found`: No such category

### move_category3_up

Moves a category 3 up.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `category3_code` (String): Category 3 code

**Returns:** None

**Behavior:**
- Swaps with the nearest visible sibling. Does nothing at the end of the list.

**Errors:**
- `not_found`: No such category

### move_category3_down

Moves a category 3 down.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `category3_code` (String): Category 3 code

**Returns:** None

**Behavior:**
- Swaps with the nearest visible sibling. Does nothing at the end of the list.

**Errors:**
- `not_found`: No such category

### disable_category3

Hides a category 3.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `category3_code` (String): Category 3 code

**Returns:** None

**Errors:**
- `not_found`: No such category

### enable_category3

Shows a hidden category 3 again.

**Parameters:**
- `category1_code` (String): Category 1 code (`EXPENSE` / `INCOME` / `TRANSFER`)
- `category2_code` (String): Category 2 code
- `category3_code` (String): Category 3 code

**Returns:** None

**Errors:**
- `not_found`: No such category

---

## Category tree

The array holds category 1 nodes. The `children` of each one are category 2 nodes, whose `children` are category 3 entries.

```javascript
[{
    category1: { category1_code: "EXPENSE", category1_name_i18n: "Expense", display_order: 1 },
    children: [{
        category2: { category2_code: "C2_E_1", category2_name_i18n: "Food", display_order: 1 },
        children: [
            { category3_code: "C3_E_1_1", category3_name_i18n: "...", display_order: 1 }
        ]
    }]
}]
```

Category 1 is fixed to `EXPENSE`, `INCOME` and `TRANSFER`, which cannot be added, changed or deleted. No command deletes a category: hide the ones you do not use.

---

## Data structures

### CategoryForEdit

```rust
pub struct CategoryForEdit {
    pub code: String,
    pub name_ja: String,
    pub name_en: String,
}
```

---

## Implementation files

- `src/commands/category.rs`
- `src/services/category.rs`
- `res/sql/default_categories_seed.sql`
- `src/types/category.rs`
