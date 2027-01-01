# I18N Resource Management

## Critical: RESOURCE_ID Conflicts

`INSERT OR IGNORE` silently skips duplicate IDs. **Always check MAX ID first.**

A reused RESOURCE_ID or a second row for the same key + language also fails `cargo test` (`should_seed_each_resource_id_and_key_once_when_dbaccess_sql_is_read`).

To change the wording of an existing key, edit its row in `res/sql/dbaccess.sql`: at startup the i18n rows run as an upsert, so existing databases get the new text too (latent-audit L33). Do not add a second row for the key.

```bash
grep -oP '(^\(|VALUES \()\K[0-9]+' res/sql/dbaccess.sql | sort -n | tail -1
```

## Adding Resources

1. Check current MAX RESOURCE_ID
2. Use `MAX_ID + 1` as starting ID
3. Add the `ja` and `en` rows to `res/sql/dbaccess.sql` only. The app does not read the root `sql/` folder (`sql/init/i18n/` is an old copy), so rows placed there have no effect
4. Or use the `/i18n-add` skill, which does these steps

## Key Naming

Pattern: `<category>.<specific_key>`

Categories: `menu.*`, `common.*`, `user_mgmt.*`, `account_mgmt.*`, `category_mgmt.*`, `shop_mgmt.*`, `manufacturer_mgmt.*`, `product_mgmt.*`, `transaction_mgmt.*`, `aggregation.*`

## ID Allocation

| Range | Category |
|-------|----------|
| 1-726 | Core (User, Category, Settings) |
| 727-852 | Account/Transaction |
| 853-906 | Manufacturer/Product |
| 907-920 | Common (IS_DISABLED) |
| 921-950 | Shop |
| 951-2068 | Transaction details, dashboard |
| 2069-2086 | Aggregation errors, scheduled |
| 2087 onward | Allocated in order as features were added (recurring rules, cancellations, maintenance, and so on) |

New IDs always start at the current maximum + 1 (the command above); the ranges are history, not reservations.

## DB Init Flow

`src/db.rs` runs `res/sql/dbaccess.sql` at every start: tables are created if missing, and i18n rows are upserted, so new and changed texts reach existing databases.

## Verify

```bash
sqlite3 ~/.kakeibon/KakeiBonCommon.sqlite3 "SELECT COUNT(*), MAX(RESOURCE_ID) FROM I18N_RESOURCES;"
```
