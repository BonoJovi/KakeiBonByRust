# 変更履歴

このファイルには、プロジェクトのすべての重要な変更が記録されます。

## [v2.10.0] - 2026-12-16

v2.9.0 から 3 か月分の作業をまとめたリリースです。2 回の潜在バグ調査（2026-09 監査の 58 件と第 2 次スキャン）、全画面の確認、3 回のセキュリティレビュー、いくつかの新機能を含みます。いちばん大事な修正は、リリース版が再び動くようになったことです。v2.7.0 以降のリリース版では、esm.sh から読み込む JavaScript が CSP で止められていました。

### 新機能

- **取引全体のキャンセル** — 支出の編集ウィンドウの「キャンセル登録」で、同じ口座への返金を作って支出と引き当てます。両方とも一覧に「キャンセル済」「返金」の印付きで残り、すべての集計と件数から外れます。キャンセルした買い物がカテゴリ別比較を押し上げることはなくなりました。取り消しは対で行います。(#268)
- **一覧の摘要** — 取引一覧の 2 行目に、ヘッダーのメモではなく先頭の明細の品名を表示します。明細が複数ある場合は「etc.」を付けます。(#269)
- **管理者が一般ユーザーのパスワードを再設定** — パスワードを忘れた一般ユーザーに新しいパスワードを設定できます。暗号化したデータを持つユーザーは対象外です。(#258)
- **商品の候補をすぐに表示** — 明細の品名欄にフォーカスした時点で商品の候補を出します。(#197)
- **費目が必要とする口座のない取引** — 一覧に印を付け、保存も拒否します。(#238, #239)
- **戻るボタン** — 入出金ウィンドウから開いた店舗管理に、入出金入力へ戻るボタンを付けました。(#266)

### 修正（ユーザーから見えるもの）

- **リリース版の JavaScript が再び動くように** — Tauri API と chart.js を esm.sh からではなくローカルから読み込みます。(#251)
- **2026-09 潜在バグ監査の 58 件すべて** — 税額、ヘッダー合計、繰り返し予定（期間の上限、月末の扱い、休日のずらし）、マスタの削除・無効化、集計件数、取引の入力チェック、ユーザー管理のチェックなど。(#140〜#166)
- **第 2 次潜在バグスキャン** — 表示言語に合わせたメッセージと名前、保存に失敗してもフォームを閉じない、集計とダッシュボードの期間、言語切り替え後の古い結果、非表示の費目、祝日の登録など。(#168〜#188)
- **全画面の確認** — マスタ一覧の列幅、口座コードの文字数上限、UTC で保存した日時のローカル表示、マスタへの寄り道からキャンセル・保存で戻る、全ウィンドウでの Tab / Shift+Tab / Esc、小さいウィンドウでも一覧に届く、確認をアプリのウィンドウで行い動作名のボタン（削除 / 非表示）にする、入力チェックの吹き出しを表示言語で出す、画面を移るボタンを青に統一、集計結果の金額を同じ文字サイズに、最大化したまま画面を移れる。(#192〜#271)
- **自分のユーザー名を変えるときは現在のパスワードが必要に。**(#246)

### セキュリティ

- メインウィンドウに Tauri の標準機能の権限を与えないように。(#270)
- CSP の `script-src` から `'unsafe-inline'` を削除。(#257)
- 全画面で共通の `escapeHtml` を使用。(#263)
- ログイン不要で呼べた汎用の設定コマンドを削除。(#165)
- 項目の暗号化（まだ未使用）: 暗号化の鍵をパスワードのハッシュと切り離し、暗号文をテーブル・列・ユーザー・行に結び付けました。(#273)
- マニュアル: 管理者によるパスワード再設定は、信頼できる管理者がいる前提であることを明記。(#272)

### テスト

- バックエンド: 588 → 798 件。フロントエンド: 773 → 825 件（4 件スキップ）。
- フロントエンドのテストを同梱される `res` フォルダの外へ移し、本番コードの写しを使ったテストを実際の画面のテストに置き換え、テスト名を「should … when …」形式にそろえました。(#199〜#245)
- Jest 29 → 30。glob と minimatch を修正版に固定し、Node.js 20 以上が必要になりました。(#274)

### ドキュメント

- Windows の SmartScreen を越える手順、Linux の deb / rpm / AppImage と macOS の DMG の手順、README の対応環境とテスト件数を最新に。(#275〜#277)
- 英語マニュアルの費目管理の節を書き直し。(#194)

### 依存関係

- `@tauri-apps/cli` 2.12.1 (#190)、`cookie` 0.18.3、`cross-spawn` 7.1.2、`brace-expansion`、`js-yaml` 3.15.2。

## [v2.9.0] - 2026-09-06

Fable-5 レビューの一括対応リリース。金額・日付の正確性、トランザクション原子性、i18n の 3 領域を横断する 15 件の修正に加え、管理者による他ユーザー編集の解禁と、TRANSFER で FROM==TO を拒否するガードの 2 件をユーザー可視の追加として同梱しています。

### 新機能 (ユーザー可視の挙動変化)

- **管理者が他ユーザーを編集可能に** — 一般 / 管理者 の編集モーダルが `user_id` をバックエンドの `update_*_info` コマンドまで貫通するようになり、管理者は他ユーザーの名前・ロール・パスワードを、そのユーザーとしてログインし直さずに変更できるようになりました。自分自身を編集する経路は「旧パスワード必須の再暗号化」フローがそのまま残ります。(Fable-5 #19)
- **TRANSFER の FROM==TO を拒否** — 振替元と振替先が同じ口座の振替は差引ゼロなのに、ダッシュボードの残高計算が TO 側だけを加算してしまい、振替金額分だけ残高が水増しされる問題がありました。バックエンドと入出金送信経路の両方で弾き、ダッシュボードでは既存の同一口座 TRANSFER 行をゼロに補正します。(Fable-5 #20)
- **金額入力を整数に厳格化** — 明細 / 入出金 / 繰り返しルールの各フォームが小数、カンマ区切り、指数表記、符号、全角数字、末尾ゴミ、および `Number.MAX_SAFE_INTEGER` を超える整数を submit 前に拒否するようになりました。従来「1099.5」が黙って 1099 に切り捨てられていた挙動が、フィールド単位のバリデーションエラーとして可視化されます。(Fable-5 #10)
- **税額オートカルクが入力値を保存** — 入力された税込金額が現在の丸め設定では整数表現不可能なとき、自動調整して差分を通知するようにしました。従来はサイレントに 3 つの数値 (税抜 / 税額 / 税込) が不整合のまま保存されていた経路を塞いでいます。(Fable-5 #8)
- **繰り返しルールの日付既定値がローカルタイムゾーン準拠に** — start-date / end-date / anchor-date の既定値を `toISOString()` ではなくブラウザのローカル getter で組み立てるように変更。JST ユーザーが 09:00 JST 前にモーダルを開いても前日にならなくなりました。(Fable-5 #13)
- **集計バナーがロケール準拠に** — 店舗 / 商品 / 口座 で未指定行を集計した際の "Unspecified" / 「指定なし」表示を、`common.unspecified` i18n 経由でスワップするようにしました。英語 UI に「指定なし」が漏れる問題を解消。繰り返しルール画面の口座ドロップダウンでも NONE 口座名を同じ方式で置換します。(Fable-5 #22)
- **集計エラーバナーが `"[object Object]"` を絶対出さない** — `translateAggregationError` が `Err(String)` / `ApiError { code, message }` / `Error` の 3 形状を統一的に扱い、substring マッチ不能な shape のときはローカライズされた汎用エラーにフォールバックします。(Fable-5 #9)
- **商品オートコンプリートがリテラルマッチ** — マスタ検索が `%` と `_` をエスケープして `LIKE ? ESCAPE '\'` を併用するようになり、「果汁100%ジュース」と「果汁100リンゴジュース」の両方が登録されている状態で `"100%ジ"` を検索すると前者だけがヒットします。(Fable-5 #23)
- **パスワード変更と再暗号化が原子性を確保** — パスワードハッシュ更新と全行再暗号化が単一トランザクション内で実行されるようになり、どちらかが失敗すれば両方がロールバックされます。(Fable-5 #1/#5)
- **一括再計算がユーザーの丸め設定を保持** — `recalculate_all_transaction_totals` 経路がヘッダー合計を再構築する際に `TAX_ROUNDING_TYPE` を上書きしないよう修正。(Fable-5 #2)
- **明細集計が税込ヘッダーを二重課税しない** — 明細集計が `TRANSACTIONS_HEADER.TAX_INCLUDED_TYPE` を尊重するようになり、同一台帳でヘッダー集計と結果が一致します。(Fable-5 #3/#4)

### 信頼性 (内部、ユーザーには不可視)

- **`save_transaction_header` が FK 失敗で MEMOS を孤立させない** — メモ insert とヘッダー insert が単一トランザクションを共有し、`get_or_create_memo_id_in_tx` 経由で dedup することで、同じテキストのメモが 1 行に集約されます。(Fable-5 #6)
- **`add_transaction_detail` が同じ tx パターンを共有** — save-header と同じ修正を適用、明細追加失敗時に MEMOS 行が残らなくなりました。(Fable-5 #7)
- **`SHOPS.USER_ID` に CASCADE** — `ON DELETE CASCADE` を追加、ユーザー削除で店舗も同時削除されます。全プール接続で FK が有効になるよう `SqlitePoolOptions::after_connect` で `PRAGMA foreign_keys = ON` を統一設定。(Fable-5 #11)
- **マスタ削除ロックが単一 tx で実行** — `delete_shop` / `delete_product` / `delete_manufacturer` が check-in-use → 論理削除のペアを `pool.begin()` の単一 tx で包むようになり、将来並列 writer 経路が入っても契約が守られる形に。(Fable-5 #14)
- **共有 `escape_like_pattern`** — LIKE メタ文字エスケーパを `transaction.rs` から `src/services/like_escape.rs` に抽出、`product::search_products_by_name` と `transaction` キーワード検索が同じ契約を共有。

### テスト

- Backend: 551 → 588 (+37)。修正毎に pin を追加 — メモ孤立 / パスワード変更 / マスタ削除の tx ロールバック、集計 SQL ビルダーの「日本語ハードコード無し」pins、`parseAmountStrict` の unsafe integer 拒否、`escape_like_pattern` の LIKE メタ文字 pins、`search_products_by_name` の integration pins。
- Frontend: 715 → 773 (+58)。新規 jest suites: `aggregation-error-translate`, `parse-amount-strict`, `format-local-date`, `aggregation-render-unspecified`。Jest は `globalSetup` スクリプト経由で `TZ=Asia/Tokyo` を pin、CI 上でも `formatLocalDate` の UTC 回帰が確実に検出されるようになりました。

### 依存関係

- `browserslist` dev-dep を 4.28.4 → 4.28.9 に bump (GHSA-73wf-gq98-2v4g、`res/tests` スコープのみ)。

## [v2.8.0] - 2026-08-26

マスタ整合性ガードの追加リリース。口座 / 店舗 / メーカー / 商品マスタを、他画面で参照中のときは削除できないようにし、代わりに「無効化してください」のトーストで誘導します。従来は静かに論理削除されて履歴側から「消えたマスタ」を参照する状態になり得ましたが、今後はユーザーが意図せず整合性を崩す動線が塞がれます。

### 新機能 (ユーザー可視の挙動変化)

- **参照中マスタの削除ロック**: 口座 / 店舗 / メーカー / 商品マスタは、以下のいずれかから参照されている間は削除できなくなりました。トーストで「使用中のため削除できません。代わりに無効化してください」と案内されます。
  - 口座 (ACCOUNTS): 入出金 (FROM / TO) と繰り返し予定 (FROM / TO) 両方
  - 店舗 (SHOPS): 入出金と繰り返し予定
  - メーカー (MANUFACTURERS): 商品マスタ (無効化された商品も参照とみなす)
  - 商品 (PRODUCTS): 入出金明細
  - **他ユーザーの参照はブロックしません** — マスタはユーザー毎にスコープされているので、同名 / 同 ID が別ユーザーで使われていても自分の削除は通ります。
- **削除できない場合の誘導 UX**: 削除拒否時は失敗メッセージだけでなく「無効化してください」の推奨アクションまで含めて表示するので、ユーザーは何をすればよいか迷いません。

### バックエンド (内部)

- `ApiError::in_use(entity)` + `CODE_IN_USE` を新設。マスタ削除拒否の分類キー。
- `master_data::reject_if_in_use` ヘルパーを追加。参照件数 → `ApiError::in_use` の変換を集約 (bind パターンはマスタ毎に異なるので SQL 実行は各サービス側)。
- `sql_queries::{ACCOUNT,SHOP,MANUFACTURER,PRODUCT}_CHECK_IN_USE` を追加。全て `SELECT EXISTS(...)` の早期打ち切りパターン。

### テスト

- +16 件 (535 → 551)。マスタ毎に「参照中 → 拒否」「他ユーザー参照 → 通る」を pin。メーカーは IS_DISABLED=1 の商品も参照とみなす挙動もテスト済み。

## [v2.7.0] - 2026-08-22

Fable-5 コードレビュー (2026-08-19、全 43 項目) をきっかけとした、内部品質・信頼性・パフォーマンスの一括改善リリース。ユーザー向けの新機能追加はなく、既存の全画面が持っていた 「起きたら痛いが今は動いている」 系の潜在バグと構造的な脆さを、14 個の PR に分けて集中的に潰しました。ユーザーとして直接体感できる変化は、①一部の入出金画面で稀にバックエンドスレッドがパニックし得たケースの解消、②起動が僅かに速くなる、③店舗一覧に長期的に混入し得る重複行の整理、の 3 点です。

### バグ修正 (ユーザー影響のあるもの)

- **月次入出金画面で `month=13` などが渡るとバックエンドがクラッシュ** (Fable-5 #22): `services::period::end_of_month` の `.expect()` に到達してタウリコマンドスレッドがパニックしていた。`monthly_bounds_with_shift_for` の入口で 1..=12 を検証、無効な月は Err で早期リターン
- **集計画面の口座別集計でカテゴリフィルタが無視される潜在バグ** (Fable-5 #18): `build_account_aggregation_query` が独自に WHERE を再構築していて `request.filter.category` を silent drop していた。4 分岐の UNION ALL すべてにカテゴリ条件を反映
- **カテゴリ 2/3 でフィルタすると `no such column: th.CATEGORY2_CODE` で全体失敗する潜在バグ** (Fable-5 #17): 参照先を `td.CATEGORY2_CODE` (detail 側の実在列) に修正。ドリルダウン機能が今後 wire したときに壊れない
- **店舗一覧に同名の重複行が混入しうる** (Fable-5 #20): SHOPS テーブルに `UNIQUE(USER_ID, SHOP_NAME)` 制約を追加 (`MANUFACTURERS` / `PRODUCTS` は元々あった)。既存 DB は起動時マイグレーション (`Database::migrate_shops_unique`) で重複を解消 — 論理削除済みの古い行と有効な同名新行が並存するケースでは、有効な行を残して transaction 参照も active row に repoint する

### セキュリティ / データ保護

- **集計 SQL を `format!()` + 手製 escape から `.bind()` パラメータ化に全面移行** (Fable-5 #25): カテゴリコード・言語コード・ユーザー ID・日付・金額・店舗 ID・LIMIT すべてがバインドパラメータになった。既存の `escape_sql_literal` を通さない新規フィルタが将来追加されても、即座に SQL インジェクションにはならない
- **`Argon2` の暗号化ソルトが `user_id.to_le_bytes()` で予測可能だった件** (Fable-5 #15、前バージョンから継続): `USERS.ENCRYPTION_SALT` カラム + 起動時マイグレーションでユーザー毎ランダム salt を持たせる (v2.6.x 以前の設定は残置、次回の暗号化操作から新 salt を使用)
- **設定ファイルの書き込みが非アトミック** (Fable-5 #10、前バージョンから継続): `settings.json` の保存を `tmp + rename` パターンに変更、書き込み中断で設定が空になるリスクを解消

### パフォーマンス

- **カテゴリツリー取得の N+1 撲滅** (Fable-5 #31): `get_category_tree` / `get_category_tree_all` の `1 + N + N×M` クエリ (デフォルト新規ユーザーで 34 クエリ) を **3 flat クエリ + Rust HashMap グルーピング** に。取引フォームのカテゴリドロップダウン初期化が加速
- **全履歴再計算の N+1 撲滅** (Fable-5 #32): `recalculate_all_transaction_totals` の header 毎 1 SELECT (1000 header で 1001 クエリ) を **1 + 1 クエリ** に。ダッシュボードのメンテナンスパネルの再計算がヘッダー数にほぼ依存しない一定時間に
- **起動時の `dbaccess.sql` ~500 statement を 1 トランザクションに集約** (Fable-5 #30): `~500 fsync → 1 fsync` に圧縮。初回起動 / バージョンアップ後の i18n リソース再シードで最も効く

### エラー処理契約の統一 (`ApiError` 移行)

- Rust バックエンドの 5 サービス (`recurring` / `transaction` / `account` / `user_management` / `category` / `auth`) と全 Master 系サービスが `Result<_, ApiError>` に統一。フロントエンドは `err.code` (安定 machine constant) で分岐し、英語メッセージ substring マッチ (`.includes('not found')` 等) は全撤去
- 新規 code: `not_found` / `duplicate_name` / `duplicate_code` / `manufacturer_not_found` / `admin_protected` / `auth_invalid_credentials` / `auth_setup_completed` / `validation` / `database`
- ログイン / セットアップ画面で英語エラーが日本語ラベルの後にそのまま出ていた問題 (「ログインに失敗しました: Invalid username or password」) を解消 (Fable-5 #21)

### 内部リファクタリング

- **マスタ CRUD の抽象化** (Fable-5 #26): `MasterCrudSpec` + `master_data` 共通ヘルパーを導入、shop/manufacturer/product/account の add/update/delete が結果として構造化。`rows_affected` ベースの `NotFound` 判定で 6 つの TOCTOU pre-check を撤去
- **カテゴリ移動 4 関数統合** (Fable-5 #27): `move_category{2,3}_{up,down}` (~60 行 × 4 クローン) を 2 swap ヘルパー + 4 one-line wrapper に、冗長な `current_order <= 1` ガードは sibling None 経路で自然に吸収
- **二言語重複チェックの集約** (Fable-5 #28): カテゴリ i18n の 4-way dedup を 16 blocks (4 callers × 4 checks) → 2 helpers + 4 one-line calls に、ADD/EXCLUDING SQL のバインド順食い違いをヘルパー内に閉じ込め
- **インライン SQL 16 サイトを `sql_queries.rs` に集約** (Fable-5 #24): i18n / holiday / category / account の直書き SQL を全て定数化、プロジェクトルール準拠
- **`TRANSACTIONS` (singular) を参照するレガシーコマンド 4 関数削除** (Fable-5 #19): テーブルが存在せず呼べば必ず失敗する dead code + プレースホルダ数不一致の broken 関数を除去 (net -281 行)
- **aggregation の `to_select_clause` / `build_join_clauses` の到達不能アームを `unreachable!()` 化** (Fable-5 #33): future の rerouting が silent 誤 SQL 生成でなく loud fail するように

### スキーマ / マイグレーション

- **SHOPS `UNIQUE(USER_ID, SHOP_NAME)`**: 新規インストールは `CREATE TABLE` のインライン制約で auto-index を取得。既存 DB は起動時 `migrate_shops_unique` が冪等に対応 (probe → transactions/rules の SHOP_ID を有効側に repoint → 重複削除 → `CREATE UNIQUE INDEX`、全 1 トランザクション)
- **i18n リソース 20 個追加** (2415..2434): 入出金 / 明細管理画面の英語ハードコード fallback を i18n 化、auth 画面の構造化エラーコード対応
- 既存データは非破壊。マイグレーションはすべて冪等 (二度目以降の起動は no-op)

### テスト

- Rust: **535 件全 PASS** (v2.6.0 時 509 → +26)。追加項目: `From<XxxError> for ApiError` の変換ピン (5 サービス × 3-4 テスト)、injection-safety end-to-end pin (`EXPENSE' OR '1'='1` payload → 0 rows)、month=13 パニック防止、SHOPS 重複マイグレーションの 4 シナリオ (dedupe+repoint / idempotency / per-user scope / soft-deleted vs active)、カテゴリツリー N+1 refactor の 3 regression pin (parent/child grouping / display order preservation / disabled flag)、`MasterCrudSpec::ensure_update_affected_one` の 0 rows → NotFound マッピング等
- JavaScript (Jest): 703 件全 PASS (delta なし、変更は Rust 側 + フロント small refactors)

### 内部指標

- コミット数: 14 個のマシン生成 PR + 3 個の Devin レビュー追試 commit
- 総 diff: 概算 +2,300 / -1,700 (net +600 行、大半は新規テスト + docblock、リファクタで削減された行は 400 行程度)
- `sql_queries.rs` 新規定数: 15 個 (auth / migration / N+1 fix / category count 系)
- `ApiError::CODE_*` 新規: 2 個 (`auth_invalid_credentials` / `auth_setup_completed`)
- I18N_RESOURCES 追加: 20 個 (RESOURCE_ID 2415..2434、dev MAX = 2434)

---

## [v2.6.0] - 2026-05-30

商品・メーカーマスタを入出金フローへ統合した機能リリース (#65 Phase 1)。v1.x 系でマスタ管理画面までは完成していたものの、入出金本流から参照されていなかった「仕掛り機能」を完成させ、明細入力時にマスタ照合で表記揺れを吸収できるようになりました。

### 新機能

- **入出金明細の商品 autocomplete** (#65): 明細登録モーダルの「品目名」入力に商品マスタの部分一致サジェストを装着。`商品名 (メーカー名)` 形式で候補を表示し、選択すれば内部に `PRODUCT_ID` が保持される。任意の自由テキスト入力もこれまで通り可能で、選択後にタイプし直すと自動的に自由入力扱いに戻る
- 編集モードで既存の `PRODUCT_ID` を復元するため、過去にマスタ紐付けした明細はそのままドロップダウン選択状態で開く
- キーボード操作 (↑↓ Enter Esc) を最初から完備、`<datalist>` は WebKitGTK + ibus 環境での IME 干渉リスクを避けて `<div>` ベースの自前 dropdown で実装
- **マスタ未登録の品目をその場で登録できる動線**: 明細モーダルの品目名横に「商品マスタで登録 ↗」ボタンを配置。クリックすると入力途中のフォーム全体 (品目名 / カテゴリ / 金額 / メモ / 既存の `PRODUCT_ID` 紐付け) を `sessionStorage` に保存し、商品マスタ画面を `prefill_name` 付きで開いて「新規追加」モーダルを自動展開。登録後の「← 明細入力に戻る」ボタンで `restore=1` 付き URL へ遷移し、明細モーダルを元の入力状態で再オープン。登録した商品が `selected_product_id` として draft に書き戻されるため、戻った瞬間にマスタ照合済み行として扱われる
- **メーカー未登録の場合も同じ流れで補完**: 商品マスタの新規追加モーダル内、メーカードロップダウン横に「メーカーマスタで登録 ↗」ボタンを配置。商品入力中の状態 (商品名 / メモ / 元の `return_to_transaction_id`) を `product_draft` として保存して、メーカーマスタへ side-trip。「← 商品入力に戻る」で戻ると商品モーダルが新規メーカー選択済みで再オープンし、明細から来ていた場合は「← 明細入力に戻る」ボタンもそのまま復活するので 3 ホップ動線が破綻しない

### UI バグ修正 / 一覧画面の見た目を全体的に統一

- メーカー管理 / 商品管理画面の一覧コンテナの罫線を、他マスタ管理画面 (口座 / 店舗) と揃えて `2px solid #999` に統一。これまで `1px solid #ddd` で薄く見えていた
- 入出金管理画面の一覧テーブルが内容 2 行分の高さで固定 (`max-height: 10em`) されていた不具合を修正。`flex: 1 1 auto` に変更してセクション内の残り高さを正しく取るようにし、下に不自然な余白が出る現象を解消
- 明細管理画面のコンテナ自体がコンテンツ分の高さしか取らず、下に大きな余白が出ていた不具合を修正。`body height: 100vh / overflow: hidden`、`#main-content` を `flex column / height: calc(100vh - 60px)`、`.detail-management-container` と `.section` を `flex: 1` に変更して、明細リストが画面残り高さを正しく占有するようにした
- ユーザー管理画面のユーザー一覧の高さが固定 (`24em`) で、ウィンドウリサイズに追従しなかった不具合を修正。他マスタ管理画面と同じ flex layout に揃えた
- 一覧画面の罫線太さ / 色を全画面で統一: マスタ系 (`tr:last-child td` の `border-bottom: none` を削除して最終行にも線を残す)、入出金 (`.transaction-item` の罫線を `1px solid #ddd` → `2px solid #999`)、明細 (`#detail-table td` の罫線を `1px solid #e0e0e0` → `2px solid #999`)
- 入出金一覧 / 明細一覧のヘッダ行の色をマスタ一覧と同じ濃紺背景 (`#34495e`) + 白文字に統一し、ヘッダと明細行を視覚的に明確に分離。入出金一覧には静的なヘッダ行 (`.transaction-header-row`) を追加 (sticky 配置で、リストをスクロールしても常に上部に固定)。明細一覧の `#detail-table th` も sticky + 濃紺背景に
- `#main-content` とモーダル内 `.modal-content` のスクロールバーをマスタ一覧と同じ太い・常時表示スタイル (`16px` 幅 + `scrollbar-color: #888 #f1f1f1`) に統一。これまで OS デフォルトの細い・hover 表示と混在していた
- `build.rs` に `cargo:rerun-if-changed=../res/sql/dbaccess.sql` / `default_categories_seed.sql` を追加し、SQL のみの変更でも Rust 側が再ビルドされるように。これまでは SQL を編集しても include_str! で埋め込まれたバイナリが古いままで、新規 i18n リソースが起動時の INSERT で流れないことがあった

### スキーマ

- `TRANSACTIONS_DETAIL.PRODUCT_ID INTEGER NULL` を追加。FK は `REFERENCES PRODUCTS(PRODUCT_ID) ON DELETE SET NULL` で、マスタ商品を削除しても明細履歴は残り自由テキストに戻る
- メーカーは `TRANSACTIONS_DETAIL` に直接持たず、`PRODUCT_ID` → `PRODUCTS.MANUFACTURER_ID` 経由で参照する設計。Phase 1 ではメーカー軸の集計スライスは未対応 (Phase 2 で予定)
- 既存データは非破壊で温存 (`PRODUCT_ID = NULL`)、起動時の `ensure_product_id_column` が冪等な ALTER で既存 DB を v2.6.0 スキーマへ昇格

### バックエンド改修

- 新規 Tauri command `search_products_by_name(query)`: autocomplete サーバ側として `PRODUCT_NAME` 部分一致を最大 20 件返す。空クエリは結果ゼロを返し、フォーカス時にマスタ全件を流し込まない安全設計
- `TRANSACTION_DETAIL_GET_WITH_INFO` を `PRODUCTS` / `MANUFACTURERS` への LEFT JOIN で拡張、`PRODUCT_ID` / `PRODUCT_NAME` / `MANUFACTURER_NAME` を一発で取得
- `SaveTransactionDetailRequest` / `SaveRecurringRuleDetailRequest` に `product_id: Option<i64>` を追加（`#[serde(default)]` で既存フロント呼び出しと互換）

### テスト

- Rust: 399 件全 PASS（マスタ統合 8 件追加: search の部分一致 / 他ユーザー除外 / 廃番除外 / 空クエリ / メーカー名同梱、CRUD の PRODUCT_ID round-trip / 自由テキストパス / set→clear 更新、migration の冪等性）
- JavaScript (Jest): 655 件全 PASS（autocomplete state machine 10 件、マスタ動線 detail_draft 11 件、メーカー動線 product_draft 11 件: persist/consume/clear のラウンドトリップ / 壊れた JSON の安全な破棄 / `linkNewProductToDraft` / `linkNewManufacturerToProductDraft` のマッチ優先順 / `return_to_transaction_id` の 3 ホップ越し保持）

---

## [v2.5.0] - 2026-05-28

Windows 配布版のウィンドウ表示まわりの不具合を集中的に修正するマイナーリリース。WebView2 がページ遷移ごとにウィンドウをそのページのコンテンツサイズへ自動リサイズする挙動に対処し、起動後にウィンドウが左へずれていく位置ドリフトを解消しました。あわせて、全画面で発生していたメインコンテンツの上部余白（中央寄せによる間延び）を上揃えに修正し、フォントサイズ設定モーダルの×ボタンが反応しない不具合も解消しています。Linux 版の表示には影響しません。

### バグ修正

- **Windows でウィンドウ位置がドリフトする問題を修正** (#60): WebView2 はページ遷移ごとにウィンドウをそのページのコンテンツサイズへ自動リサイズし、直前位置の左上を基準に再配置するため、画面間を移動するたびにウィンドウが少しずつ左へずれていった。各ページのロード時にモニタの作業領域へ再フィットして中央へ再配置することで解消
- **全画面でメインコンテンツが中央寄せになり上部に余白が出る問題を修正**: `#main-content` の `justify-content: center` は本来ログイン画面のログインボックスを縦中央に置くための指定だったが、カスケードで全コンテンツ画面に波及し、内容の短いページ（空の集計結果など）が縦中央に浮いてタイトル上部に大きな余白が出ていた。コンテンツ画面は上揃え (`flex-start`) を既定とし、中央寄せはログイン / 初期設定画面 (`body.login-page`) のみに限定
- **フォントサイズ設定モーダルの×ボタンが反応しない問題を修正**: モーダル生成時に `closeButtonId` を渡しておらず、`Modal` クラスが×ボタンに click handler を登録していなかった（キャンセル / 変更ボタンは個別配線のため動作していた）。`closeButtonId` を指定し、他モーダルと同様に×で閉じられるよう統一

### バックエンド改修

- **Windows 専用ウィンドウフィットコマンド `fit_window_to_monitor_windows` を追加** (#60): `set_size` と `set_position` を 1 つの同期 Tauri command にまとめ、現在のモニタの作業領域に合わせてリサイズ＋中央配置。タスクバーを避けるため高さマージンを大きめに確保
- フロント側のウィンドウ制御を `window-fit.js` に集約し、プラットフォーム判定 (Windows / Linux) で呼び分け。Linux は X11/XCB のシーケンスカウンタ競合を避けるため 1 回の invoke に限定する既存方針を維持。ログイン / 初期設定画面は新設の `login-fit.js` がページロード時に再フィット

### テスト

- Rust: 390 件全 PASS（v2.4.0 から増減なし。ウィンドウ制御は GUI 依存のためテスト追加なし）
- JavaScript (Jest): 623 件全 PASS

---

## [v2.4.1] - 2026-05-28

Windows 配布版が起動直後にクラッシュする問題を修正する緊急パッチ (#62)。Linux 開発環境では再現せず、配布バイナリ特有の問題でした。

### バグ修正

- **Windows 配布版の起動クラッシュを修正** (#62): スキーマ / シード SQL を実行時にファイルパスから読み込んでいたため、SQL ファイルを同梱しない配布バイナリでは読み込みに失敗し、起動直後にクラッシュしていた。`include_str!` でビルド時に SQL をバイナリへ埋め込むことで、配布版でも確実に初期化できるよう修正

---

## [v2.4.0] - 2026-05-27

月次起算日の休日シフトを目玉機能とするマイナーリリース。v2.3.0 で導入した「集計起算日カスタマイズ」に「土日祝に当たった場合の自動シフト」を追加し、給料日 25 日が日曜のときに前営業日 23 日（金）でサイクルを切るような直感的な家計集計が可能になりました。あわせて、管理画面群のデグレ修正 2 件（削除モーダルの削除ボタン無反応、集計画面のファイルメニュー サブメニュー無反応）を同梱しています。

### 新機能

- **月次起算日の休日シフト** (#57): 月次起算日が土日祝に当たった場合の挙動を、ユーザー単位で 3 択から選択可能に
  - `カレンダー通り` — 起算日をそのまま使う (v2.3.0 互換のデフォルト)
  - `土日祝なら直前の平日` — 給料日想定 (例: 1/25 日曜 → 1/23 金曜から集計)
  - `土日祝なら直後の平日` — 引落想定 (例: 1/25 日曜 → 1/26 月曜から集計)
- 各月の境界候補日を独立にシフトする「案 D」を採用。前期終了日 = 次期開始日 - 1 で自動導出され、サイクル間で重複・欠落が構造的に発生しない設計
- 年次起算日は会計年度メタファを尊重してカレンダー固定（シフトしない）
- ダッシュボードの月期ラベルはシフト後の境界日付を反映 (例: `2026年1月（1/23〜2/24）`)。月別推移ラベルは「期間範囲 ＋ 境界範囲」の二層表記 (例: `2025年8月 〜 2026年1月（8/25〜2/24）`) で中間期の連続性が分かるように改善

### 改善 / バグ修正

- **削除モーダルの削除ボタンが反応しない問題を修正**: `Modal._handleSave` が form 必須前提で早期 return していたため、削除確認モーダル（form なし）の onSave が呼ばれなかった。form-less でも動作するよう修正。あわせて削除フィードバックを `setTimeout` 1.5 秒の遅延更新から toast 通知 + 即時リスト更新へ変更
- **集計画面 5 つ（月次/年次/週次/日次/期間）のファイルメニュー サブメニューが反応しない問題を修正**: 各ページがファイルメニューの toggle だけで、サブメニュー（メインに戻る / ログアウト / 終了）の click handler を登録していなかった。dashboard 実装から共通ヘルパー `setupFileMenuHandlers` を `menu.js` に抽出し、各集計画面から呼ぶ形に統一

### バックエンド改修

- `services/holiday.rs` を v2.4.0 で正式モジュール化。`HolidayShift` enum に `from_db_value` / `to_db_value` 変換ヘルパーを追加、祝日テーブルローダー `fetch_holidays` を共通化し `recurring.rs` から移管
- `services/period.rs` に `monthly_period_bounds_with_shift` を追加。シフト適用時のみ祝日テーブルを参照し、`HolidayShift::None` ではゼロコスト経路を維持
- Tauri commands: `fetch_period_settings` を 4-tuple 化（`HolidayShift` を含む）、`get_user_period_settings` / `update_user_period_settings` に `month_period_holiday_shift` を伝搬、新コマンド `get_monthly_period_bounds` をフロント向けに公開
- 月次集計コマンド 2 本（通常 / カテゴリフィルタ付き）を `monthly_bounds_with_shift_for` + `execute_period_aggregation` の経路に統一

### i18n

- 6 リソース追加 (RESOURCE_ID 2349〜2360) — Period Settings の休日シフトラベル 3 件、セクションラベル 1 件、注記 1 件、バリデーションエラー 1 件

### テスト

- Rust: 371 → 390 件（period.rs に shift 系 9 件 + validation.rs に 2 件追加）
- 主要テスト: `monthly_with_shift_prev_salary_day_25_on_sunday` — 給料日 25 日が日曜 → 1/23 金境界、`monthly_with_shift_prev_loops_through_consecutive_holidays` — GW 連休のスキップ、`monthly_with_shift_next_end_of_month_31_crosses_boundary` — 月末 31 + Next で月跨ぎ

### 既知の制約

- 月次起算日が極端な値（例: 31）+ Next シフトで「1 月期に 1 月が無い」のような呼称ズレが理論上発生し得ますが、典型的な給料日 (10/15/25/27) ではほぼ発生しないため「決め」として許容しています

---

## [v2.3.0] - 2026-05-23

集計起算日カスタマイズを目玉機能とするマイナーリリース。月次・年次集計のサイクル境界をユーザーが自由に設定できるようになり、給料日サイクルや年金日サイクルで家計を集計可能になりました。あわせて全集計画面・ユーザ管理画面のウィンドウレイアウト改善、ダッシュボードの基準日表示、Linux fcitx5 環境でのログイン IME 制御も同梱しています。

### 新機能

- **集計起算日カスタマイズ** (#24): 月次起算日 (1〜31) / 年次起算月 (1〜12) + 年次起算日 (1〜31) をユーザー単位で設定可能に。給料日 25 日や年金振込日 15 日などに合わせて家計集計サイクルを構築できます。起算日が存在しない月（例: 2 月の 30 日）は末日で自動代用。ダッシュボードの月期ラベルは始点月で呼ぶ形（例: `2026年5月（5/13〜6/12）`）に変更
- **ウィンドウ自動フィット + 中央配置**: ユーザ管理・全集計画面で起動時にウィンドウ高さを画面サイズに合わせ、現在のモニタで中央配置。集計結果テーブルは固定高さで内部スクロール、メインコンテンツ全体は外側でスクロール可能に
- **ダッシュボード残高の基準日表示**: 口座別残高の表記を `2026-05-31 時点` / `as of 2026-05-31` に改善

### 改善

- **ログイン画面の IME 制御 (Linux)**: ibus に加えて fcitx5 環境でもユーザー名フィールドの focus 時に自動で直接入力モードへ切り替え。`fcitx5-remote -c` を Tauri command 経由で呼び出し（fcitx5 入力メソッドリスト先頭が英語キーボードであることが前提）

### バックエンド改修

- `services/aggregation.rs` の `YearStart` enum を廃止し、`monthly_aggregation` / `yearly_aggregation` の境界計算に `start_day` / `(start_month, start_day)` を直接受け取る形に変更
- 純粋関数モジュール `services/period.rs` を新設、`recurring.rs` と重複していた `end_of_month` 実装を統合
- 集計画面の Tauri command (`get_monthly_aggregation` / `get_yearly_aggregation` 他) がユーザー設定から起算日を自動取得

### i18n

- 26 リソース追加 (RESOURCE_ID 2323〜2348) — Period Settings UI 関連の `user_mgmt.*` キー 20 件、`validation.invalid_period_start_*` 4 件、`dashboard.balance_as_of` 2 件

### テスト

- Rust: 350 → 371 件（period.rs 16 件 + aggregation.rs 7 件 + validation.rs 8 件追加）
- JavaScript (Jest): 623 件全 PASS

### 既知の制約

- Linux + fcitx5 で完全な IME OFF を得るには、`fcitx5-configtool` で入力メソッドリストの先頭に英語キーボードを設定する必要があります
- 起算日が土日祝に当たった場合のサイクル境界シフト（前/後営業日への自動調整）は v2.4.0 以降の対応とします (#57)

---

## [v2.2.0] - 2026-05-19

トースト通知・バリデーション基盤・alert→toast 移行を一括適用するマイナーリリース。`alert()` の呼び出しを全 20+ 箇所でノンブロッキングな toast に置き換え、フォームの入力制限をリアルタイムで表示するバリデーション基盤を全管理画面に展開した。

### 新機能

- **トースト通知コンポーネント** (#45): ノンブロッキングな成功・エラー・情報メッセージを画面右上に表示する `showToast()` ユーティリティを導入。`alert()` の代替として設計し、画面操作をブロックしない UX を実現
- **統一バリデーション基盤** (#37): 文字数上限のあるすべての入力フィールドに「現在文字数/上限」カウンターをリアルタイム表示するバリデーション基盤を追加。上限超過時は赤色表示でユーザーに即時フィードバックを提供
- **全管理画面への alert → toast 移行** (#50): アカウント管理・取引管理・カテゴリ管理・店舗管理・メーカー管理・商品管理など全画面の `alert()` 呼び出し 20+ 箇所を `showToast()` に置き換え。ナビゲーション連動のアクセス拒否（画面遷移時）のみ `alert()` を維持（意図的残留）

### 改善

- **ログイン画面のオートフォーカス**: ログイン画面へ遷移するたびにユーザー名フィールドが自動フォーカスされ、即座にキーボード入力が可能に
- **ヘッダー合計再計算ダイアログのデフォルト変更**: 明細変更後の「ヘッダー合計を再計算しますか？」ダイアログのデフォルト選択を「再計算する」から「現在の合計を維持」に変更。意図せず合計が書き換わる誤操作を防止

### i18n

- アカウント管理・取引管理・カテゴリ管理の toast エラーメッセージ用に 11 キー（en/ja 計 22 リソース）を追加。RESOURCE_ID 2301–2322 を使用

### テスト

- 全体: 800 → 973 テスト（Rust: 201 → 350, JavaScript: 599 → 623）

---

## [v2.1.1] - 2026-05-14

Tauri セキュリティパッチを取り込むパッチリリース。

### 修正

- **Tauri を 2.9.3 → 2.11.1 にアップデート**: GHSA-7gmj-67g7-phm9（CVSS Medium）に対応。Origin Confusion により、リモートページが local-only IPC コマンドを起動できる脆弱性。影響範囲は Tauri `>= 2.0.0, <= 2.11.0`。KakeiBon は完全オフライン desktop アプリで外部コンテンツを読み込まないため実害は限定的だが、防御層を維持するため早期適用

### CI / 内部

- GitHub Actions の Node.js 20 ランタイム廃止（2026-06-02 強制 Node 24 化、2026-09-16 ランナーから削除）に備え、`actions/checkout` / `actions/setup-node` / `actions/cache` を v5、`actions/setup-python` を v6 に更新
- Windows ランナー `windows-latest` の Visual Studio 2026 への自動移行（2026-06-08〜2026-06-15）を事前ビルド検証で確認済み（追加対応不要）

## [v2.1.0] - 2026-05-04

繰り返し予定入出金機能を追加するマイナーリリース。月給・公共料金・サブスクなどの定期取引を「ルール 1 件登録 → 期間内の予定取引を一括生成」できるようになった。

### 新機能

- **繰り返し予定入出金ルール**: `Admin > Recurring Rule` 画面で、周期・期間・テンプレート（金額・カテゴリ・口座・メモ）を 1 件のルールとして登録すると、期間内の `IS_SCHEDULED=1` 予定取引が一括生成される。生成された各予定取引はルール由来であることを `RULE_ID` で記録するが、テンプレート（ルール）と実データ（生成済み予定取引）は独立した存在として扱う設計
- **対応サイクル（v2.1.0 UI から作成可能）**: 日次（n 日毎、起点日指定）／月次（n 月毎、日付指定）／月次（n 月毎、第N週指定曜日）。Weekly / Yearly / 月末・月末代用モードはバックエンド全対応済みだが UI は v2.1.x 以降
- **第N週指定曜日**: 例「毎月第4木曜日」のような指定が可能。Zaim 等の競合では未対応の差別化要因（KakeiBon を作った主要動機の 1 つ）。第5週指定 = その月の最終週として扱う
- **土日祝シフト**: 生成日が土日祝に当たった場合、「前倒し（直前の平日）」「後倒し（直後の平日）」「変更なし」の 3 モードから選択可能。給料日（前倒し）／引落日（後倒し）の業務慣行に対応。連続休日（GW・年末年始）も平日まで遡る／進む
- **日本祝日マスタの自動生成**: `jpholiday` クレートを依存に追加し、起動時に「当年 -5 / +10 年」の 16 年分を `HOLIDAYS_STANDARD` に `INSERT OR IGNORE`。年や法改正に対するコード変更不要
- **ルール一覧 UI**: 登録済みルールの確認、件数表示、削除ボタン
- **削除モードの 2 択**: 「ルールのみ削除（生成された予定取引は単独取引として残す）」「ルールと生成済み予定取引を全て削除」をモーダルで明示的に選択

### 修正・改善

- **`PRAGMA foreign_keys = ON` を本番接続で有効化**: KakeiBon の SQLite 接続では従来 OFF（SQLite 既定値）のままだったため、宣言済みの `ON DELETE CASCADE` / `SET NULL` が全て無視されていた。今回の削除機能実装で発見・修正。今後は `TRANSACTIONS_DETAIL` などの既存 CASCADE も実際に効く
- **既存単発予定取引のマイグレーション**: v2.0.x で登録済みの `IS_SCHEDULED=1` 単発取引は、新規 `RULE_ID` カラムが NULL のまま自動扱い（ルール由来でない単発として正常認識される）

### スキーマ変更

- `TRANSACTIONS_HEADER` に `RULE_ID INTEGER`（FK ON DELETE SET NULL、新規 DB のみ宣言。既存 DB はアプリ層で整合性確保）
- `USERS` に `HOLIDAY_LOCALE TEXT DEFAULT 'JP'`、`WEEK_START_DAY INTEGER DEFAULT 1`
- 新規テーブル: `RECURRING_RULES`、`RECURRING_RULE_DETAILS`（`RULE_ID UNIQUE` で 1:1 制約）、`HOLIDAYS_STANDARD`、`HOLIDAYS_USER_CUSTOM`

### テスト

- `services::recurring` に 45 ケースのテスト追加（純粋関数 30 + ラウンドトリップ 8 + 検証エラー 6 + ISO 曜日マッピング 1）

### v2.1.x / v2.2.0 で対応予定

- Weekly / Yearly / 月末モード（DayOfMonthOrEnd / EndOfMonth）の UI 入力（バックエンドは対応済み）
- ルール編集機能（現状は「削除→再作成」で代替可能）
- 週始まり日設定 UI（Weekly UI と一緒に）
- 祝日カスタマイズ UI（HOLIDAYS_USER_CUSTOM）

---

## [v2.0.1] - 2026-05-01

v2.0.0 リリース後に発見された i18n 関連バグ・テスト基盤の不具合を修正したパッチリリース。

### 修正

- **設定テストのフラキー解消** (#23, PR #27): `settings::tests::test_save_and_reload` が並列実行時に約 5 回に 1 回失敗していた問題を修正。`env::set_var("HOME", ...)` がプロセス全体で共有されており、別テストの cleanup で同一の temp ディレクトリが消されていたのが原因。`tempfile` クレートを dev-dependencies に追加し、`SettingsManager::with_path()` を新設、各テストが独立した `TempDir` を持つ構造に書き換えた。`cargo test --release` 5 連続実行で 266/266 pass を確認
- **EN モードで Font Size メニューが日本語のまま** (#25, PR #28): 言語切替後にトップメニューの Font Size サブ項目（Small/Medium/Large/Custom 相当）が翻訳されない問題を修正。`menu.js` の `handleLanguageChange()` に `setupFontSizeMenu()` の再描画呼び出しを追加。Font Size メニュー項目は `data-i18n` 属性なしで動的生成されているため `i18n.updateUI()` の対象外だった
- **Font Size メニュー再描画漏れを 8 画面に展開** (#31, PR #32): #25 では `menu.js` のみ修正されていたが、ダッシュボード・各管理画面・集計画面など 8 画面にも独自の `handleLanguageChange` / `changeLanguage` 関数があり、同じ漏れが残っていた。各画面に 1 行ずつ `await setupFontSizeMenu();` を追加
- **Language メニューの表示が画面ごとに不統一** (#26, PR #29): 9 画面のうち 3 つの異なる表示パターンが混在していた問題（`English / 日本語` mix、`English / Japanese` localized、`en / ja` raw code）。バックエンド `get_language_names` を「言語コード自身のロケール」で resource 引きするネイティブ表記モードに変更し、フロント 4 ファイル（menu.js, dashboard.js, category-management.js, aggregation.js）のハードコード/バグを修正。GitHub や Wikipedia と同じ言語切替慣習に統一。`category-management.js` は `Vec<(String,String)>` をオブジェクトとして読んでいた実装ミスがあり、`aggregation.js` はタプル配列に対して `Object.entries` を使っていた

### ドキュメント

- README に Screenshots セクションを追加（ダッシュボード・入出金編集・明細編集・ユーザー管理の 4 枚）

### 開発体験 / メンテナンス

- `tempfile` を dev-dependencies に追加（テスト独立化のため）

### 既知の課題

- 9 ファイルで `setupLanguageMenu` / `handleLanguageChange` が独立に実装されている duplication が、今回の #25 / #26 / #31 のドリフトの根本原因。**#30** で共通モジュール化のリファクタとして起票済み。今回はパッチスコープ重視で個別修正に留めた

---

## [v2.0.0] - 2026-05-01

税計算ロジックの全面刷新を含むメジャーリリース。明細単位で税計算→丸めを行ってから集計していた従来方式では、丸め誤差が累積して集計値がレシートの実額と一致しないケースがあった（4月の食費集計で 107 円差が判明したのが発端）。本リリースで、計算式を「1 取引内では税率ごとに SUM(税抜) → 税計算 → ヘッダーの TAX_ROUNDING_TYPE で丸め → 税率合算」「取引をまたぐ集計では既に整数化された値をそのまま SUM、追加丸めしない」に統一した。

### 破壊的変更

- **AMOUNT のセマンティクス**: 取引明細の `AMOUNT` は税抜額固定として扱う。`AMOUNT_INCLUDING_TAX` は UI / DB ともに残し、税込表示用の派生値とする
- **集計クエリの全面書き換え**: 明細レベルのサブクエリで税込/税抜を判定し、ヘッダー単位で丸めた値を集計する方式へ。重複計上バグと累積誤差を解消（commit `dc720521`）

### 新機能

- **ヘッダー TOTAL_AMOUNT の自動再計算**（commits `984987d5` `d600a2a4`）: 明細編集・ヘッダー編集後にプロンプトを表示し、「OK で自動値で上書き／キャンセルで手動値維持」の選択を提供
- **税方式変更時のリアルタイムプレビュー**（commit `31cadb09`）: ヘッダー編集モーダルで税方式（税抜/税込/丸め方式）を変更すると、合計欄が即座に再計算されて表示される（フロント JS 純関数 + Jest テスト）
- **一括再計算 + ワンクリックロールバック**（commits `83d90e78` `f7d61a13`）: ダッシュボードに「データメンテナンス」セクションを追加。実行前に DB ファイルを自動バックアップし、不本意な結果になった場合は 1 クリックで元の状態に戻せる
- **パターンマッチ式 recalc**（commit `b6cbab91`）: ユーザーが入力した `TOTAL_AMOUNT` を正として、4 パターン（税抜 floor / half-up / ceil + 税込）を総当たりで検証。一致するパターンが見つかれば `TAX_ROUNDING_TYPE` / `TAX_INCLUDED_TYPE` を補正、一致しない場合のみ `TOTAL_AMOUNT` を上書き。詳細な変更ログを表示
- **口座別残高スナップショット**（commit `f888c8bc`）: ダッシュボード上部に口座ごとの残高パネルを追加。元データとの突き合わせ検証に使える

### 修正

- **ceil 丸めで 1 円欠落**（commit `7bd04550`）: SQLite の `CAST(-x/100 AS INTEGER)` イディオムが trunc-toward-zero の影響で実際は floor になっていた。`(x + 99) / 100` への書き換えで ceil として正しく動作するよう修正。Rust 側 / JS 側は最初から正しかったので影響範囲は SQL のみ
- **SQLite ATTACH / UPDATE / DETACH の同一接続化**（commit `7d844f7c`）: 一括再計算で別接続が DETACH を見られず NOT FOUND になる不具合を解消
- **ダッシュボードカラムのスクロール**（commit `6e27e3f2`）: コンテンツがビューポートを超えるときにカラム内でスクロールできるよう修正

### 開発体験 / メンテナンス

- **@tauri-apps/cli を ^2.11.0 に更新**（commit `d354b689`）

### バージョン方針

`AMOUNT` のセマンティクス変更は API レベルの破壊的変更に相当するため MAJOR を上げて v2.0.0 とした。データベースのスキーマ変更はないので、既存ユーザーは特別な移行作業なしにアップデート可能。集計値が以前と異なる場合があるが、これは丸め誤差の修正によるもので、新しい値の方がレシート実額と一致する。

---

## [v1.2.2] - 2026-04-30

### 修正

- **明細一覧画面のフィルタ**: 中分類（CATEGORY2_CODE）・小分類（CATEGORY3_CODE）によるフィルタが効かず、親カテゴリの全件が返されてしまう不具合を修正
  - `get_transactions` 関数で引数が `let _ = ...` で破棄されていたバグ
  - `EXISTS` サブクエリでヘッダー行数を維持しつつフィルタを適用
  - 空文字列は「フィルタなし」として扱う仕様に統一
  - 回帰防止用のテストを追加

### CI / セキュリティ

- **GitHub Actions ワークフロー**: `feature-branch-test.yml` に最小権限（`contents: read`）を明示
- **テストカバレッジ成果物の整理**: `res/tests/coverage/` 配下の自動生成ファイルがリポジトリに紛れ込んでいたため除去
- **Code Scanning ベースライン整備**: 既存アラート 26 件を判定・整理（誤検知の dismiss と本物の修正）
- **Dependabot アラート整理**: GHSA-cq8v-f236-94qc（rand 間接依存）を `tolerable_risk` で dismiss

### ドキュメント

- セッション初期コンテキスト（CLAUDE.md / `.github/copilot-instructions.md`）を圧縮
- 税計算ロジックリファクタプランを追加（v2.0.0 へ向けた設計文書）
- プロジェクト固有スラッシュコマンド `/i18n-add` と `/release` を追加
- リリース手順書のスクリプト名誤記を修正（`pre-release-check.sh` → `check-release.sh`）

---

## [v1.2.1] - 2026-04-24

### 修正

- **口座管理画面**: NONE口座（内部用「未指定」口座）を一覧から非表示に変更
  - ユーザーが誤ってNONE口座を編集できてしまう問題を防止
- **明細管理画面**: 明細追加モーダルのフォーカス改善
  - モーダル表示時に品目名フィールドへ自動フォーカス
  - スクロール位置のずれを防止（`preventScroll`対応）

---

## [v1.2.0] - 2026-04-19

### 新機能

- **予定入出金（IS_SCHEDULED）**: 入出金データに「予定」フラグを追加
  - 予定入出金の登録・確定（予定→実績への変換）
  - 一覧画面で予定と実績を視覚的に区別（背景色・バッジ表���）
  - デフォルトで予定を除外、チェックボックスで含める切替
- **集計機能の予定入出金フィルター**: 全5種（月次・日次・週次・期間・年次）に対応
- **集計の未来日付制限撤廃**: 予定入出金の集計に対応
- **週次集計の集計対象週表示**: 基準日選択時にリアルタイムで対象週範囲を表示
- **集計金額の色分け**: 収入（緑）・支出（赤）を視覚的に区別

### 国際化

- 集計エラーメッセージのi18n化（英語ハードコードから日英対応へ）
- 予定入出金関連の日英リソース追加（34エントリ）

### テスト

- バックエンド: 248テスト
- フロントエンド: 216テスト

---

## [v1.1.2] - 2026-04-16

### セキュリティ

- **randクレートのアップグレード**: v0.8 → v0.9（GHSA-cq8v-f236-94qc対応）
  - Dependabot Alert #13への対応
  - `thread_rng().gen()` → `rand::random()` へのAPI移行

---

## [v1.1.1] - 2026-01-26

### セキュリティ・安定性向上

- **依存関係の更新**: 76パッケージを最新版に更新
- **未使用コードの整理**: デッドコードの削除と警告の解消
- **CI/CD改善**: リリースビルド完全性チェックの追加
  - `test-release-build`ジョブをワークフローに追加
  - `scripts/check-release.sh`スクリプトを追加

### テスト

- バックエンド: 201テスト
- フロントエンド: 599テスト
- 合計: 800テスト

---

## [v1.1.0] - 2026-01-07

### 追加

- **ダッシュボード機能**: Chart.jsによるグラフ表示
  - 月別収支推移グラフ
  - カテゴリ別円グラフ

---

## [未リリース] - 2025-11-10

### 追加

**feat(i18n): CATEGORY2_I18NとCATEGORY3_I18Nに日本語リソースを追加**

#### データベース初期化:
- CATEGORY2_I18Nテーブルに日本語リソースを追加（ユーザーごとに20件）
- CATEGORY3_I18Nテーブルに日本語リソースを追加（ユーザーごとに126件）
- `res/sql/default_categories_seed.sql`を更新し、日本語と英語の両方のリソースを含めた
- I18Nエントリー総数: CATEGORY2_I18N 40件(ja+en)、CATEGORY3_I18N 252件(ja+en)

#### 一貫性の向上:
- すべてのカテゴリI18Nテーブル（CATEGORY1_I18N、CATEGORY2_I18N、CATEGORY3_I18N）で一貫したバイリンガルサポートを実現
- データベース初期化時に日本語リソースが自動投入されるようになった
- 費目管理UIで日本語名が正しく表示されるようになった

### 修正

**fix(account): AccountとAccountTemplate構造体にsqlxマッピング属性を追加**

#### バグ修正:
- `src/services/account.rs`の`AccountTemplate`構造体に`#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]`属性を追加
- `src/services/account.rs`の`Account`構造体に`#[sqlx(rename_all = "SCREAMING_SNAKE_CASE")]`属性を追加
- SQLiteの大文字カラム名とRustの小文字フィールド名のマッピング問題を修正
- ユーザー登録時の「no column found for name: template_id」エラーを解決

---

## [初期リリース] - 2025-10-25

### 追加 - Commit 1 (8e20ede3b7dfd7cdd3c5bec0590bbca15e252f40)

**docs: ドキュメントを言語別に整理 & consts.defをconsts.rsにリネーム**

#### ドキュメントの整理:
- 日英混在のドキュメントを言語別ディレクトリに分離
- `docs/ja/`に日本語版を配置
- `docs/en/`に英語版を配置
- 将来的な多言語対応に備えた構成

#### ドキュメントの改善:
- テストセクションを「実装済み」と「今後の実装予定」に明確に分離
- 非選択状態の説明を正確に修正（グレーの枠線 #666）
- 「視力の弱い方（ロービジョンの方）」の表記に統一
- より柔らかい表現に修正

#### ファイルリネーム:
- `res/consts.def` → `res/consts.rs` (Rustの命名規則に準拠)

#### ドキュメントポリシー:
今後、新しい言語のドキュメントは対応する言語ディレクトリに配置
- 例: 中国語 → `docs/zh/`
