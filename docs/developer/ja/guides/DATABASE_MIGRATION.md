# データベース移行ガイド

**最終更新**: 2026-12-31 JST

## 概要

テーブルの形を変えるときの手順です。KakeiBon には移行ツールや移行用の SQL ファイルはなく、アプリが起動のたびに `src/db.rs` の移行関数を実行して、既存のDBを今の形に合わせます。

テーブルの現在の形は [データベース設計](../design/DATABASE_DESIGN.md) にあります。

---

## 変更する場所

| 場所 | 役割 |
|------|------|
| `res/sql/dbaccess.sql` | 新しくDBを作るときの形。起動のたびに `CREATE TABLE IF NOT EXISTS` で実行される |
| `src/db.rs` | 既存のDBを今の形にする移行関数（`migrate_*`） |
| `src/lib.rs` | 移行関数を起動時に呼ぶ順番 |
| `src/sql_queries.rs` | 移行で使う SQL（`MIGRATE_*` などの定数） |
| `src/unit_tests/db.rs` | 移行のテスト |
| `docs/developer/{ja,en}/design/DATABASE_DESIGN*.md` | テーブルの説明 |

`dbaccess.sql` だけを変えると、新しくインストールした人にしか届きません。既存のDBのための移行を必ず `src/db.rs` に足します。

---

## 手順

### 1. 新しいDBの形を変える

`res/sql/dbaccess.sql` の `CREATE TABLE` を、変更後の形にします。

### 2. 移行関数を書く

`src/db.rs` に `migrate_<内容>` を足します。どの移行も、次を守ります。

- **何度実行しても同じ結果になる**: 起動のたびに呼ばれるので、済んでいれば何もしないようにします。列の有無は `pragma_table_info` で確かめます
- **新しいDBでも動く**: 新しいDBでは `dbaccess.sql` がすでに新しい形を作っています。そのときも何もせずに終わるようにします
- **失敗したら元に戻る**: 複数の手順はトランザクションにまとめます

列を足すだけなら `ALTER TABLE ... ADD COLUMN` で済みます。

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

制約（NOT NULL、外部キー、UNIQUE）を変えるには、SQLite ではテーブルを作り直します。新しい形のテーブルを作り、行を写し、古いテーブルを消して名前を変えます。作り直しの間は、その接続だけ外部キー制約を切り、終わったら成功でも失敗でも必ず戻します。`migrate_shops_user_id_cascade` が手本です。作り直すと古いテーブルのインデックスも消えるので、作り直し直す必要があります。

### 3. 起動時に呼ぶ

`src/lib.rs` の起動処理で、ほかの移行の後に呼びます。移行は書いた順に実行されるので、前の移行の結果を前提にできます。

### 4. テストを書く

`src/unit_tests/db.rs` に、少なくとも次を書きます。

- 古い形のDBが新しい形になり、行が残る
- 2回実行しても変わらない
- 新しいDBでは何もしない

古い形のテーブルを作る SQL は、`TEST_` で始まる定数として `src/sql_queries.rs` に置きます。

### 5. 資料を直す

`docs/developer/ja/design/DATABASE_DESIGN.md` と英語版の該当テーブルを直します。`docs-sync` の確認（`python3 .claude/skills/docs-sync/scripts/docs_check.py`）は、カラムの抜けや余りを見つけます。

---

## 関連ドキュメント

- [データベース設計](../design/DATABASE_DESIGN.md)
- [アーキテクチャ設計](../design/ARCHITECTURE.md)
