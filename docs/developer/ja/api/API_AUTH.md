# 認証・セットアップAPI リファレンス

**最終更新**: 2026-12-31 JST

## 概要

ログイン画面（index.html）が使うコマンドです。初回セットアップとログインを扱います。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## セットアップ確認API

### check_needs_setup

ユーザーが1人もいないかを返します。

**パラメータ:** なし

**戻り値:** `bool`：`true` なら管理者の登録が必要

### check_common_database_missing

共通ファイルがなくなったかどうかを返す。ユーザーが1人もいないのに、ユーザーのデータファイル（`users/<USER_ID>.sqlite3`）がある状態。

**パラメータ:** なし

**戻り値:** `bool`: `true` なら、ログイン画面は初期設定の代わりにバックアップから戻す案内を出す

### check_needs_user_setup

一般ユーザーが1人もいないかを返します。

**パラメータ:** なし

**戻り値:** `bool`：`true` なら一般ユーザーの登録が必要

---

## ユーザー登録API

### register_admin

最初のユーザーとして管理者を登録します。

**パラメータ:**
- `username` (String): ユーザー名（128文字以内、前後に空白を置けない）
- `password` (String): パスワード（16文字以上）

**戻り値:** `AdminRegistration`：管理者の復旧コード（1回だけ表示する）

**動作:**
- 管理者の鍵のペア（秘密鍵はパスワードと復旧コードでそれぞれ包む）と、管理者の暗号化されたデータベースを作ります。
- 初期費目と「指定なし」口座も、同じトランザクションで作ります。

**エラー:**
- `auth_setup_completed`: ユーザーがすでにいる
- `common_database_missing`: ユーザーはいないが、ユーザーのデータファイルがある（共通ファイルがなくなった）
- `validation`: ユーザー名またはパスワードが決まりに合わない

### register_user

最初の一般ユーザーを登録します。管理者がログインした直後に使います。

**パラメータ:**
- `username` (String): ユーザー名（128文字以内、前後に空白を置けない）
- `password` (String): パスワード（16文字以上）

**戻り値:** `String`：`"User registered successfully"`

**動作:**
- ログインが必要です。
- 2人目以降は `create_general_user` で作ります。

**エラー:**
- `auth_setup_completed`: 一般ユーザーがすでにいる
- `validation`: 未ログイン、または入力が決まりに合わない

---

## ログインAPI

### login_user

ユーザー名とパスワードを確かめ、セッションを始めます。

**パラメータ:**
- `username` (String): ユーザー名
- `password` (String): パスワード

**戻り値:** `LoginResponse`：ログインしたユーザー

**動作:**
- 呼び出しのたびに、前のセッションを最初に消します。失敗したときもログアウトした状態になります。
- パスワードで本人の暗号化されたデータベース（`~/.kakeibon/users/<USER_ID>.sqlite3`）の鍵を開き、ログアウトまで開いたままにします。
- 1つのデータベースだった版から更新したあとは、この初回ログインで本人の行を `KakeiBonDB.sqlite3` から本人のデータベースへ移します。管理者の初回ログインでは管理者の鍵も作り、復旧コードを返します。全員が移ったら古いファイルを消します。
- ログアウトは `clear_session`（[共通API](./API_COMMON.md)）です。

**エラー:**
- `auth_invalid_credentials`: ユーザー名またはパスワードが違う
- `admin_login_required`: 更新後、管理者より先に一般ユーザーがログインした

---

## データ構造

### User

```rust
pub struct User {
    pub user_id: i64,
    pub name: String,
    pub role: i64,
}
```

### LoginResponse

`User` の項目に加えて:

```rust
pub struct LoginResponse {
    #[serde(flatten)]
    pub user: User,
    /// 管理者がパスワードを再設定した日時（本人が変えるまで）
    pub password_reset_dt: Option<String>,
    /// 更新後の管理者の初回ログインのときだけ
    pub recovery_code: Option<String>,
}
```

### AdminRegistration

```rust
pub struct AdminRegistration {
    pub recovery_code: String,
}
```

---

## 実装ファイル

- `src/commands/auth.rs`
- `src/services/auth.rs`
- `src/services/session.rs`
- `src/security.rs`
- `src/types/auth.rs`
- `src/types/session.rs`
