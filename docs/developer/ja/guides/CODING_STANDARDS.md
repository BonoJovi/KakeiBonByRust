# コーディング規約

**対象者**: 開発者・コントリビューター  
**最終更新**: 2026-12-31 JST

---

## 目次
1. [この文書の位置づけ](#この文書の位置づけ)
2. [基本ルール](#基本ルール)
3. [命名](#命名)
4. [定義の置き場所](#定義の置き場所)
5. [ファイルの分割](#ファイルの分割)
6. [Rust](#rust)
7. [JavaScript](#javascript)
8. [バリデーション](#バリデーション)
9. [テスト](#テスト)
10. [自動チェック](#自動チェック)
11. [データベースファイル](#データベースファイル)
12. [ドキュメント](#ドキュメント)
13. [関連ドキュメント](#関連ドキュメント)

---

## この文書の位置づけ

規約の正本はリポジトリ直下の [CLAUDE.md](../../../../CLAUDE.md) です。この文書はその内容を、理由と例を添えて日本語で説明します。両者が食い違うときは CLAUDE.md に従い、この文書を直してください。

規約の多くは自動チェックで守られています (→ [自動チェック](#自動チェック))。チェックの数値 (ファイルごとの上限など) は `tests/frontend/project-rules.test.js` にあり、この文書には書きません。

---

## 基本ルール

| ルール | 内容 |
|--------|------|
| ブランチ | コードの変更は `dev` で行う。`main` はリリース時のマージだけ |
| 二言語 | 画面に出る文字はすべて i18n リソースから取る。文字列を直接書かない |
| i18n の ID | 追加の前に RESOURCE_ID の最大値を確認する。`INSERT OR IGNORE` は重複を黙って捨てる (手順は `/i18n-add`) |
| SQL | すべて `src/sql_queries.rs` に置き、プリペアドステートメントで実行する |
| `unwrap()` | 本番の Rust コードでは使わない。`Result<T, E>` で返す |
| ES Modules | import には `.js` 拡張子を付ける |
| コミット | 英語、`type(scope): description` の形 |
| パスワード | 16 文字以上。フロントエンドとバックエンドの両方で確認する |
| リリース | `/release` の手順に従う |

---

## 命名

### 共通の考え方

| 対象 | Rust | JavaScript |
|------|------|------------|
| 関数・変数・引数 | `snake_case` | `camelCase` |
| 構造体・enum・クラス | `PascalCase` | `PascalCase` |
| 定数 | `UPPER_SNAKE_CASE` | `UPPER_SNAKE_CASE` |
| ファイル | `snake_case.rs` | `kebab-case.js` |

- **同じものには同じ言葉**: 名前を付ける前に、すでに使われている言葉を検索する。リクエストとレスポンスの項目名は DB の列名に合わせる。
- **自分だけの略語を作らない**: `category1_code` と書き、`cat1_code` や `c2` とはしない。`id`、`db`、`tx`、`i18n`、`lang`、`e` (catch したエラー)、`_dt` (日時の列)、JS の DOM 要素に付ける `Btn` / `El` は使ってよい。
- **名前の数字** は業務上の用語 (分類の階層 `category1` 〜 `category3`) にだけ使う。`data1`、`data2` のように番号で区別せず、何が違うかを名前にする。
- **真偽値** は「はい/いいえ」で読める名前にする: `is_`、`has_`、`can_`、`should_`。
- **単位** は型で分からないときに名前に入れる: `DEBOUNCE_MS`、`MAX_NAME_LEN`。
- **SQL 定数** は `{テーブルまたは範囲}_{操作}` (例: `CATEGORY2_UPDATE`)。テスト専用は `TEST_` で始める。

### 関数名の動詞

関数名は動詞で始めます: `get`、`add`、`update`、`delete`、`validate`。JavaScript ではさらに次を使います。

| 動詞 | 使いどころ |
|------|------------|
| `handle` | イベントを受ける関数 |
| `setup` | イベントリスナーを付ける関数 |
| `load` | データを取ってきて表示する関数 |
| `render` | 画面を描く関数 |
| `init` | 初期化 (`initialize` とは書かない) |

---

## 定義の置き場所

新しく作る定義は次の場所に置きます。ほかの場所にある既存の定義は、リファクタリングのときに移します (別の作業のついでには移しません)。

| 何を | どこに |
|------|--------|
| SQL | `src/sql_queries.rs` の、そのサービスの見出しの下 |
| 定数 | `src/consts.rs` / `res/js/consts.js` の、責務ごとの見出しの下。両方で使う値は両方で同じ名前にする。エラーコードは `src/api_error.rs`、画面名は `res/js/html-files.js` |
| enum とデータ構造体 | `src/types/` の責務ごとのファイル (例: `src/types/category.rs`) |
| Rust のテスト | モジュールの隣の `unit_tests/` (例: `src/services/unit_tests/category.rs`)。`#[cfg(test)] #[path = "unit_tests/<module>.rs"] mod tests;` で結び付けるので、private な関数もテストできる。本番ファイルの中に新しいテストを書かない |
| JS のテスト | `tests/frontend/`。画面ごとのテストは `tests/frontend/pages/` |

- 値やフィールドについての長い説明は、使う場所ではなく定義に書く。
- サービス構造体 (`XxxService`) とそのメソッドはサービスのファイルに置く。JS の画面の状態も画面のスクリプトに置く。
- ローカル変数は関数の中に置く。片付けのために共有変数やグローバル変数へ移さない。分かりにくければ、名前を良くするか関数を分ける。

### マジックナンバーと位置指定

- 上限・コード・時間・位置には名前の付いた定数を使う。0、1 と、見れば意味の分かる計算 (12 か月、7 日) は例外。
- DB の列は名前で読む (`row.get("ROLE")`。`row.get(3)` とはしない)。DOM 要素は id で探す (`items[3]` とはしない)。
- まとまりのあるコード (ロール、端数処理の種類など) は、Rust では数値のまま扱わず enum にする。

---

## ファイルの分割

数えるのはコード行です (空行・コメント・ファイル内のテストモジュールは数えない)。Rust と JavaScript で同じ基準です。

| 大きさ | ファイル | 関数 |
|--------|----------|------|
| 分割を検討する | 500 行超 | 60 行超 |
| 機能追加の前に分割する | 800 行超 | 100 行超 |

行数は「見直すきっかけ」です。**どこで切るかは責務で決めます**。

- **分ける**: 変わる理由が違う部分、使うテーブルや画面が違う部分、すでに別の見出しの下にある部分。ファイルの説明に「と」が入るなら 2 つのファイルにする。
- **まとめておく**: 互いに呼び合うもの、private な状態を共有するもの。良い切り方は、公開する名前が少なく、循環 import が起きない。
- **分けない**: 行数だけを理由にした分割 (`part2`、`utils`、`misc`)、上から順に読む 1 つのアルゴリズム、定義を並べるだけのファイル (`sql_queries.rs`、`consts.rs`、`types/`)。これらは読むものではなく検索するもの。
- **テストファイル** は 1,000 行を超えたら、テストする機能ごとに、本体と同じ線で分ける。

### 分割のしかた

| 対象 | 分け方 |
|------|--------|
| サービス | `src/services/transaction.rs` に構造体と共通の補助関数を残し、`src/services/transaction/` の下の各ファイルに `impl TransactionService` を 1 つずつ置く |
| Tauri コマンド | `src/commands/` の責務ごとのファイルに置く。`src/lib.rs` には起動処理と登録だけを残す |
| 画面のスクリプト | `<画面>.js` に起動処理と状態を残し、`<画面>-<部分>.js` (form、list、filter など) は必要なものを引数で受け取る |

分割のコミットはコードを移すだけにします。名前の変更や動作の変更は別のコミットにし、前後どちらでもすべてのテストが通るようにします。

---

## Rust

### エラー処理

```rust
// ✓ Good - Result で返す
pub async fn get_user(&self, user_id: i64) -> Result<UserInfo, UserManagementError> {
    // ...
}

// ✗ Bad - 本番コードで unwrap
let user = query.fetch_one(&pool).await.unwrap();
```

### Tauri コマンド

- コマンドは `src/commands/` の責務ごとのファイルに書き、`src/lib.rs` で登録する。
- ログインしているユーザーの ID はフロントエンドから受け取らず、セッションから取る (`get_session_user_id`)。管理者だけの操作は `require_admin_session` で確認する。
- 画面にエラーの種類を伝えるコマンドは `ApiError` (`src/api_error.rs`) を返す。フロントエンドは `code` を見て i18n のメッセージを選ぶ。

```rust
#[tauri::command]
pub async fn get_shops(
    include_disabled: bool,
    state: tauri::State<'_, AppState>
) -> Result<Vec<services::shop::Shop>, api_error::ApiError> {
    let user_id = get_session_user_id(&state).map_err(api_error::ApiError::validation)?;
    let db = &state.db;
    services::shop::get_shops(db.pool(), user_id, include_disabled).await
}
```

### SQL

SQL はすべて `src/sql_queries.rs` に定数として置き、値は必ずパラメータで渡します。文字列を組み立てて値を埋め込むことはしません。

```rust
// src/sql_queries.rs
pub const CATEGORY2_UPDATE: &str = r#"
UPDATE CATEGORY2
SET CATEGORY2_NAME = ?, UPDATE_DT = datetime('now')
WHERE USER_ID = ? AND CATEGORY1_CODE = ? AND CATEGORY2_CODE = ?
"#;

// サービスのコード
sqlx::query(sql_queries::CATEGORY2_UPDATE)
    .bind(name)
    .bind(user_id)
    .bind(category1_code)
    .bind(category2_code)
    .execute(&self.pool)
    .await?;
```

LIKE で検索するときは `src/services/like_escape.rs` でエスケープし、SQL 側に `LIKE ? ESCAPE '\'` を書きます。

スキーマを変えるときは `res/sql/dbaccess.sql` だけでなく `src/db.rs` にも移行処理を書き、既存のデータベースも新しい形にします。

---

## JavaScript

### ES Modules

```javascript
// ✓ Good
import { showToast } from './toast.js';

// ✗ Bad
import { showToast } from './toast';
```

### 非同期処理とエラー表示

`invoke` などの非同期処理は try/catch で囲み、失敗したことを画面に表示します。バックエンドの英語のメッセージをそのまま見せず、エラーの `code` から i18n のメッセージを選びます。

```javascript
// ✓ Good
async function deleteShop(shopId) {
    try {
        await invoke('delete_shop', { shopId });
    } catch (error) {
        // formatApiError (res/js/master-crud.js) は code から i18n の文言を選ぶ
        showToast(i18n.t('shop_mgmt.failed_to_delete') + ': ' + formatApiError(error), { variant: 'error' });
    }
}
```

確認には `confirm()` ではなく `confirmDialog` (`res/js/confirm-dialog.js`) を使います。

---

## バリデーション

- 入力のチェックはフロントエンドとバックエンドを同時に変える。パスワードの 16 文字だけでなく、すべての項目に当てはまる。
- 上限などの値は `src/consts.rs` と `res/js/consts.js` に同じ名前で置く (例: `MIN_PASSWORD_LENGTH`、`MAX_NAME_LEN`)。
- 文字数は文字 (コードポイント) で数える。Rust は `.chars().count()`、JavaScript は `[...text].length`。`.len()` (Rust はバイト数) や `.length` (JavaScript は UTF-16 の単位数) を使うと、日本語や絵文字で両者がずれる。
- バックエンドの共通のチェックは `src/validation.rs` にある。

---

## テスト

### テスト名

| 言語 | 形 |
|------|----|
| Rust | `should_{結果}_when_{条件}` |
| Jest | `'should ... when ...'` |

新しく書くテストはこの形にします。既存の `test_...` や `[ID] 説明` の形の名前は、テストの中身を変えずに少しずつ改名します。

テストは AAA の順で書きます: 準備 (Arrange)、実行 (Act)、確認 (Assert)。

### 置き場所と共通部品

- Rust: 置き場所は [定義の置き場所](#定義の置き場所) のとおり。共通の準備は `src/unit_tests/test_helpers.rs` と `src/unit_tests/validation_tests.rs` を使う。
- Jest: 実際の画面は `tests/frontend/pages/_page-harness.js` で起動する。複数の画面で共通の確認は、使うテストの隣の補助ファイルにまとめる (例: `tests/frontend/pages/_user-self-edit-checks.js`)。
- バグを直すときは、先に失敗するテストを書いてから直す。
- 件数はこの文書には書かない。[BACKEND_TEST_INDEX](../../../testing/ja/BACKEND_TEST_INDEX.md) と [FRONTEND_TEST_INDEX](../../../testing/ja/FRONTEND_TEST_INDEX.md) を見る。

---

## 自動チェック

Claude Code で作業すると、`.claude/settings.json` の hook が次を自動で確認します。人が作業するときも同じものを `.claude/hooks/run-checks.sh` で実行できます。

| いつ | 何を |
|------|------|
| 編集やコミットの前 | `main` を開いている間は止める |
| 編集の直後 | JS / JSON / シェルの文法、RESOURCE_ID の重複 |
| ターンの終わり (関係するファイルが変わったとき) | clippy (`unwrap_used` と命名)、`cargo test`、Jest (`tests/frontend/project-rules.test.js` で SQL と import の規約、i18n キーの日英、JS の命名、定数・型・テストの置き場所、分割の上限)、ドキュメントとコードの一致 |

直書きの文字列、略語、マジックナンバーは検出されません。レビューで確認します。

チェックに失敗したら原因を直します。テストを飛ばす・消す・緩める、`project-rules.test.js` の数値を上げる、のいずれもしません。定義を正しい場所へ移したら数値を下げます。何を実行するかは `.claude/checks.conf`、仕組みは `.claude/hooks/README.md` にあります。

---

## データベースファイル

- 場所は `~/.kakeibon/`。共通ファイルは `KakeiBonCommon.sqlite3` (`src/consts.rs` の `COMMON_DB_FILE_NAME`)、ユーザーごとのファイルは `users/<USER_ID>.sqlite3` (`src/user_database.rs`)。`kakeibo.db` などの別の名前は使わない。
- 共通ファイルの中を見るときはリポジトリ直下の `db.sh` を使う。

```bash
./db.sh "SELECT USER_ID, NAME, ROLE FROM USERS;"
```

---

## ドキュメント

- 書き方の方針は [DOCUMENTATION_POLICY](../../en/guides/DOCUMENTATION_POLICY.md) にある。ユーザー向けの文書は日本語と英語の両方を用意し、見出しの構成をそろえる。
- 日付は日本時間 (JST) で書く。
- コードを変えたら、関係する文書も同じ PR で直す。どの文書が関係するかとチェックの方法は docs-sync Skill (`.claude/skills/docs-sync/SKILL.md`) にある。
- 件数やバージョンのように変わりやすい値は、なるべく文書に書かず、正本へリンクする。

---

## 関連ドキュメント

- [CLAUDE.md](../../../../CLAUDE.md) - 規約の正本
- [開発者ガイド](DEVELOPER_GUIDE.md)
- [開発環境セットアップ](../setup/DEVELOPMENT_SETUP.md)
- [テスト概要](../../../testing/ja/TEST_OVERVIEW.md)
- [セキュリティ設計](../../../design/SECURITY_DESIGN.md)
