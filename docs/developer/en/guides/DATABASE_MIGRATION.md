# Database Migration Guide

**Last Updated**: 2026-12-31 JST

## Overview

How to change a table. KakeiBon has no migration tool and no migration SQL files: at every start the app runs the migration functions in `src/db.rs`, which bring an existing database up to date.

The current tables are described in the [database design](../design/DATABASE_DESIGN_en.md).

---

## Where to change

| Location | Role |
|----------|------|
| `res/sql/dbaccess.sql` | The shape of a new database. Runs at every start with `CREATE TABLE IF NOT EXISTS` |
| `src/db.rs` | Migration functions (`migrate_*`) for existing databases |
| `src/lib.rs` | The order in which startup calls them |
| `src/sql_queries.rs` | SQL used by migrations (`MIGRATE_*` and similar constants) |
| `src/unit_tests/db.rs` | Migration tests |
| `docs/developer/{ja,en}/design/DATABASE_DESIGN*.md` | Table descriptions |

A change to `dbaccess.sql` alone only reaches new installations. Always add a migration for existing databases to `src/db.rs`.

---

## Steps

### 1. Change the shape of new databases

Update the `CREATE TABLE` in `res/sql/dbaccess.sql`.

### 2. Write the migration

Add `migrate_<what>` to `src/db.rs`. Every migration must:

- **Give the same result when run again**: it runs at every start, so it must do nothing once done. Check for a column with `pragma_table_info`
- **Work on a new database**: there `dbaccess.sql` has already created the new shape, and the migration must simply finish
- **Leave nothing half done**: put several steps in one transaction

Adding a column only needs `ALTER TABLE ... ADD COLUMN`.

```rust
let has_column: i64 = sqlx::query_scalar(sql_queries::CHECK_xxx_HAS_COLUMN)
    .fetch_one(&self.pool)
    .await?;
if has_column == 0 {
    sqlx::query(sql_queries::MIGRATE_xxx_ADD_COLUMN)
        .execute(&self.pool)
        .await?;
}
```

Changing a constraint (NOT NULL, foreign key, UNIQUE) means rebuilding the table in SQLite: create a table of the new shape, copy the rows, drop the old table and rename the new one. During the rebuild, switch foreign keys off on that connection only, and always switch them back on, whether the rebuild worked or not. `migrate_shops_user_id_cascade` is the model to follow. The rebuild drops the old table's indexes, so create them again.

### 3. Call it at startup

Call it from the startup code in `src/lib.rs`, after the other migrations. They run in the order written, so a migration can rely on the ones before it.

### 4. Write tests

In `src/unit_tests/db.rs`, test at least that:

- an old-shaped database gets the new shape and keeps its rows
- a second run changes nothing
- a new database is left alone

Put the SQL that creates the old shape in `src/sql_queries.rs` as a constant starting with `TEST_`.

### 5. Update the documents

Update the table in `docs/developer/en/design/DATABASE_DESIGN_en.md` and the Japanese version. The `docs-sync` check (`python3 .claude/skills/docs-sync/scripts/docs_check.py`) finds missing and extra columns.

---

## Related documents

- [Database design](../design/DATABASE_DESIGN_en.md)
- [Architecture design](../design/ARCHITECTURE_en.md)
