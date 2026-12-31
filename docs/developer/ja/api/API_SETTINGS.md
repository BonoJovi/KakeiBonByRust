# 設定API リファレンス

**最終更新**: 2026-12-31 JST

## 概要

メニューの言語・フォントサイズ設定と、集計の起算日設定のコマンドです。設定専用の画面はありません。

引数の渡し方とエラーの形は[共通API](./API_COMMON.md)を見てください。

---

## 言語設定API

### set_language

表示言語を保存します。

**パラメータ:**
- `language` (String): `ja` / `日本語` / `Japanese`、または `en` / `English`

**戻り値:** `String`：新しい言語での完了メッセージ

**エラー:**
- 上記以外を渡すと `"Invalid language"`

### get_language

表示言語を返します。

**パラメータ:** なし

**戻り値:** `String`：`ja` または `en`。未設定なら `ja`

---

## フォントサイズ設定API

### set_font_size

フォントサイズを保存します。

**パラメータ:**
- `font_size` (String): `small`、`medium`、`large`、または 50〜200 の数字（パーセント）を表す文字列

**戻り値:** `String`：完了メッセージ

### get_font_size

フォントサイズを返します。

**パラメータ:** なし

**戻り値:** `String`：未設定なら `medium`

---

## ユーザー設定API

### get_user_settings

言語とフォントサイズをまとめて返します。

**パラメータ:** なし

**戻り値:** `Value`：`language` と `font_size` を持つオブジェクト

### update_user_settings

言語とフォントサイズをまとめて保存します。

**パラメータ:**
- `settings` (Value): `language` と `font_size` の一方または両方を持つオブジェクト。値は文字列

**戻り値:** なし

**動作:**
- 1つでも正しくない値や知らないキーがあれば、何も保存しません。

---

## 集計期間設定API

### get_user_period_settings

月次・年次集計の起算日の設定を返します。

**パラメータ:** なし

**戻り値:** `Value`：`month_period_start_day`、`year_period_start_month`、`year_period_start_day`、`month_period_holiday_shift` を持つオブジェクト

### update_user_period_settings

起算日の設定を保存します。ユーザーごとの設定です。

**パラメータ:**
- `month_period_start_day` (i64): 月次の起算日（1〜31）
- `year_period_start_month` (i64): 年次の起算月（1〜12）
- `year_period_start_day` (i64): 年次の起算日（1〜31）
- `month_period_holiday_shift` (i64): 月次の起算日が土日祝のとき: 0=ずらさない、1=直前の平日、2=直後の平日

**戻り値:** なし

### get_monthly_period_bounds

起算日と休日のずらしを反映した、ある月の集計期間を返します。

**パラメータ:**
- `year` (i32): 年
- `month` (u32): 月（1〜12）

**戻り値:** `Value`：`start` と `end`（`YYYY-MM-DD`）を持つオブジェクト

---

## 保存場所

| 設定 | 保存場所 |
|------|---------|
| 言語、フォントサイズ | `~/.kakeibon/KakeiBon.json`（`HOME` がなければ `USERPROFILE` の下）。このPCの全ユーザーで共通 |
| 集計の起算日 | データベースの `USERS` テーブル。ユーザーごと |

設定ファイルが壊れていて読めないときは、`KakeiBon.json.corrupt` に写しを残し、初期値で起動します。

---

## 実装ファイル

- `src/commands/period.rs`
- `src/commands/settings.rs`
- `src/settings.rs`
- `src/services/period.rs`
- `src/services/holiday.rs`
