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

**戻り値:** `String`：`"Admin user registered successfully"`

**動作:**
- 初期費目と「指定なし」口座も、同じトランザクションで作ります。

**エラー:**
- `auth_setup_completed`: ユーザーがすでにいる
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

**戻り値:** `User`：ログインしたユーザー

**動作:**
- 呼び出しのたびに、前のセッションを最初に消します。失敗したときもログアウトした状態になります。
- ログアウトは `clear_session`（[共通API](./API_COMMON.md)）です。

**エラー:**
- `auth_invalid_credentials`: ユーザー名またはパスワードが違う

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

---

## 実装ファイル

- `src/commands/auth.rs`
- `src/services/auth.rs`
- `src/services/session.rs`
- `src/security.rs`
- `src/types/auth.rs`
- `src/types/session.rs`
