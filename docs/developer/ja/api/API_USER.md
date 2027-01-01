# ユーザー管理API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

ユーザー管理画面（user-management.html）が使うコマンドです。すべてログインが必要です。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## ユーザー一覧・取得API

### list_users

ユーザーの一覧を返します。

**パラメータ:** なし

**戻り値:** `Vec<Value>`：`user_id`、`name`、`role`、`entry_dt`、`update_dt` を持つオブジェクトの配列

**動作:**
- 一般ユーザーには自分の1件だけを返します。

### get_user

ユーザー1人の情報を返します。

**パラメータ:**
- `user_id` (i64): ユーザーID

**戻り値:** `Value`：`list_users` と同じ形のオブジェクト

**動作:**
- 一般ユーザーが取得できるのは自分だけです。

**エラー:**
- `not_found`: ユーザーがいない

---

## ユーザー作成API

### create_general_user

一般ユーザーを作ります。管理者専用です。

**パラメータ:**
- `username` (String): ユーザー名（128文字以内、前後に空白を置けない）
- `password` (String): パスワード（16文字以上）

**戻り値:** `i64`：作ったユーザーのID

**動作:**
- 初期費目（中分類20件、小分類126件）と「指定なし」のマスタを、同じトランザクションで作ります。

**エラー:**
- `duplicate_name`: 同じ名前のユーザーがいる
- `validation`: 権限がない、または入力が決まりに合わない

---

## ユーザー更新API

### update_general_user_info

管理者が一般ユーザーの名前を変えます。パスワードは変えられません。

**パラメータ:**
- `user_id` (i64): 名前を変えるユーザー
- `username` (`Option<String>`): 新しい名前。`null` なら変えない

**戻り値:** なし

**動作:**
- 自分自身には使えません。自分の名前は `update_general_user_with_reencryption` で変えます。

**エラー:**
- `duplicate_name`: 同じ名前のユーザーがいる
- `validation`: 自分自身を指定した、または管理者ではない

### reset_general_user_password

パスワードを忘れた一般ユーザーに、管理者が新しいパスワードを設定します。

**パラメータ:**
- `user_id` (i64): 対象のユーザー
- `username` (`Option<String>`): 新しい名前。`null` なら変えない
- `new_password` (String): 新しいパスワード（16文字以上）

**戻り値:** なし

**動作:**
- 対象ユーザーの今のパスワードは要りません。自分自身には使えません。
- 管理者がログイン時に開いた秘密の鍵で、対象ユーザーの鍵の写し（管理者に封をしたもの）を開き、新しいパスワードで包み直します。家計簿の中身は開きません。
- 誰が・誰の・いつ再設定したかを記録し、対象ユーザーには自分のパスワードに変えるまでログインのたびに知らせます。
- 1つのデータベースだった版から更新したあと、まだログインしていないユーザーは、ここで新しいパスワードを使って本人の行を本人のデータベースへ移します。ログインしないユーザーを管理者が移して、古いファイルを消せるようにするためです。

### reset_admin_password_with_recovery_code

管理者がパスワードを忘れたとき、初回設定で表示した復旧コードで新しいパスワードを設定します。ログイン画面から使うので、セッションは要りません。

**パラメータ:**
- `username` (String): 管理者の名前
- `recovery_code` (String): 復旧コード（小文字・空白・区切りの有無は問わない）
- `new_password` (String): 新しいパスワード（16文字以上）

**戻り値:** なし

**動作:**
- 管理者の秘密の鍵と管理者自身の金庫の鍵を、新しいパスワードで包み直します。使ったことは再設定の記録に残ります。

**エラー:**
- `auth_invalid_credentials`: 名前が管理者でない、または復旧コードが違う（どちらかは言わない）

### list_password_reset_log

管理者による再設定の記録を新しい順に返します（管理者のみ）。記録は変更も削除もできません。

**戻り値:** `log_id`, `admin_user_id`, `admin_name`, `target_user_id`, `target_name`, `reset_dt`（UTC）の配列

### update_general_user_with_reencryption

一般ユーザーが自分の名前、パスワード、またはその両方を変えます。

**パラメータ:**
- `old_password` (String): 今のパスワード（必須）
- `username` (`Option<String>`): 新しい名前。`null` なら変えない
- `new_password` (`Option<String>`): 新しいパスワード。`null` なら変えない

**戻り値:** なし

**動作:**
- 対象はセッションのユーザーです。
- 名前、パスワード、新しいパスワードで包み直したデータファイルの鍵を1つのトランザクションで保存します（コマンド名の reencryption は旧方式の名残りです）。

**エラー:**
- `old_password_incorrect`: 今のパスワードが違う
- `validation`: 新しいパスワードが短い

### update_admin_user_info

`update_general_user_info` の管理者アカウント版です。

**パラメータ:**
- `user_id` (i64): 名前を変えるユーザー
- `username` (`Option<String>`): 新しい名前。`null` なら変えない

**戻り値:** なし

**動作:**
- 自分自身には使えず、管理者は1人だけなので、通常の操作では使われません。

### update_admin_user_with_reencryption

管理者が自分の名前、パスワード、またはその両方を変えます。動作は `update_general_user_with_reencryption` と同じです。

**パラメータ:**
- `old_password` (String): 今のパスワード（必須）
- `username` (`Option<String>`): 新しい名前。`null` なら変えない
- `new_password` (`Option<String>`): 新しいパスワード。`null` なら変えない

**戻り値:** なし

**エラー:**
- `old_password_incorrect`: 今のパスワードが違う

---

## ユーザー削除API

### delete_general_user_info

一般ユーザーと、そのユーザーのデータをすべて削除します。管理者専用です。

**パラメータ:**
- `user_id` (i64): 削除するユーザー

**戻り値:** なし

**動作:**
- 物理削除です。入出金、口座、マスタ、費目も消え、元に戻せません。

**エラー:**
- `admin_protected`: 管理者を指定した
- `last_general_user`: 最後の1人の一般ユーザーを指定した
- `not_found`: ユーザーがいない

---

## 実装ファイル

- `src/commands/user.rs`
- `src/services/user_management.rs`
