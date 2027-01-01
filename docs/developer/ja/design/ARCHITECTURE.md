# アーキテクチャ設計

**最終更新**: 2026-12-31 JST

## 概要

KakeiBon は Tauri v2 のデスクトップアプリです。画面は HTML と素の JavaScript（ES モジュール）、処理は Rust、データは SQLite のファイル1つに保存します。ネットワークは使わず、すべて手元のPCで動きます。

ファイルごとの役割は [プロジェクト構成](../../../../.ai-context/architecture/PROJECT_STRUCTURE.md)、コマンドは [APIリファレンス](../api/API_COMMON.md)、テーブルは [データベース設計](./DATABASE_DESIGN.md) にあります。

---

## 層の構成

```
画面        res/*.html, res/js/*.js
              │ invoke('コマンド名', { 引数 })   Tauri IPC
コマンド    src/commands/<分野>.rs     セッションと権限を確かめ、サービスを呼ぶ
              │
サービス    src/services/<分野>.rs     業務ルール。SQL は src/sql_queries.rs から使う
              │ sqlx
データ      ~/.kakeibon/KakeiBonCommon.sqlite3（共通）と users/<USER_ID>.sqlite3（ユーザーごと、暗号化）
```

| 層 | 決まり |
|----|--------|
| 画面 | 1画面に HTML 1つ。共通部品（メニュー、モーダル、文言）は `res/js/` の共有モジュール。入力チェックはバックエンドと同じ内容で行う |
| コマンド | ユーザーは引数ではなくセッションから取る（`commands::get_session_user_id`）。管理者専用のものはここで役割を確かめる |
| サービス | 1分野1ファイル。大きいものは `services/<分野>/` に分ける。データ構造は `src/types/`、定数は `src/consts.rs` |
| データ | SQL はすべて `src/sql_queries.rs` に置き、プリペアドステートメントで実行する |

---

## 起動の流れ

`src/lib.rs` の `run` が次の順に進めます。

1. データベースに接続する（WAL、接続ごとに外部キー制約を有効化）
2. `res/sql/dbaccess.sql` を実行し、テーブルと初期データを用意する
3. `src/db.rs` の移行を順に実行する（既存のDBを今の形に合わせる）
4. サービスを作り、`AppState` にまとめる
5. コマンドを `generate_handler!` で登録し、ログイン画面（`index.html`）を開く

テーブルと移行の詳細は [データベース設計](./DATABASE_DESIGN.md#起動時の流れ) を見てください。

---

## 認証とセッション

- ユーザーは管理者1人と一般ユーザーです。ユーザーがいないときは管理者の登録画面、一般ユーザーがいないときは一般ユーザーの登録画面になります
- パスワードは16文字以上で、Argon2id のハッシュだけを保存します
- ログイン中のユーザーはメモリ上の `SessionState` に持ちます。アプリを閉じると消え、時間切れはありません
- 画面をまたぐ一時的な状態（戻り先の画面、選択中の大分類、入力途中のモーダル）もセッションに置きます

---

## エラーの扱い

- 多くのコマンドは、失敗すると `ApiError { code, message, entity }` を返します（`src/api_error.rs`）。画面は `code` を見て、表示言語の文を選びます
- セッション、国際化、設定、集計などの一部のコマンドは文字列のエラーを返します
- 本番コードでは `unwrap()` を使わず、`Result` でエラーを返します

コードの一覧は [共通API](../api/API_COMMON.md#エラーの形) にあります。

---

## 国際化

- 画面の文言は `I18N_RESOURCES` テーブルにあり、`res/sql/dbaccess.sql` から毎回の起動で反映されます
- 画面は `i18n.js` で今の言語の文言をまとめて読み、`data-i18n` 属性の要素を書き換えます。言語を切り替えると、表示中の一覧も作り直します
- 費目名は `CATEGORY*_I18N` にユーザーごと・言語ごとに持ちます
- 言語とフォントサイズは `~/.kakeibon/KakeiBon.json` に保存します

---

## セキュリティ

| 対象 | 方法 |
|------|------|
| パスワード | Argon2id でハッシュ化 |
| データファイルの暗号化 | ユーザーごとのファイルを SQLCipher で暗号化。鍵はユーザーごとの乱数で、パスワードで包んだものと管理者の公開鍵で封をしたものだけを共通ファイルに保存する。詳しくは[セキュリティ設計](../../../design/SECURITY_DESIGN.md#データファイルの暗号化) |
| 項目の暗号化 | 旧方式。`ENCRYPTED_FIELDS` に登録する仕組みだが登録はなく、撤去する予定 |
| SQL | プリペアドステートメントのみ |
| データの分離 | すべての検索・更新を `USER_ID` で絞る |
| 画面 | ユーザーの入力を表示するときは HTML をエスケープする（`escape-html.js`） |

詳しくは [セキュリティ設計](../../../design/SECURITY_DESIGN.md) を見てください。

---

## テストと自動チェック

| 種類 | 場所 | 実行 |
|------|------|------|
| Rust の単体テスト | 各モジュールの横の `unit_tests/` | `cargo test` |
| 画面のテスト | `tests/frontend/`（Jest。`pages/` は本物の画面を読み込む） | `cd tests/frontend && npm test` |
| プロジェクトの決まり | `tests/frontend/project-rules.test.js` | Jest と一緒に実行 |
| 資料とコードの一致 | `.claude/skills/docs-sync/` | `python3 .claude/skills/docs-sync/scripts/docs_check.py` |

GitHub Actions が、feature ブランチへのプッシュと dev へのプルリクエストでテストを、ドキュメントを変えるプルリクエストで資料のチェックを実行します。Claude Code で作業するときは、`.claude/checks.conf` の設定でターンの終わりにも実行されます。

---

## 関連ドキュメント

- [プロジェクト構成](../../../../.ai-context/architecture/PROJECT_STRUCTURE.md)
- [APIリファレンス](../api/API_COMMON.md)
- [データベース設計](./DATABASE_DESIGN.md)
- [セキュリティ設計](../../../design/SECURITY_DESIGN.md)
- [開発者ガイド](../guides/DEVELOPER_GUIDE.md)
