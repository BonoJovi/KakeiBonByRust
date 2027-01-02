# フロントエンドテストインデックス

JavaScript のフロントエンドテストの一覧です。

**最終更新**: 2026-12-31 JST

件数は各項目を書いた時点のもので、遅れることがあります。現在の件数は `npm test` で表示されます。ここに載せたファイルが今もあることは `docs-sync` の確認で検査します。

---

## 目次

- [画面別テスト](#画面別テスト)
  - [pages/index-setup-validation.test.js](#pagesindex-setup-validationtestjs)
  - [pages/user-management-admin-validation.test.js](#pagesuser-management-admin-validationtestjs)
  - [pages/user-management-self-edit-validation.test.js](#pagesuser-management-self-edit-validationtestjs)
- [機能別テスト](#機能別テスト)
  - [transaction-detail-tax-calculation.test.js](#transaction-detail-tax-calculationtestjs)
  - [toast.test.js](#toasttestjs)
  - [custom-validity.test.js](#custom-validitytestjs)
  - [tax-calc.test.js](#tax-calctestjs)
  - [pages/transaction-detail-draft-storage.test.js](#pagestransaction-detail-draft-storagetestjs)
  - [pages/transaction-detail-product-link.test.js](#pagestransaction-detail-product-linktestjs)
  - [pages/transaction-detail-form-page.test.js](#pagestransaction-detail-form-pagetestjs)
  - [pages/product-management-product-draft.test.js](#pagesproduct-management-product-drafttestjs)
  - [pages/manufacturer-management-product-draft.test.js](#pagesmanufacturer-management-product-drafttestjs)
  - [modal-double-submit.test.js](#modal-double-submittestjs)
  - [modal-stale-save-close.test.js](#modal-stale-save-closetestjs)
  - [modal-utils-focus-trap.test.js](#modal-utils-focus-traptestjs)
  - [header-recalc-focus-trap.test.js](#header-recalc-focus-traptestjs)
  - [pages/recurring-rule-delete-focus-trap.test.js](#pagesrecurring-rule-delete-focus-traptestjs)
  - [pages/transaction-detail-focus-trap.test.js](#pagestransaction-detail-focus-traptestjs)
  - [nav-button-and-amount-style.test.js](#nav-button-and-amount-styletestjs)
  - [indicators-wrap.test.js](#indicators-wraptestjs)
  - [pages/product-management-side-trip-return.test.js](#pagesproduct-management-side-trip-returntestjs)
  - [pages/manufacturer-management-side-trip-return.test.js](#pagesmanufacturer-management-side-trip-returntestjs)
  - [master-crud.test.js](#master-crudtestjs)
  - [attach-char-counter-ime.test.js](#attach-char-counter-imetestjs)
  - [aggregation-error-translate.test.js](#aggregation-error-translatetestjs)
  - [aggregation-latest-request.test.js](#aggregation-latest-requesttestjs)
  - [parse-amount-strict.test.js](#parse-amount-stricttestjs)
  - [format-amount.test.js](#format-amounttestjs)
  - [format-local-date.test.js](#format-local-datetestjs)
  - [period-end-date.test.js](#period-end-datetestjs)
  - [period-containing.test.js](#period-containingtestjs)
  - [aggregation-render-unspecified.test.js](#aggregation-render-unspecifiedtestjs)
  - [pages/transaction-detail-page.test.js](#pagestransaction-detail-pagetestjs)
  - [pages/transaction-detail-included-typing.test.js](#pagestransaction-detail-included-typingtestjs)
  - [pages/transaction-detail-unreachable-included-price.test.js](#pagestransaction-detail-unreachable-included-pricetestjs)
  - [pages/transaction-detail-hidden-category.test.js](#pagestransaction-detail-hidden-categorytestjs)
  - [pages/transaction-detail-product-suggest.test.js](#pagestransaction-detail-product-suggesttestjs)
  - [pages/transaction-management-page.test.js](#pagestransaction-management-pagetestjs)
  - [pages/user-management-page.test.js](#pagesuser-management-pagetestjs)
  - [pages/user-management-reset-log.test.js](#pagesuser-management-reset-logtestjs)
  - [pages/user-management-delete-last-user.test.js](#pagesuser-management-delete-last-usertestjs)
  - [pages/user-management-delete-page.test.js](#pagesuser-management-delete-pagetestjs)
  - [pages/index-logout-hides-user-setup.test.js](#pagesindex-logout-hides-user-setuptestjs)
  - [pages/index-login-page.test.js](#pagesindex-login-pagetestjs)
  - [pages/file-menu-handlers.test.js](#pagesfile-menu-handlerstestjs)
  - [pages/recurring-rule-page.test.js](#pagesrecurring-rule-pagetestjs)
  - [pages/recurring-rule-account-required.test.js](#pagesrecurring-rule-account-requiredtestjs)
  - [pages/recurring-rule-double-submit.test.js](#pagesrecurring-rule-double-submittestjs)
  - [pages/recurring-rule-period-range.test.js](#pagesrecurring-rule-period-rangetestjs)
  - [pages/recurring-rule-anchor-follows-start.test.js](#pagesrecurring-rule-anchor-follows-starttestjs)
  - [pages/product-management-edit-manufacturer-roundtrip.test.js](#pagesproduct-management-edit-manufacturer-roundtriptestjs)
  - [pages/recurring-rule-derived-total.test.js](#pagesrecurring-rule-derived-totaltestjs)
  - [pages/recurring-rule-cycle-options.test.js](#pagesrecurring-rule-cycle-optionstestjs)
  - [pages/recurring-rule-cycle-label-i18n.test.js](#pagesrecurring-rule-cycle-label-i18ntestjs)
  - [pages/recurring-rule-date-order.test.js](#pagesrecurring-rule-date-ordertestjs)
  - [pages/recurring-rule-reset.test.js](#pagesrecurring-rule-resettestjs)
  - [pages/recurring-rule-rounding-recalc.test.js](#pagesrecurring-rule-rounding-recalctestjs)
  - [pages/menu-i18n-seed.test.js](#pagesmenu-i18n-seedtestjs)
  - [pages/i18n-literal-user-text.test.js](#pagesi18n-literal-user-texttestjs)
  - [pages/dashboard-balance-header.test.js](#pagesdashboard-balance-headertestjs)
  - [pages/transaction-list-none-account-label.test.js](#pagestransaction-list-none-account-labeltestjs)
  - [pages/transaction-list-account-missing.test.js](#pagestransaction-list-account-missingtestjs)
  - [pages/transaction-list-summary.test.js](#pagestransaction-list-summarytestjs)
  - [pages/transaction-detail-none-account-label.test.js](#pagestransaction-detail-none-account-labeltestjs)
  - [pages/dashboard-balance-sign.test.js](#pagesdashboard-balance-signtestjs)
  - [pages/dashboard-default-period.test.js](#pagesdashboard-default-periodtestjs)
  - [pages/dashboard-stale-reload.test.js](#pagesdashboard-stale-reloadtestjs)
  - [single-flight.test.js](#single-flighttestjs)
  - [pages/product-management-page.test.js](#pagesproduct-management-pagetestjs)
  - [pages/product-management-link-draft.test.js](#pagesproduct-management-link-drafttestjs)
  - [pages/shop-management-disabled.test.js](#pagesshop-management-disabledtestjs)
  - [pages/shop-management-side-trip-back.test.js](#pagesshop-management-side-trip-backtestjs)
  - [pages/shop-management-no-side-trip-back.test.js](#pagesshop-management-no-side-trip-backtestjs)
  - [pages/transaction-management-disabled-shop.test.js](#pagestransaction-management-disabled-shoptestjs)
  - [pages/account-management-disabled.test.js](#pagesaccount-management-disabledtestjs)
  - [pages/account-management-save-error-keeps-form.test.js](#pagesaccount-management-save-error-keeps-formtestjs)
  - [pages/account-management-validation-i18n.test.js](#pagesaccount-management-validation-i18ntestjs)
  - [pages/account-management-code-max-length.test.js](#pagesaccount-management-code-max-lengthtestjs)
  - [pages/transaction-management-disabled-account.test.js](#pagestransaction-management-disabled-accounttestjs)
  - [pages/transaction-management-category1-has-details.test.js](#pagestransaction-management-category1-has-detailstestjs)
  - [pages/transaction-management-cancellation.test.js](#pagestransaction-management-cancellationtestjs)
  - [modal-open-awaits-onopen.test.js](#modal-open-awaits-onopentestjs)
  - [pages/transaction-management-restore-draft.test.js](#pagestransaction-management-restore-drafttestjs)
  - [pages/transaction-management-shop-roundtrip-draft.test.js](#pagestransaction-management-shop-roundtrip-drafttestjs)
  - [pages/transaction-management-rejected-save-keeps-form.test.js](#pagestransaction-management-rejected-save-keeps-formtestjs)
  - [pages/transaction-management-restore-disabled-shop.test.js](#pagestransaction-management-restore-disabled-shoptestjs)
  - [pages/transaction-management-restore-reopened.test.js](#pagestransaction-management-restore-reopenedtestjs)
  - [pages/transaction-management-add-account-groups.test.js](#pagestransaction-management-add-account-groupstestjs)
  - [pages/aggregation-monthly-page.test.js](#pagesaggregation-monthly-pagetestjs)
  - [pages/aggregation-yearly-total-count.test.js](#pagesaggregation-yearly-total-counttestjs)
  - [pages/aggregation-default-period-monthly.test.js](#pagesaggregation-default-period-monthlytestjs)
  - [pages/aggregation-default-period-yearly.test.js](#pagesaggregation-default-period-yearlytestjs)
  - [pages/aggregation-monthly-stale.test.js](#pagesaggregation-monthly-staletestjs)
  - [pages/aggregation-daily-stale.test.js](#pagesaggregation-daily-staletestjs)
  - [pages/aggregation-weekly-stale.test.js](#pagesaggregation-weekly-staletestjs)
  - [pages/aggregation-period-stale.test.js](#pagesaggregation-period-staletestjs)
  - [pages/aggregation-yearly-stale.test.js](#pagesaggregation-yearly-staletestjs)
  - [pages/aggregation-monthly-language-change.test.js](#pagesaggregation-monthly-language-changetestjs)
  - [pages/aggregation-daily-language-change.test.js](#pagesaggregation-daily-language-changetestjs)
  - [pages/aggregation-weekly-language-change.test.js](#pagesaggregation-weekly-language-changetestjs)
  - [pages/aggregation-period-language-change.test.js](#pagesaggregation-period-language-changetestjs)
  - [pages/aggregation-yearly-language-change.test.js](#pagesaggregation-yearly-language-changetestjs)
  - [language-menu-late-render.test.js](#language-menu-late-rendertestjs)
  - [pages/dashboard-bar-top10.test.js](#pagesdashboard-bar-top10testjs)
  - [pages/dashboard-recalc-confirm.test.js](#pagesdashboard-recalc-confirmtestjs)
  - [confirm-dialog.test.js](#confirm-dialogtestjs)
  - [no-native-confirm.test.js](#no-native-confirmtestjs)
  - [pages/index-admin-recovery.test.js](#pagesindex-admin-recoverytestjs)
  - [pages/index-upgrade-login.test.js](#pagesindex-upgrade-logintestjs)
  - [pages/index-missing-common-database.test.js](#pagesindex-missing-common-databasetestjs)
  - [pages/index-setup-page.test.js](#pagesindex-setup-pagetestjs)
  - [pages/category-management-page.test.js](#pagescategory-management-pagetestjs)
  - [pages/category-management-move-buttons.test.js](#pagescategory-management-move-buttonstestjs)
  - [pages/transaction-management-filter-hidden-category.test.js](#pagestransaction-management-filter-hidden-categorytestjs)
  - [pages/transaction-management-save-before-details.test.js](#pagestransaction-management-save-before-detailstestjs)
  - [pages/transaction-management-edit-roundtrip.test.js](#pagestransaction-management-edit-roundtriptestjs)
  - [pages/transaction-management-edit-accounts.test.js](#pagestransaction-management-edit-accountstestjs)
  - [pages/transaction-management-edit-shop.test.js](#pagestransaction-management-edit-shoptestjs)
  - [pages/transaction-management-edit-modal-errors.test.js](#pagestransaction-management-edit-modal-errorstestjs)
  - [pages/transaction-management-amounts.test.js](#pagestransaction-management-amountstestjs)
  - [pages/transaction-management-account-required.test.js](#pagestransaction-management-account-requiredtestjs)
  - [pages/user-management-password-page.test.js](#pagesuser-management-password-pagetestjs)
  - [pages/user-management-nonadmin-page.test.js](#pagesuser-management-nonadmin-pagetestjs)
  - [pages/index-setup-password-length.test.js](#pagesindex-setup-password-lengthtestjs)
  - [release-bundle-excludes-tests.test.js](#release-bundle-excludes-teststestjs)
- [集計機能テスト](#集計機能テスト)
  - [aggregation-daily.test.js](#aggregation-dailytestjs)
  - [aggregation-weekly.test.js](#aggregation-weeklytestjs)
  - [aggregation-monthly.test.js](#aggregation-monthlytestjs)
  - [aggregation-yearly.test.js](#aggregation-yearlytestjs)
  - [aggregation-period.test.js](#aggregation-periodtestjs)
- [共通ヘルパー (jest 総計に含めない)](#共通ヘルパー-jest-総計に含めない)
  - [aggregation-test-helpers.js](#aggregation-test-helpersjs)
  - [pages/_user-self-edit-checks.js](#pages_user-self-edit-checksjs)

---

## 画面別テスト

### pages/index-setup-validation.test.js

実際の起動画面 (index.html + menu.js) の管理者登録フォームとユーザー登録フォームで、登録前の入力チェックを確かめる。2 つのフォームで同じケースを試す (`describe.each`、各 17 件)。チェックの順はユーザー名 → パスワード (空・空白だけ → 16 文字未満) → 確認入力。文字数はバックエンドと同じくコードポイントで数える。

**テスト数**: 34件 (17件 × 2 フォーム)

| テスト | 説明 |
|--------|------|
| `should refuse with the right message and not register when %s` (11 ケース) | ユーザー名が空・空白とタブだけ → `error.username_required`、パスワードが空・空白 16 文字 → `error.password_empty`、15 文字・15 文字だが UTF-16 で 19 単位 (`password🔐🔐🔐🔐123`) → `error.password_too_short`、確認入力が 1 文字違い・大文字小文字違い・空 → `error.password_mismatch`、ユーザー名が空でパスワードも短い → ユーザー名のメッセージ、短くて確認入力も違う → 短すぎのメッセージ。いずれも `register_admin` / `register_user` を呼ばない |
| `should register with the password as typed when %s` (5 ケース) | ちょうど 16 文字、絵文字を含む 16 文字、記号入り、日本語、前後に空白があるパスワードは、そのまま送って登録する |
| `should register the user name without surrounding spaces when it has them` | ユーザー名の前後の空白は取り除いて送る |

**ファイル**: tests/frontend/pages/index-setup-validation.test.js

---

### pages/user-management-admin-validation.test.js

実際のユーザー管理画面 (管理者でログイン) で、ユーザーの追加と編集の入力チェックを確かめる。自分自身の編集は共通の確認 [pages/_user-self-edit-checks.js](#pages_user-self-edit-checksjs) を使う。

**テスト数**: 33件 (追加 12 + 他ユーザーの編集 5 + 自分の編集 16)

| テスト | 説明 |
|--------|------|
| `should show the required message under the user name and not add when %s` (2 ケース) | ユーザー名が空・空白とタブだけなら、ユーザー名欄の下に `validation.required` を出し、追加しない |
| `should refuse with the right message and not add when %s` (5 ケース) | 確認入力が違う・空 → `error.password_mismatch`、15 文字・UTF-16 で 19 単位の 15 文字 → `error.password_too_short`、短くて確認入力も違う → `error.password_mismatch` (一致確認が先) |
| `should not submit the form when the Save button is pressed with no password` | パスワード欄は必須なので、空のまま保存ボタンを押しても送信されない |
| `should add the user with the password as typed when %s` (3 ケース) | ちょうど 16 文字、絵文字を含む 16 文字、日本語のパスワードで `create_general_user` を呼ぶ |
| `should add the user name without surrounding spaces when it has them` | ユーザー名の前後の空白は取り除いて送る |
| `should show the new password fields without the current password when another user's row is edited (L23)` | 他のユーザーの編集では「現在のパスワード」欄を隠し、新しいパスワード欄と確認欄 (必須ではない) と案内文を出す (潜在監査 L23) |
| `should rename that user when the user name is changed` | 他のユーザーは `update_general_user_info` で名前だけ変える |
| `should set the new password and the new name together when a new password is entered (L23)` | 新しいパスワードを入力すると `reset_general_user_password` で名前と一緒に保存し、`update_general_user_info` は呼ばない (潜在監査 L23) |
| `should check the new password before sending it when it is too short (L23)` | 16 文字未満なら `error.password_too_short` を出し、送らない (潜在監査 L23) |
| `should explain the refusal when the user has encrypted data (L23)` | 暗号化データがあるため断られたら `user_mgmt.reset_password_encrypted_data` を表示する (潜在監査 L23) |

**ファイル**: tests/frontend/pages/user-management-admin-validation.test.js

---

### pages/user-management-self-edit-validation.test.js

実際のユーザー管理画面 (一般ユーザーでログイン) で、自分自身の編集の入力チェックを確かめる。中身は共通の確認 [pages/_user-self-edit-checks.js](#pages_user-self-edit-checksjs) で、`update_general_user_info` は呼ばず、`update_general_user_with_reencryption` で保存する。

**テスト数**: 16件

**ファイル**: tests/frontend/pages/user-management-self-edit-validation.test.js

---

## 機能別テスト

### transaction-detail-tax-calculation.test.js

取引明細の税計算機能のテスト。

**テスト数**: 33件 (jest 実測)

すべて `res/js/detail-tax-calc.js` の本物の関数を呼ぶ。

| テストカテゴリ | 説明 |
|--------------|------|
| `calculateFromExcluding` — 税率・上限・丸め (9件) | 税率 10 / 8 / 5 / 0 / 100 % の税額と税込額、1 円 (税 0)、上限 999,999,999 円、丸め区分 1 (四捨五入)・2 (切り上げ) での 33.3 円の丸め |
| `calculateFromIncluding` — 割り切れる分割と上限 (10件) | 1100 円 (10 %)・1080 円 (8 %)・366 円 (10 %、切り捨て / 切り上げ)・325 円 (8 %、切り捨て / 切り上げ) の分割、1 円、上限の税込額、777 円 → 税込 854 円 → 777 円の往復 (切り捨て)、四捨五入では 854 円が 776 + 78 に分かれること |
| 三者自動整合 (Fable-5 #8) | `calculateFromIncluding` の pure helper: `excluded + tax` は常に入力した税込額。`tax = round(excluded * rate)` を満たす分割があればそれを使う |
| 入力不能な税込額 (潜在スキャン scan2-T2) | 税抜の式で表せない税込額 (10 %・切り捨ての 1000 円など) も入力どおり残し、税額は `税込 - 税抜` で切り出す。1〜10,000 円 × 8/10 % × 3 丸めで全額が保たれることを確認 |
| pure helper 経路 | `calculateFromExcluding` / `applyTaxRounding` の直接テスト (floor / half-up / ceil / unknown default) |

**ファイル**: tests/frontend/transaction-detail-tax-calculation.test.js

---

### toast.test.js

共有 `toast.js` (bottom-right transient notification) の動作テスト。マウント処理・レンダリング・variant 分岐・自動消去タイマー。

**テスト数**: 14件

| テストカテゴリ | 説明 |
|--------------|------|
| マウント | style/container の自己マウント、多重マウント抑止 |
| レンダリング | メッセージ表示、variant クラス、複数トーストの並び |
| クリア | `clearAllToasts()` の挙動、setTimeout との整合 |

**ファイル**: tests/frontend/toast.test.js

---

### custom-validity.test.js

入力チェックの吹き出しを UI の言語で出す (`res/js/custom-validity.js`)。保存時はブラウザ標準のチェック (required / min / max / step) が先に走り、WebKitGTK の英語の吹き出しが出る。日本語化していたのは「必須」だけで、入出金ウィンドウの合計金額にマイナス値を入れると英語の吹き出しが出ていた。明細・繰り返し予定・起算日・費目の表示順など、ほかの数値欄も同じだった。

**テスト数**: 11件

| テスト | 説明 |
|--------|------|
| `should give the min message with the min value when a number is below min` | `min` 未満は `validation.min_value` (min の値を埋め込む) |
| `should give the max message with the max value when a number is above max` | `max` 超過は `validation.max_value` (max の値を埋め込む) |
| `should give the whole-number message when a fraction is typed` | 小数 (step 不一致) は `validation.integer` |
| `should give the required message when a required field is empty` | 必須欄が空なら従来どおり `validation.required` |
| `should give the number message when a number field cannot be read as a number` | 数値欄で数値として読めない値 (badInput) は `validation.number` |
| `should give the date message, not the number one, when a date is only partly filled in` | 日付欄の一部だけ入力 (badInput) は数値用ではなく `validation.date_incomplete` (Devin #267 レビュー対応) |
| `should give the date-time message when a date-time is only partly filled in` | 日時欄の一部だけ入力は `validation.datetime_incomplete` |
| `should leave the WebView message when another field type has bad input` | それ以外の型の badInput は差し替えず WebView 標準の文言のまま |
| `should clear the message when the value changes so the next submit checks again` | 値を変えるとメッセージを消し、次の保存で改めて判定する |
| `should replace the message from an earlier submit when the value is checked again` | コードで値が変わった場合も、次の判定で前回のメッセージを置き換える |
| `should give the min message for a negative total amount when the transaction form is submitted` | 実際の入出金フォームで合計金額 -5 は `min=0` のメッセージになる |

**ファイル**: tests/frontend/custom-validity.test.js

---

### tax-calc.test.js

税計算ユーティリティのテスト (`tax-calc.js`)。税抜⇔税込変換、丸めモード。

**テスト数**: 12件

| テストカテゴリ | 説明 |
|--------------|------|
| 税抜→税込 | 8%/10% での加算計算 |
| 税込→税抜 | 8%/10% での逆算 |
| 丸め処理 | floor / round / ceil の 3 モード |
| エッジケース | 0円、端数 |
| 内税/外税 (潜在監査 H5/L1) | AMOUNT は常に税抜。外税は AMOUNT を税率単位で gross-up (税額 0 円の少額明細も)、内税は AMOUNT_INCLUDING_TAX を合算し欠損行は導出 |

**ファイル**: tests/frontend/tax-calc.test.js

---

### pages/transaction-detail-draft-storage.test.js

明細画面の下書き (明細 → 商品マスタ往復の間 sessionStorage に置く入力内容) のテスト。本物の `transaction-detail-management.js` を読み込み、公開されている `persistDraft` / `consumeDraft` / `clearDraft` を呼ぶ (画面の起動はしない)。

**テスト数**: 6件

| テスト | 説明 |
|--------|------|
| `should return the same payload when a draft is persisted and then consumed` | 保存した下書きがそのまま読み出せる |
| `should return null from consume when nothing is stored` | 何も無ければ null |
| `should return null and clear storage when the stored draft is malformed JSON` | 壊れた JSON は null を返し、保存内容を消す |
| `should remove the persisted entry when clearDraft is called` | `clearDraft` で保存内容が消える |
| `should overwrite the earlier draft when persist is called again` | 2 回目の保存が前の下書きを上書きする |
| `should keep detail_id and selected_product_id when an edit-mode draft makes a round trip` | 編集中の下書きは `detail_id` と `selected_product_id` を保つ |

**ファイル**: tests/frontend/pages/transaction-detail-draft-storage.test.js

---

### pages/transaction-detail-product-link.test.js

本物の明細画面を起動し、品名の商品候補と商品の紐付け (隠し欄 `#product-id`) を試すテスト。

**テスト数**: 9件

| テスト | 説明 |
|--------|------|
| `should set the product id when a suggestion is picked` | 候補を選ぶと品名と商品 ID が入る |
| `should replace the product id when a different suggestion is picked` | 別の候補を選び直すと商品 ID が置き換わる |
| `should save without a product id when the user types after picking a suggestion` | 候補を選んだ後に文字を打つと紐付けが外れ、`productId` null で保存される |
| `should restore the product id when a product-linked detail is opened for editing` | 商品に紐付いた明細を編集で開くと商品 ID が戻る |
| `should have no product id when a free-text detail is opened for editing` | 自由入力の明細 (product_id null) を開くと商品 ID は空 |
| `should save a null product id when a detail without a product_id field is opened and saved` | product_id 項目の無い明細を開いて保存すると `productId` は null |
| `should clear the product id and the list when the detail window is opened again` | ウィンドウを開き直すと商品 ID と候補リストが消える |
| `should show the newest answer with no item active when the search answers` | 候補リストは最新の答えを表示し、選択中の行は無い (Enter で何も選ばれない) |
| `should not show a pending answer when the detail window is opened again before it arrives` | 検索中にウィンドウを開き直すと、後から届いた答えは表示しない |

**ファイル**: tests/frontend/pages/transaction-detail-product-link.test.js

---

### pages/transaction-detail-form-page.test.js

実際の取引明細画面で、明細の入力フォームとヘッダー合計の表示を確かめる。旧 `transaction-detail-management.test.js` (テスト内で書いた値を確かめていた 47 件) の置き換え。

**テスト数**: 20件

| テスト | 説明 |
|--------|------|
| `should save no medium or minor category when neither is chosen` | 中分類も小分類も選ばずに保存すると、両方 null で送る |
| `should save no minor category when only the medium category is chosen` | 中分類だけ選んで保存すると、小分類は null で送る |
| `should clear the minor category choices when the medium category is cleared` | 中分類を選び直して空に戻すと、小分類の選択肢が「選択」だけになる |
| `should reject the amount on its field before saving when the tax-excluded amount is negative` | 税抜金額が -100 だと、保存前にその欄に `common.error_amount_not_integer` を出し、保存しない |
| `should save 0 yen when the amounts are 0` | 金額 0 円は保存できる |
| `should offer only 0, 8 and 10 percent with 10 selected when the detail window opens` | 税率の選択肢は 0 / 8 / 10 % だけで、10 % が選ばれている |
| `should send the tax rate as a number when the detail is saved` | 税率は数値で送られ、8 % に変えると税額・税込額も 8 % で送られる |
| `should reject the memo before saving when it is longer than 1000 characters` | 1001 文字のメモは保存前にメモ欄へ文字数超過を出し、保存しない |
| `should save the memo when it has 1000 characters outside the BMP` | 絵文字 1000 文字 (UTF-16 では 2000) のメモは保存できる (文字数はコードポイントで数える) |
| `should save no memo when the memo is empty` | 空のメモは null で送る |
| `should save no memo when the memo is only spaces` | 空白だけのメモは null で送る |
| `should recompute the tax and the tax-included amount when the rate changes after the tax-excluded amount was typed` | 税抜金額を入れたあとで税率を変えると、税抜金額はそのままで税額と税込額を計算し直す |
| `should keep the typed tax-included amount when the rate changes after it was typed` | 税込金額を入れたあとで税率を変えると、税込金額はそのままで税抜金額と税額を計算し直す |
| `should add 10 yen of tax to 105 yen at 10% when the header rounding type is 0` | ヘッダーの丸め区分 0 (切り捨て) では 105 円の税は 10 円 |
| `should add 11 yen of tax to 105 yen at 10% when the header rounding type is 1` | 丸め区分 1 (四捨五入) では 105 円の税は 11 円 |
| `should add 10 yen of tax to 104 yen at 10% when the header rounding type is 1` | 丸め区分 1 (四捨五入) では 104 円の税は 10 円 |
| `should add 11 yen of tax to 104 yen at 10% when the header rounding type is 2` | 丸め区分 2 (切り上げ) では 104 円の税は 11 円 |
| `should round the tax down when the header has no rounding type` | ヘッダーに丸め区分がなければ切り捨て |
| `should show the header total as ¥1,234,567 when the total is 1234567` | ヘッダーの合計 1234567 は `¥1,234,567` と表示 |
| `should show the header total as ¥0 when the total is 0` | ヘッダーの合計 0 は `¥0` と表示 |

**ファイル**: tests/frontend/pages/transaction-detail-form-page.test.js

---

### pages/product-management-product-draft.test.js

本物の商品マスタ画面を起動し、商品 → メーカーマスタの寄り道で使う商品の下書きを試すテスト。テストごとに URL を変えて画面を起動し直す。

**テスト数**: 7件

| テスト | 説明 |
|--------|------|
| `should save the window inputs and the transaction to return to when the user came from a detail` | 「メーカーマスタを開く」でウィンドウの入力と戻り先の入出金 (`?return_to=`) を下書きに保存する |
| `should save a null transaction to return to when the user came from the menu` | メニューから来た場合、戻り先は null |
| `should overwrite the earlier draft when the user leaves for the manufacturer master again` | もう一度寄り道すると下書きを上書きする |
| `should restore the window inputs and remove the draft when a draft is stored` | `?restore_product=1` で戻ると入力を復元して下書きを消し、「明細入力に戻る」を表示する |
| `should not offer "Back to detail entry" when the restored draft has no transaction to return to` | 戻り先の無い下書きでは「明細入力に戻る」を出さない |
| `should discard the draft and open no window when the stored draft is malformed JSON` | 壊れた下書きは捨て、ウィンドウを開かない |
| `should open no window when no draft is stored` | 下書きが無ければウィンドウを開かない |

**ファイル**: tests/frontend/pages/product-management-product-draft.test.js

---

### pages/manufacturer-management-product-draft.test.js

本物のメーカーマスタ画面を `?return_to_product=1` で起動し、追加したメーカーを商品の下書きに紐付ける処理を試すテスト。

**テスト数**: 6件

| テスト | 説明 |
|--------|------|
| `should not create a product draft when no draft is stored` | 下書きが無ければ作らない |
| `should leave the draft alone when the new manufacturer is not in the reloaded list` | 再読み込みした一覧に名前が無ければ下書きを変えない |
| `should write the new manufacturer id as a string when the manufacturer is in the reloaded list` | 一覧にあればメーカー ID を文字列 (`<select>` の値) で書き込む |
| `should keep all non-manufacturer fields when the manufacturer is linked` | メーカー以外の項目はそのまま |
| `should replace the manufacturer id when one was already selected` | 選択済みのメーカー ID を新しいメーカーで置き換える |
| `should leave the draft alone when the manufacturer master was opened from the menu` | メニューから開いた場合は下書きに触れない |

**ファイル**: tests/frontend/pages/manufacturer-management-product-draft.test.js

---

### modal-double-submit.test.js

共有 `Modal` クラス (`res/js/modal.js`) の `_handleSave` 再入ガードに対する回帰テスト（Fable-5 レビュー #D2 修正）。Save ボタン連打・Enter 連打で `onSave` が並行発火し、Rust マスタ CRUD 側の SELECT-then-INSERT 重複チェック（TOCTOU）を両方通過して 2 発目が生の `UNIQUE constraint failed` で失敗する経路を防ぐ。

**テスト数**: 6件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should call onSave only once when the form is submitted rapidly` | フォーム submit を短時間に3回発火 | onSave 呼び出しは1回のみ |
| `should disable the save button when onSave is still pending` | 保存中の Save ボタン状態 | disabled=true → 完了後 false |
| `should call onSave again when the modal is opened and submitted after a successful save` | 保存成功後に再オープン | 2回目の submit で onSave が発火 |
| `should reset the guard and call onSave again when a retry follows a failed save` | 保存失敗後のリトライ | ガードが解除されリトライ成功 |
| `should catch the onSave rejection at the listener when the form is submitted` | onSave が reject する状態でフォーム submit | rejection はリスナー内で捕捉され、未処理の rejection にならない。モーダルは開いたまま |
| `should call onSave only once when the save button is clicked rapidly` (saveButtonId パス) | Save ボタン ID 経由での連打 | onSave 呼び出しは1回のみ |

**ファイル**: tests/frontend/modal-double-submit.test.js

---

### modal-stale-save-close.test.js

共有 `Modal` クラス (`res/js/modal.js`) の保存セッションに対する回帰テスト (潜在監査 L22)。保存中にモーダルを閉じて開き直した後、先の保存が完了しても、開き直したモーダルを閉じたり保存ガードを解除したりしない。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should not close or reset a re-opened modal when an earlier save finishes (L22)` | 先の保存が完了しても、開き直したモーダルは開いたまま・ローディング表示も維持 |
| `should let a re-opened modal save when an earlier save is still pending (L22)` | 先の保存が未完了でも、開き直したモーダルから保存でき、完了時に閉じる |

**ファイル**: tests/frontend/modal-stale-save-close.test.js

---

### modal-utils-focus-trap.test.js

Modal クラスを使わないウィンドウ用の共通 `setupFocusTrap` (`res/js/modal-utils.js`)。WebKitGTK はボタン間で Tab のフォーカス移動をしないことがあるため、Tab / Shift+Tab のたびにトラップ側でフォーカスを動かす。トラップ付きウィンドウが重なって開いているときは、一番上 (文書順で後ろ) のウィンドウのトラップだけが動く。

**テスト数**: 11件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should wrap to the first element when Tab is pressed on the last usable one` | 最後の操作可能な要素で Tab | 最初の要素へ戻る |
| `should wrap to the last usable element when Shift+Tab is pressed on the first one (not a disabled button)` | 最初の要素で Shift+Tab | 無効なボタンを飛ばして最後の操作可能な要素へ |
| `should move focus into the window when Tab is pressed while focus is behind it` | 背後の要素にフォーカスがある状態で Tab | ウィンドウ内の最初の要素へ |
| `should move to the next usable element when Tab is pressed in the middle` | 途中の要素で Tab | 次の操作可能な要素へ (トラップ側で移動) |
| `should move to the previous usable element when Shift+Tab is pressed in the middle (skipping a hidden part)` | 途中の要素で Shift+Tab | 非表示部分を飛ばして前の要素へ |
| `should treat an Unidentified key with Shift as Shift+Tab when WebKitGTK reports it so` | Shift + `Unidentified` キー | Shift+Tab として扱う |
| `should not trap focus when the window is closed` | ウィンドウが閉じている状態で Tab | 何もしない |
| `should stop trapping when the returned function is called` | 戻り値の関数を呼んだ後に Tab | トラップしない |
| `should cycle forward through the upper window when Tab is pressed repeatedly` | トラップ付きウィンドウが 2 つ重なって開いた状態で Tab を繰り返す | 上のウィンドウ内を順に循環する (下のトラップは動かない) |
| `should cycle backward through the upper window when Shift+Tab is pressed repeatedly` | 同じ状態で Shift+Tab を繰り返す | 上のウィンドウ内を逆順に循環する |
| `should trap focus in the lower window again when the upper one is closed` | 上のウィンドウを閉じた後に Tab | 下のウィンドウのトラップが再び動く |

**ファイル**: tests/frontend/modal-utils-focus-trap.test.js

---

### header-recalc-focus-trap.test.js

ヘッダー合計の再計算確認 (`res/js/header-recalc.js`)。Modal クラスを使わず、Tab が背後のボタンへ抜けていた。トラップ追加後も WebKitGTK では Tab / Shift+Tab が効かなかった。

**テスト数**: 4件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should wrap to the first button when Tab is pressed on the last one` | 最後のボタンで Tab | 最初のボタンへ戻る |
| `should move to the other button when Shift+Tab is pressed on the last one` | 最後のボタンで Shift+Tab | もう一方のボタンへ |
| `should wrap to the last button when Shift+Tab is pressed on the first one` | 最初のボタンで Shift+Tab | 最後のボタンへ循環する |
| `should bring focus back inside when Tab is pressed while focus is behind the prompt` | 背後にフォーカスがある状態で Tab | 確認ウィンドウ内へ戻る |

**ファイル**: tests/frontend/header-recalc-focus-trap.test.js

---

### pages/recurring-rule-delete-focus-trap.test.js

実際の繰り返し予定画面を起動し、ルール削除ウィンドウのキー操作を確かめる。Tab が背後へ抜け、Esc でも閉じなかった。

**テスト数**: 4件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should wrap to the first button when Tab is pressed on the last one` | 最後のボタンで Tab | 閉じるボタンへ戻る |
| `should bring focus back inside when Tab is pressed while focus is behind the window` | 背後のフォームにフォーカスがある状態で Tab | ウィンドウ内へ戻る |
| `should move to the previous button when Shift+Tab is pressed on the last one` | 最後のボタンで Shift+Tab | 前のボタンへ |
| `should close the window without deleting when Esc is pressed` | Esc を押す | キャンセルと同じく閉じ、削除コマンドは呼ばない |

**ファイル**: tests/frontend/pages/recurring-rule-delete-focus-trap.test.js

---

### pages/transaction-detail-focus-trap.test.js

実際の明細画面を起動し、明細の追加/編集ウィンドウと削除ウィンドウのフォーカストラップを確かめる。Tab が背後のボタンへ抜けていた。

**テスト数**: 6件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should wrap to the close button when Tab is pressed on Save` | 追加/編集ウィンドウの保存で Tab | 閉じるボタンへ戻る |
| `should wrap to Save when Shift+Tab is pressed on the close button (hidden inputs are not stops)` | 閉じるボタンで Shift+Tab | 隠し入力を飛ばして保存へ |
| `should bring focus back inside when Tab is pressed while focus is behind the window` | 背後にフォーカスがある状態で Tab (追加/編集) | ウィンドウ内へ戻る |
| `should wrap to the close button when Tab is pressed on Delete` | 削除ウィンドウの削除で Tab | 閉じるボタンへ戻る |
| `should wrap to Delete when Shift+Tab is pressed on the close button` | 削除ウィンドウの閉じるボタンで Shift+Tab | 削除ボタンへ循環する |
| `should bring focus back inside when Tab is pressed while focus is behind the window` | 背後にフォーカスがある状態で Tab (削除) | ウィンドウ内へ戻る |

**ファイル**: tests/frontend/pages/transaction-detail-focus-trap.test.js

---

### nav-button-and-amount-style.test.js

画面を移るボタンと、集計の金額セルの見た目を、実際の画面の HTML と CSS で確かめる。画面を移るボタンが「キャンセル」と同じグレーの `.btn-secondary` で、明細画面だけ青だった。また集計の金額セルは `font-family: monospace` で、WebKit が等幅フォントを 13px 基準で描くため、純増減と平均だけ小さく見えていた。

**テスト数**: 20件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should carry btn-nav when %s shows #%s` (8 ケース) | 店舗管理・明細管理・「← ○○に戻る」・商品/メーカーマスタを開くボタン | `.btn-nav` が付いている |
| `should load indicators.css when %s has a screen-to-screen button` (5 ケース) | それらのボタンがある画面 | `css/indicators.css` を読み込む |
| `should paint btn-nav blue with two classes when indicators.css is read` | `indicators.css` | `.btn-secondary.btn-nav` が `#3498db` |
| `should name the destination when the detail screen back button is read` | 明細画面の戻るボタン | `data-i18n` が `detail_mgmt.back_to_list` |
| `should not use the monospace font when %s styles .amount` (5 ケース) | 集計 5 画面の CSS | `.amount` に monospace がなく `tabular-nums` がある |

**ファイル**: tests/frontend/nav-button-and-amount-style.test.js

---

### indicators-wrap.test.js

入力中を示す緑のドット (`.form-group.active .input-wrapper::before`) が 1 つだけ出ることを、実際の画面の HTML で確かめる。`wrapInputFields()` は入力欄の直接の親だけを見て包み済みか判断していたため、ボタンと横並びの行要素に入った入力欄 (商品ウィンドウのメーカー、明細ウィンドウの品目名) が二重に包まれ、ドットが 2 つ出ていた。

**テスト数**: 4件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should wrap the product modal manufacturer select once when it sits in a row with a button` | 商品管理画面で `wrapInputFields()` を実行 | メーカー選択の `.input-wrapper` は 1 つ |
| `should wrap the detail modal item name field once when it sits in a row with a button` | 明細管理画面で `wrapInputFields()` を実行 | 品目名の `.input-wrapper` は 1 つ |
| `should leave no nested wrappers when any page is wrapped` | `res/` の全 HTML で実行 | 入れ子の `.input-wrapper` が 0 件 |
| `should still wrap a bare field when it is directly in a form group` | `.form-group` 直下の入力欄 | 従来どおり 1 つの `.input-wrapper` で包む |

**ファイル**: tests/frontend/indicators-wrap.test.js

---

### pages/product-management-side-trip-return.test.js

実際の商品マスタ画面を、明細ウィンドウからの寄り道 (`?return_to=`) で起動する。以前は品目名が入力済みのときだけ追加ウィンドウが自動で開き、キャンセルや保存で閉じても商品一覧に留まっていた (明細へ戻るには画面上部の「明細入力に戻る」ボタンが必要だった)。

**テスト数**: 5件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should go back to the detail window and keep the draft when Cancel is pressed on the side-trip Add window` | 寄り道の追加ウィンドウでキャンセル | 明細ウィンドウ (`?restore=1`) へすぐ戻り、下書きは変わらない |
| `should link the new product and go back when Save succeeds on the side-trip Add window` | 寄り道の追加ウィンドウで保存に成功 | 新しい商品を下書きに紐付けてから戻る |
| `should go back only after the save has linked the product when Cancel is pressed during the save` | 保存の応答待ちの間にキャンセル | すぐには戻らず、保存が終わって商品を下書きに紐付けてから 1 回だけ戻る |
| `should open the Add window by itself when the side trip has no item name` | 品目名なしで寄り道 | 追加ウィンドウが自動で開く |
| `should stay on the page when the Add window is closed without a side trip` | メニューから開いた画面で追加ウィンドウを閉じる | 画面に留まる |

**ファイル**: tests/frontend/pages/product-management-side-trip-return.test.js

---

### pages/manufacturer-management-side-trip-return.test.js

実際のメーカーマスタ画面を、商品ウィンドウからの寄り道 (`?return_to_product=1`) で起動する。以前はキャンセルや保存で追加ウィンドウを閉じてもメーカー一覧に留まっていた。

**テスト数**: 4件

| テスト名 | 説明 | 期待結果 |
|---------|------|---------|
| `should go back to the product window and keep the draft when Cancel is pressed on the side-trip Add window` | 寄り道の追加ウィンドウでキャンセル | 商品ウィンドウ (`?restore_product=1`) へすぐ戻り、下書きは変わらない |
| `should link the new manufacturer and go back when Save succeeds on the side-trip Add window` | 寄り道の追加ウィンドウで保存に成功 | 新しいメーカーを下書きに紐付けてから戻る |
| `should go back only after the save has linked the manufacturer when Cancel is pressed during the save` | 保存の応答待ちの間にキャンセル | すぐには戻らず、保存が終わってメーカーを下書きに紐付けてから 1 回だけ戻る |
| `should stay on the page when the Add window is closed without a side trip` | メニューから開いた画面で追加ウィンドウを閉じる | 画面に留まる |

**ファイル**: tests/frontend/pages/manufacturer-management-side-trip-return.test.js

---

### master-crud.test.js

共有 `res/js/master-crud.js` の `saveMasterEntry` オーケストレーターと `mapMasterErrorCode` 分類器の単体テスト (Fable-5 レビュー #D3/#D4/#23)。Rust 側 `ApiError { code, message, entity? }` を JS 側で `err.code` ベースに分類し、i18n key へマップする契約を検証。

**テスト数**: 30件

| テストブロック | 説明 | テスト数 |
|--------------|------|---------|
| `mapMasterErrorCode` | 各 code (`duplicate_name` / `duplicate_code` / `not_found` / `manufacturer_not_found` / `admin_protected` / `validation` の 3 サブケース / `database` / legacy string 3 パス) が正しい i18n key と inline/toast ルーティングを返す | 14件 |
| `formatApiError` | `{ code, message, entity }` オブジェクトから message 抽出、Error インスタンス、legacy 文字列、null/undefined 各種入力での `[object Object]` 回避 (Devin #99 レビュー対応) | 5件 |
| `saveMasterEntry — validation before invoke` | client 側 empty / name-too-long / memo-too-long がバックエンド invoke より前に inline エラーで蹴られる | 3件 |
| `saveMasterEntry — edit target vanished` | editingId で cache に見つからない場合の `onNotFoundBeforeInvoke` 呼び出し + デフォルト toast fallback | 2件 |
| `saveMasterEntry — happy path` | 新規追加 / 更新 それぞれで `invokeAdd`/`invokeUpdate` が正しい引数で呼ばれ `onSuccess` が発火 | 2件 |
| `saveMasterEntry — backend error re-throws and classifies` | `duplicate_name` → inline、`manufacturer_not_found` → toast (product スコープ)、いずれも throw で Modal は開いたまま。backend not_found (invoke 後) は cache-miss と同じく `onNotFoundBeforeInvoke` を通して一覧を再読み込み + Modal を閉じる (Devin #97 レビュー対応の 2 件を含む) | 4件 |

**ファイル**: tests/frontend/master-crud.test.js

---

### attach-char-counter-ime.test.js

共有ヘルパー `attachCharCounter` (`res/js/validation-display.js`) の IME 変換中ガード回帰テスト (Fable-5 レビュー #D1)。maxlength 撤去で露見した「IME 変換中に `input` イベントで `.value` を切り詰めると変換バッファが壊れる」経路を防ぐ。加えて既存の非 IME 動作 (プレーン typing 切り詰め、コードポイント計数、idempotent detach) の基準テストも含む。

**テスト数**: 8件

| テストブロック | 説明 | テスト数 |
|--------------|------|---------|
| 非 IME baseline | 単純タイピング切り詰め / 初期値切り詰め / 表示カウンター描画 | 3件 |
| IME composition ガード | compositionstart 中は `.value` を書き換えない / compositionend で切り詰め / 連続 composition / idempotent (二重 attach でリスナー累積しない) / detach で全リスナー除去 | 5件 |

**ファイル**: tests/frontend/attach-char-counter-ime.test.js

---

### aggregation-error-translate.test.js

`res/js/aggregation-common.js` の `translateAggregationError` 型防御ピン (Fable-5 レビュー #9)。旧実装は `error.toString()` を直接呼んでおり、バックエンドが `ApiError { code, message }` 形式で例外を返した瞬間に substring マッチが全部外れ、ユーザーには banner に `"[object Object]"` の文字列が出ていた。修正で `formatApiError` 経由に統一され、`Err(String)` / `ApiError` / `Error` のいずれの形状も同じ i18n キーに解決するようになったのを固定する。

**テスト数**: 13件

| テストブロック | 説明 | テスト数 |
|--------------|------|---------|
| Legacy string errors (`Err(String)`) | Invalid year / month / date range / day / date format の 5 経路 + 未マッチ時の raw fallback | 6件 |
| ApiError 形状 (`{ code, message }`) | `.message` を substring マッチに使い、未マッチでも `.message` を返し `"[object Object]"` を出さない | 2件 |
| Error instance | `Error.message` が substring 分岐にちゃんと渡る | 1件 |
| hostile shapes | `.message` の無い object / null / undefined / 空 `.message` を汎用 i18n バナー (`aggregation.error_generic`) にすげ替え、`"[object Object]"` / `"null"` / `"undefined"` / `""` の literal を絶対に見せない | 4件 |

**ファイル**: tests/frontend/aggregation-error-translate.test.js

---

### aggregation-latest-request.test.js

集計画面の「最後の要求かどうか」を判定する共通部品 `createLatestRequestGuard` (aggregation-common.js) のテスト (潜在スキャン scan2-A4)。画面ごとの動作は `pages/aggregation-*-stale.test.js` で確かめる。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should treat only the most recent request as latest when several were started (scan2-A4)` | 最後に始めた要求だけが「最後」と判定され、次の要求が始まると前の要求は「最後」でなくなる |
| `should count only its own requests when there are several guards (scan2-A4)` | 部品ごとに独立して数える (別画面の要求に影響されない) |

**ファイル**: tests/frontend/aggregation-latest-request.test.js

---

### parse-amount-strict.test.js

`res/js/parse-amount-strict.js` の `parseAmountStrict` 金額パーサの accept/reject テーブル (Fable-5 レビュー #10)。旧実装 `parseInt(el.value) || 0` は `"1099.5"` → 1099 (0.5 円損失)、`"1,099"` → 1 (99% ずれ) を無警告で通していた。新パーサは trim 後に `/^\d+$/` を要求し、空文字と null/undefined は既存の `|| 0` 挙動を保つため 0 を返す。呼び出し側は明細フォーム / 入出金フォーム / 繰り返しルールフォームの 3 経路。

**テスト数**: 24件

| テストブロック | 説明 | テスト数 |
|--------------|------|---------|
| accept | 純粋整数 / "0" / 先頭 0 / 前後空白 / 大整数 | 5件 |
| empty inputs default to 0 | 空 / 空白のみ / null / undefined | 4件 |
| reject (Fable-5 #10 pin cases) | 小数 / "0.5" / カンマ区切り / 指数表記 / 末尾ゴミ / 先頭ゴミ / 符号 (`-5` `+5`) / 内部空白 / 全角数字 / 単独ピリオド / 末尾ピリオド / `2^53-1` は受理 / `2^53` は拒否 / `9007199254740993` は precision loss なので拒否 | 15件 |

**ファイル**: tests/frontend/parse-amount-strict.test.js

---

### format-amount.test.js

`res/js/format-amount.js` の `formatAmount` のテスト。すべての画面で共通の円表示。以前は画面ごとに写しがあり、「¥-1,234」になる画面や「¥」が付かない画面があった。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should show ¥ and commas when the amount is 1000 or more` | 1234567 は `¥1,234,567` |
| `should show ¥0 when the amount is 0` | 0 は `¥0` |
| `should put the minus sign before ¥ when the amount is negative` | -1234 は `-¥1,234` (マイナスは ¥ の前) |

**ファイル**: tests/frontend/format-amount.test.js

---

### format-local-date.test.js

`res/js/format-local-date.js` の `formatLocalDate` タイムゾーン安全な `YYYY-MM-DD` フォーマッタのテスト (Fable-5 レビュー #13)。旧実装は `new Date().toISOString().slice(0, 10)` (UTC 変換) で、JST ユーザーが 09:00 JST 前に繰り返しルールモーダルを開くと start-date / end-date / anchor-date が全て前日になっていた。ローカル getter (getFullYear / getMonth / getDate) で組み立てる新実装は、実行タイムゾーンに依存せず常に「ローカル壁時計の日付」を返すので、テストはローカル `Date` コンストラクタ経由で書いてある。あわせて、UTC で保存された日時を表示用にローカル時刻へ直す `formatUtcAsLocalDateTime` もテストする。

**テスト数**: 22件

テストファイルの先頭で `process.env.TZ = 'Asia/Tokyo'` を pin — CodeRabbit on #134 指摘、UTC 実行では local getter と `.toISOString()` の結果が一致するため UTC 回帰が検出できない問題を解消。

| テストブロック | 説明 | テスト数 |
|--------------|------|---------|
| normal cases | 通常日付 / 月ゼロ埋め / 日ゼロ埋め / 両方ゼロ埋め / 12月 / 深夜 0 時 / 23:59:59 | 7件 |
| Fable-5 #13 pin (does not drift to UTC) | UTC 21:30 → JST 翌日 06:30 / UTC 15:30 → JST 翌日 00:30 (UTC/local 発散を確実に検出) + ローカル 06:30 / 23:30 の壁時計固定 | 4件 |
| boundary years | 1900 / 2100 / 閏年 2月29日 / 年 1 (4桁ゼロ埋め) / 年 999 (4桁ゼロ埋め) | 5件 |
| formatUtcAsLocalDateTime — stored UTC shown in local time | UTC で保存された `YYYY-MM-DD HH:MM:SS` を JST で表示 (00:00 → 09:00、日付をまたぐ場合、`T` 区切り、日時の後ろに文字が続く値と日時でない値はそのまま、空は空文字) | 6件 |

**ファイル**: tests/frontend/format-local-date.test.js

---

### period-end-date.test.js

`res/js/period.js` の `fetchMonthlyPeriodEndDate` のテスト (潜在監査 L14)。ダッシュボードの口座残高がカレンダーの月末基準で、起算日のカスタマイズ (例: 25 日始まり) とずれていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should return the last day of the user's monthly period when the period is requested (L14)` | `get_monthly_period_bounds` の期間最終日を返す (起算日・休日シフト適用済み) |
| `should fall back to the calendar month end when the backend fails (L14)` | バックエンドが失敗したらカレンダーの月末 (うるう年対応) を返す |

**ファイル**: tests/frontend/period-end-date.test.js

---

### period-containing.test.js

`findMonthlyPeriodContaining` / `findYearlyPeriodContaining` (period.js) のテスト (潜在スキャン scan2-A3)。年度も開始日の年で名前が付くので、暦の年の年度が今日を含まないことがある。月次の期間は開始日の月で名前が付くので、暦の月の期間が今日を含まないことがある。ダッシュボードはこの関数で、今日を含む期間を開いたときの対象月にする。

**テスト数**: 16件

| テスト | 説明 |
|--------|------|
| `should keep the calendar month when its period contains the date` | 暦の月の期間が日付を含むなら、その月を返す |
| `should step back when the calendar month's period starts after the date` | 暦の月の期間が日付より後に始まるなら前月を返す (起算日 25 日。1 月 → 前年 12 月の年またぎも) |
| `should step forward when the calendar month's period ended before the date` | 休日シフトで暦の月の期間が日付より前に終わっているなら翌月を返す (12 月 → 翌年 1 月の年またぎも) |
| `should keep stepping when the neighbouring month does not contain the date either` | 隣の月の期間も日付を含まないときは、含む月まで進む (起算日 31 日・翌営業日。2026 年 1/31 と 2/28 が土曜なので「1 月」は 2/2〜3/1 になり、3/1 は 2 か月前の「1 月」) |
| `should give up on the calendar month when no period ever matches` | どの月の期間も日付を含まない答えが続いたら、上限回数で打ち切って暦の月を返す |
| `should fall back to the calendar month when the backend fails` | バックエンドが答えられないときは暦の月を返す |
| `should place the date in the right yearly period when the year starts on %i/%i (date %p -> year %i) (scan2-A3)` (10 ケース) | 年度の開始が 1/1・4/1・12/31・2/31 (月末に寄せる) のそれぞれで、開始日の前後の日付がどの年度に入るか |

**ファイル**: tests/frontend/period-containing.test.js

---

### aggregation-render-unspecified.test.js

`res/js/aggregation-common.js` の `renderResults` における unspecified グループの i18n スワップテスト (Fable-5 レビュー #22)。バックエンド (`aggregation.rs`) は SHOP_ID / PRODUCT_ID が NULL のケース、および `account_code === 'NONE'` のケースで空文字を返すよう修正済み。renderResults 側で空文字を `i18n.t('common.unspecified')` に置換することで、英語 UI で「指定なし」のハードコード漏れが banner に出るのを防ぐ。

**テスト数**: 5件

| テストブロック | 説明 | テスト数 |
|--------------|------|---------|
| unspecified-group i18n swap (Fable-5 #22) | 空文字 group_name が i18n ラベルにスワップ / 通常の group_name はそのまま / mixed rows / null group_name も同様 | 4件 |
| regression: no-results path | 空 results 時に no_results i18n セルが正しく表示される | 1件 |

**ファイル**: tests/frontend/aggregation-render-unspecified.test.js

---

### pages/transaction-detail-page.test.js

実際の明細画面モジュールを `transaction-detail-management.html` に対して起動する回帰テスト (潜在監査 H3)。共通ハーネスは `pages/_page-harness.js`。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should keep the productId when a product-linked detail is saved without changes (H3)` | 商品に紐付いた明細を開いて無変更で保存しても `update_transaction_detail` に元の `productId` が送られる |
| `should call add_transaction_detail once when the add-detail form is submitted twice (M19)` | 保存中の二重送信で `add_transaction_detail` が 1 回しか呼ばれない (潜在監査 M19) |
| `should show the row total instead of ¥0 when a legacy row has amount_including_tax = 0 (L7)` | 税込額が 0 の古い明細は ¥0 ではなく AMOUNT + TAX_AMOUNT を表示 (潜在監査 L7) |

**ファイル**: tests/frontend/pages/transaction-detail-page.test.js

### pages/transaction-detail-included-typing.test.js

実際の明細画面で税込額を 1 文字ずつ入力する回帰テスト (潜在スキャン scan2-T1)。以前は入力のたびに税込欄が書き換えられ、途中の「10」が 9 に変わって保存額がずれていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should keep 100 and save 100 / 91 / 9 when "100" is typed tax-included at 10 % (floor) (T1)` | 10 %・切り捨てで「100」を 1 文字ずつ入力しても 100 のまま残り、`add_transaction_detail` に 100 / 91 / 9 が送られる |

**ファイル**: tests/frontend/pages/transaction-detail-included-typing.test.js

### pages/transaction-detail-unreachable-included-price.test.js

税抜の式で表せない税込額を実際の明細画面で入力する回帰テスト (潜在スキャン scan2-T2)。以前は 1000 円が 999 円に書き換えられていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should keep 1000 with excluded 909 and tax 91 when 1000 is typed tax-included at 10 % (floor) (T2)` | 10 %・切り捨てで 1000 を入力すると 1000 のまま残り、`add_transaction_detail` に 1000 / 909 / 91 が送られる |

**ファイル**: tests/frontend/pages/transaction-detail-unreachable-included-price.test.js

### pages/transaction-detail-hidden-category.test.js

中分類・小分類を非表示にした後で、その分類の明細を編集する回帰テスト (潜在スキャン scan2-T3)。以前は選択肢に非表示の分類がなく、メモだけ直して保存すると分類が黙って消えていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should keep a hidden category2 (and its category3) when only the memo is edited (T3)` | 非表示の中分類 (と配下の小分類) の明細をメモだけ変えて保存しても、分類がそのまま送られる |
| `should keep a hidden category3 under an enabled category2 when only the memo is edited (T3)` | 表示中の中分類の下で非表示にした小分類も同様に残る |

**ファイル**: tests/frontend/pages/transaction-detail-hidden-category.test.js

---

### pages/transaction-detail-product-suggest.test.js

明細の品名欄の商品候補のテスト。品名欄には商品の補完機能があるが、文字を打つまで候補が出ないため、登録済みの商品を選べることに気づけなかった。

**テスト数**: 6件

| テスト | 説明 |
|--------|------|
| `should put the medium and minor categories before the item name when the detail window is shown` | 明細のウィンドウで中分類・小分類が品名より前にある (分類を先に選ぶ) |
| `should have a defined placeholder and tooltip hint when the item name field is shown` | 品名欄に短いプレースホルダーと、全文のツールチップ (バルーンヘルプ) があり、どちらも i18n に定義されている |
| `should list suggestions with the chosen categories when the empty item name field gets focus` | 空の品名欄にカーソルが入った時点で候補を出し、検索に明細の分類 (`category1Code` / `category2Code` / `category3Code`) を渡す |
| `should not show the list when focus has left the field before the answer` | 候補の応答が届く前に欄を離れていたら、一覧を出さない |
| `should not show the stale answer of the focus search when the user types while it is pending` | カーソルが入ったときの検索の応答が届く前に文字を打ったら、その古い応答 (空欄の候補) は出さない |
| `should close the list and keep it closed when a suggestion is picked` | 候補を選ぶと一覧が閉じ、そのあと勝手に開き直さない |

**ファイル**: tests/frontend/pages/transaction-detail-product-suggest.test.js

---

### pages/transaction-management-page.test.js

実際の入出金画面モジュールを `transaction-management.html` に対して起動する回帰テスト (潜在監査 H4)。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should not prompt to overwrite the total with ¥0 when a header without details is saved (H4)` | 明細なしヘッダーの保存で ¥0 上書き確認が出ず、`update_transaction_header_total` も送られず、保存フローが一覧再読込まで完了する |
| `should reject the save without calling update_transaction_header when the transaction date is blank (L8)` | 日時が空欄なら `validation.required` を表示して送信せず、モーダルを開いたままにする (潜在監査 L8) |
| `should move back to the last page when its only row is deleted (L5)` | 最終ページの唯一の行を削除すると最後に存在するページへ戻る (潜在監査 L5) |
| `should keep the newer page when an older page response resolves late (L5)` | 古いページ要求の応答が遅れて届いても新しいページの表示を上書きしない (潜在監査 L5) |

**ファイル**: tests/frontend/pages/transaction-management-page.test.js

---

### pages/user-management-page.test.js

実際のユーザー管理画面モジュールを `user-management.html` に対して管理者セッションで起動する回帰テスト (潜在監査 M13、L30、作成日時・更新日時のローカル時刻表示)。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should reject the username before create_general_user when it is only whitespace (M13)` | 空白のみのユーザー名は `validation.required` をユーザー名欄に表示し、`create_general_user` を送らない |
| `should call create_general_user when the username is normal (M13)` | 通常のユーザー名は `create_general_user` に送られる (比較用) |
| `should show the Add User button and its footer when the user is an admin (L30)` | 管理者には「ユーザー追加」ボタンとその下部の区切り線 (フッター) が表示される (比較用) |
| `should show the created and updated times in local time when they are stored in UTC` | 作成日時・更新日時を、保存された UTC のままではなくローカル時刻 (JST) で表示する。更新日時が空なら「-」 |

**ファイル**: tests/frontend/pages/user-management-page.test.js

---

### pages/user-management-reset-log.test.js

ユーザー管理画面のパスワード再設定の記録 (管理者セッション)。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should list who reset whose password and when for the administrator` | 誰が・誰の・いつ再設定したかを、バックエンドが返す順(新しい順)にローカル時刻で表示する |
| `should say so when no password has been reset` | 記録がなければ `user_mgmt.reset_log_empty` を表示する |

**ファイル**: tests/frontend/pages/user-management-reset-log.test.js

---

### pages/user-management-delete-last-user.test.js

実際のユーザー管理画面 (管理者セッション) で、最後の一般ユーザーの削除を断られたときの表示を確かめる (潜在スキャン scan2-C5)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should show the dedicated message when the backend refuses to delete the last general user (scan2-C5)` | バックエンドが `last_general_user` で削除を断ると、英語のエラー文付きの汎用メッセージではなく `user_mgmt.last_general_user` を表示 |

**ファイル**: tests/frontend/pages/user-management-delete-last-user.test.js

---

### pages/user-management-delete-page.test.js

実際のユーザー管理画面 (管理者セッション) で、ユーザーの削除の流れを確かめる。旧 `user-deletion.test.js` (テスト内に写したロジックを試していた 45 件) の置き換え。

**テスト数**: 9件

| テスト | 説明 |
|--------|------|
| `should show a delete button only on general user rows when the admin views the list` | 削除ボタンは一般ユーザーの行だけにあり、管理者の行にはない |
| `should open the delete window with the user name as it is when a delete button is clicked` | 削除ボタンで削除ウィンドウが開き、ユーザー名がそのまま (引用符などを付けずに) 表示される。この時点では削除しない |
| `should close the delete window without deleting when #cancel-delete is clicked` | キャンセルでウィンドウが閉じ、削除しない |
| `should close the delete window without deleting when #close-delete-modal is clicked` | × でウィンドウが閉じ、削除しない |
| `should delete the user picked last when the window was cancelled and opened for another user` | 一度キャンセルして別のユーザーで開き直すと、あとで選んだユーザーが削除される |
| `should show the success message, reload the list and close the window when the delete succeeds` | 削除に成功すると `user_mgmt.user_deleted` を表示し、一覧を読み直し (削除したユーザーが消える)、ウィンドウを閉じる |
| `should show the generic failure with the backend message and keep the window open when the user is not found` | `not_found` では `error.delete_user_failed: <バックエンドの文>` を表示し、ウィンドウは開いたまま |
| `should show the admin-protected message when the backend refuses to delete an admin` | `admin_protected` では `user_mgmt.admin_protected` を表示 |
| `should show a name with HTML markup as plain text when the name contains markup` | HTML を含む名前は、一覧でも削除ウィンドウでも文字のまま表示される |

**ファイル**: tests/frontend/pages/user-management-delete-page.test.js

---

### pages/index-logout-hides-user-setup.test.js

実際のログイン画面 (index.html + menu.js) で、ログアウト後にログインフォームだけが残ることを確かめる (潜在スキャン scan2-C6)。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should hide the user-setup form and show only the login form when the user logs out (scan2-C6)` | ユーザー登録フォームが出ている状態でログアウトすると、登録フォーム (`#user-setup`、`#admin-setup`) とメイン画面が隠れ、ログインフォームだけになる |
| `should keep only the login form when the user logs out before the login timer runs (scan2-C6)` | ログイン後 1 秒の画面切り替えより前にログアウトしても、切り替えは取り消され、ログインフォームだけが残る |
| `should not switch screens when a setup check answers after the logout (scan2-C6)` | ログイン後の「ユーザー登録が必要か」の確認がログアウト後に返ってきても、画面を切り替えない |

**ファイル**: tests/frontend/pages/index-logout-hides-user-setup.test.js

---

### pages/index-login-page.test.js

実際のログイン画面 (index.html + menu.js) で、ログインとログアウトの流れを確かめる。旧 `login.test.js` (テスト内で書いた値を確かめていた 58 件) の置き換え。

**テスト数**: 12件

| テスト | 説明 |
|--------|------|
| `should show the login form and focus the user name when no session is active at start` | セッションがない状態で開くと、ログインフォームを表示してユーザー名欄にフォーカスする (メイン画面と管理者登録は隠れる) |
| `should mask the password when the login form is shown` | パスワード欄は `type="password"` で伏せ字になる |
| `should cancel the browser form submission when the login form is submitted` | 送信時にブラウザ標準のフォーム送信を止める (`preventDefault`) |
| `should send the user name and password as typed when they have surrounding spaces` | 前後に空白があっても、ユーザー名とパスワードを入力どおり (trim せず) `login_user` に送る |
| `should show the success and welcome messages when the login succeeds` | ログインに成功すると `login.success` と `login.welcome` (名前入り) を成功の形で表示 |
| `should show the user name as text when the name in the welcome message contains HTML` | 歓迎メッセージの名前に HTML が含まれていても、文字のまま表示する |
| `should show the invalid-credentials message when the user name or password is wrong` | `auth_invalid_credentials` では `error.invalid_credentials` を表示し、ログインフォームのまま |
| `should show the login failure with the backend message when the error is an ApiError from the database` | データベースのエラーでは `error.login_failed: <バックエンドの文>` を表示 |
| `should show the login failure with the backend message when the error is a plain string` | 文字列のエラーでも `error.login_failed: <その文字列>` を表示 |
| `should show the app and hide the login form one second after login when no user setup is needed` | ユーザー登録が不要なら、ログインの 1 秒後にログインフォームを隠してメイン画面を表示する |
| `should clear the session, the user name, the password and the message when the user logs out` | ログアウトでセッションを消し、ユーザー名・パスワード・メッセージを空にしてログインフォームを表示する |
| `should keep the app on screen and show the failure when the session cannot be cleared at logout` | セッションを消せなかったときは、メイン画面のまま `error.logout_failed` を表示する |

**ファイル**: tests/frontend/pages/index-login-page.test.js

---

### pages/file-menu-handlers.test.js

menu.js の `setupFileMenuHandlers` を確かめる。ログイン画面以外のすべての画面が共通で使う「ファイル」メニューの処理。以前は画面ごとに写しがあり、ほかのメニューを閉じない画面や、外側のクリックで閉じない画面があった。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should close the other dropdowns when the File menu opens` | ファイルメニューを開くと、ほかのメニューは閉じる |
| `should close every dropdown when the user clicks outside the menu bar` | メニューバーの外側をクリックすると、すべてのメニューが閉じる |
| `should run beforeBack when the user chooses Back to Transactions` | 「入出金管理に戻る」で、画面から渡した `beforeBack` が先に動く |
| `should clear the session when the user chooses Logout` | ログアウトでセッションを消す |
| `should wire the items only once when called twice` | 2回呼んでも、項目の処理は1回しか付かない |

**ファイル**: tests/frontend/pages/file-menu-handlers.test.js

---

### pages/recurring-rule-page.test.js

実際の繰り返しルール画面モジュールを `recurring-rule.html` に対して起動する回帰テスト (潜在監査 M16)。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should reject the rule before create_recurring_rule when a TRANSFER goes from an account to itself (M16)` | 出金元と入金先が同じ振替テンプレートは `transaction_mgmt.transfer_same_account` を表示し、`create_recurring_rule` を送らない |
| `should call create_recurring_rule when a TRANSFER is between two different accounts (M16)` | 異なる口座間の振替は `create_recurring_rule` に送られる (比較用) |
| `should show the dedicated message when the backend rejects with transfer_same_account (M16)` | バックエンドが `transfer_same_account` で拒否した場合も同じ専用メッセージを表示し、汎用の作成失敗メッセージを出さない |
| `should show the localized message when the backend rejects with recurring_holiday_shift_too_long` | 休日シフトが 14 日を超えるためバックエンドが拒否したとき、`recurring_rule.holiday_shift_too_long` を表示 (#171 の CodeRabbit 指摘) |

**ファイル**: tests/frontend/pages/recurring-rule-page.test.js

---

### pages/recurring-rule-account-required.test.js

繰り返し予定の画面で、大分類が使う口座を「未指定」のままにしたルールを断ることを確かめる (支出は出金側、収入は入金側、振替は両方)。以前は作成でき、生成した予定はどの口座の残高も動かさずに支出・収入として数えられていた。

**テスト数**: 6件

| テスト | 説明 |
|--------|------|
| `should refuse an expense rule when its From account is unspecified` | 出金側が未指定の支出ルールは `create_recurring_rule` を呼ばずに `transaction_mgmt.from_account_required` を表示する |
| `should refuse an income rule when its To account is unspecified` | 入金側が未指定の収入ルールは `transaction_mgmt.to_account_required` を表示する |
| `should refuse a transfer rule when its From account is unspecified` | 出金側が未指定の振替ルールを断る |
| `should refuse a transfer rule when its To account is unspecified` | 入金側が未指定の振替ルールを断る |
| `should create an income rule when only its To account is chosen` | 入金側だけ指定した収入ルールは作成する (出金側は未指定のまま) |
| `should show the account-required message when the backend refuses with account_required` | バックエンドが `account_required` で断ったときは `transaction_mgmt.account_required` を表示する |

**ファイル**: tests/frontend/pages/recurring-rule-account-required.test.js

---

### pages/recurring-rule-double-submit.test.js

実際の繰り返しルール画面での二重送信の回帰テスト (潜在監査 M19)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should call create_recurring_rule only once when the form is submitted twice (M19)` | `create_recurring_rule` の実行中に送信を重ねても 1 回しか呼ばれない |

**ファイル**: tests/frontend/pages/recurring-rule-double-submit.test.js

---

### pages/recurring-rule-period-range.test.js

繰り返し予定の期間の回帰テスト (潜在監査 M15 / M18)。祝日データのある年の範囲外では休日シフトが効かず、年の打ち間違い (9999 年など) で大量の予定が生成されていた。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should bound the date pickers to the seeded holiday years when the page loads (M15/M18)` | 開始日・終了日の入力欄に (今年 − 5) 年 1/1 〜 (今年 + 10) 年 12/31 の min / max を設定 |
| `should stop the rule before create_recurring_rule when the end date is past the limit (M15/M18)` | 終了日が上限を超えたら送信せず `recurring_rule.period_out_of_range` を表示 |
| `should stop the rule before create_recurring_rule when the start date is before the limit (M15/M18)` | 開始日が下限より前でも同様 |
| `should move the date pickers to the new bounds when the bounds changed since the page loaded (M15/M18)` | 送信時に取得した範囲が画面表示時と変わっていたら、日付入力欄の上限・下限も更新する |
| `should show the same message when the backend rejects with recurring_period_out_of_range (M15/M18)` | バックエンドの `recurring_period_out_of_range` も同じメッセージで表示 |

**ファイル**: tests/frontend/pages/recurring-rule-period-range.test.js

### pages/recurring-rule-anchor-follows-start.test.js

毎日の予定の起点日の回帰テスト (潜在スキャン scan2-R2)。以前は起点日の初期値が今日で開始日に追従せず、開始日を前に動かすと今日より前の日が黙って抜けていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should start as the start date and follow it when the anchor has not been edited` | 起点日の初期値は開始日。起点日を手で変えるまでは開始日に追従する |
| `should follow the start date again when the form has been reset` | リセット後は再び開始日に追従する |

**ファイル**: tests/frontend/pages/recurring-rule-anchor-follows-start.test.js

### pages/product-management-edit-manufacturer-roundtrip.test.js

商品の編集中にメーカーマスタへ移動して戻る往復の回帰テスト (潜在スキャン scan2-M2)。以前は戻ると「追加」画面になり、保存で同じ商品を追加しようとしていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should come back in edit mode for the same product when returning from the manufacturer master (or not offer the jump in edit mode) (scan2-M2)` | 戻ると同じ商品の「編集」画面で開き、保存で `update_product` を呼ぶ (`add_product` は呼ばない) |

**ファイル**: tests/frontend/pages/product-management-edit-manufacturer-roundtrip.test.js

---

### pages/recurring-rule-derived-total.test.js

繰り返し予定の合計金額の回帰テスト (潜在監査 M17)。合計は手入力で初期値 0、明細との整合チェックがなく、0 円の予定が生成されていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should show a read-only total that follows the detail and tax settings when they change (M17)` | 合計欄は読み取り専用で、明細とヘッダーの丸め・内税/外税設定から自動計算される |
| `should not send a typed total to create_recurring_rule when the rule is saved (M17)` | `create_recurring_rule` に合計を送らない (バックエンドが明細から計算) |

**ファイル**: tests/frontend/pages/recurring-rule-derived-total.test.js

---

### pages/recurring-rule-cycle-options.test.js

繰り返し予定の周期オプションの回帰テスト (潜在監査 M14 / L13)。29〜31 日指定は該当日のない月を黙って飛ばし、毎日 + 祝日シフトは同日重複や終了日後の予定を生んでいた。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should send DAY_OR_END when a day of the month is chosen (M14)` | 日付指定は `DAY_OR_END` で送る (該当日のない月は月末) |
| `should send END when the end-of-month mode is chosen (M14)` | 「月末」モードを選ぶと `END` を送り、日付欄は隠れる |
| `should reset and disable the holiday shift when the rule is daily (L13)` | 「毎日」を選ぶと祝日シフトを「なし」に戻して無効化し、他の周期では再び選べる |

**ファイル**: tests/frontend/pages/recurring-rule-cycle-options.test.js

---

### pages/recurring-rule-cycle-label-i18n.test.js

繰り返し予定一覧の周期ラベルの回帰テスト (潜在監査 L16)。日次・月次は i18n を通していたが、週次・年次は英語の "Weekly" / "Yearly" を直書きしていた。今の画面では週次・年次のルールは作れないが、バックエンドは受け付ける。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should show every cycle label through i18n when the rules list has DAY / WEEK / MONTH / YEAR rules` | 4 種類のルールの周期欄がすべて i18n キーから表示され、英語の直書きが出ない |
| `should seed every cycle label key for ja and en when the i18n SQL is read` | 4 つの周期キーが dbaccess.sql に日英とも登録されている |

**ファイル**: tests/frontend/pages/recurring-rule-cycle-label-i18n.test.js

---

### pages/recurring-rule-date-order.test.js

繰り返し予定の日付チェックの回帰テスト (潜在スキャン scan2-R8)。以前は開始日 > 終了日などを画面でチェックせず、バックエンドの英語メッセージ (`start_date must be on or before end_date` など) がそのまま表示されていた。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should show a localized message, not the backend English text, when the start date is after the end date` | 開始日が終了日より後なら i18n メッセージを出し、`create_recurring_rule` を呼ばない |
| `should show a localized message when a daily anchor is after the end date` | 毎日の起点日が終了日より後なら i18n メッセージを出す |
| `should show a localized message when the end date is empty` | 終了日が空なら i18n メッセージを出す |
| `should show the same message when the start date is empty` | 開始日が空でも同じメッセージを出す (期間範囲外のメッセージにしない) |
| `should still create a rule when the dates are in order` | 日付の順序が正しければ従来どおり作成する |

**ファイル**: tests/frontend/pages/recurring-rule-date-order.test.js

---

### pages/recurring-rule-reset.test.js

繰り返し予定のリセットボタンの回帰テスト (潜在スキャン scan2-R4)。以前は「毎月」を選んでからリセットすると、ラジオボタンは「毎日」に戻るのに毎月用の欄が表示されたまま、起点日の欄は隠れたまま、休日シフトも選べるままで、開始日・終了日・起点日は空になっていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should bring the cycle UI and the default dates back in line when Reset is pressed` | リセット後は「毎日」の表示 (起点日あり・毎月用の欄なし・休日シフトは「なし」で無効) に戻り、既定の日付 (今日 / 1 年後 / 起点日 = 開始日) が入り直す |

**ファイル**: tests/frontend/pages/recurring-rule-reset.test.js

---

### pages/recurring-rule-rounding-recalc.test.js

実際の繰り返しルール画面で、金額を入れた後に端数処理を変えると明細の税額が計算し直されることを確かめる (潜在スキャン scan2-R5)。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should recompute the detail tax fields when the rounding changes (tax excluded) (scan2-R5)` | 外税・税率 10%・105 円で、切り捨てから切り上げに変えると税額・税込額が 11 / 116 になり、登録の要求にもその値が載る |
| `should keep the typed tax-included price and recompute the rest when the rounding changes (tax included) (scan2-R5)` | 内税で税込 116 円と入力した後に切り上げへ変えると、税込額はそのままで税抜額・税額が 105 / 11 になり、登録の要求にもその値が載る |

**ファイル**: tests/frontend/pages/recurring-rule-rounding-recalc.test.js

---

### pages/menu-i18n-seed.test.js

メニューバーの翻訳登録の回帰テスト (潜在スキャン scan2-C2)。以前は `menu.back_to_transactions` が旧スクリプト `sql/add_detail_mgmt_i18n.sql` にしかなく、`res/sql/dbaccess.sql` から作った DB では明細画面の「ファイル」メニューにキー文字列がそのまま表示されていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should seed menu.back_to_transactions for ja and en when the i18n SQL is read` | `dbaccess.sql` に `menu.back_to_transactions` の ja / en 両方の行がある |
| `should seed every data-i18n key in the menu bar for ja and en when the i18n SQL is read` | 明細画面のメニューバーが描画する `data-i18n` キーがすべて ja / en 両方とも `dbaccess.sql` に登録されている |

**ファイル**: tests/frontend/pages/menu-i18n-seed.test.js

---

### pages/i18n-literal-user-text.test.js

ユーザーが入力した文字が、メッセージにそのまま差し込まれることを確かめる (潜在スキャン scan2-C4)。

**テスト数**: 7件

| テスト | 説明 |
|--------|------|
| `should keep the user name %s literally when i18n.t() fills it in (scan2-C4)` (4 件) | ユーザー名の `$&` `$'` `` $` `` `$$` が置き換えの記号として解釈されず、そのまま出る |
| `should not substitute again when a value contains another placeholder (scan2-C4)` | 差し込んだ値に `{b}` が含まれていても、もう一度置き換えない (1 回でまとめて置き換える) |
| `should leave the placeholder as it is when it has no param (scan2-C4)` | 値を渡していない `{b}` はそのまま残る |
| `should keep the rule name literally when the recurring-rule delete confirmation is shown (scan2-C4)` | 繰り返しルールの削除確認で、`$'` や `{1}` を含むルール名がそのまま出て、件数も正しい位置に入る |

**ファイル**: tests/frontend/pages/i18n-literal-user-text.test.js

---

### pages/dashboard-balance-header.test.js

ダッシュボードの口座別残高の列見出しの回帰テスト (潜在スキャン scan2-C3)。以前は `dashboard.balance` が「収支」(グラフの凡例) と「残高」(列見出し) の 2 回登録されていて、後の行が INSERT OR IGNORE で捨てられ、列見出しが「収支」になっていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should show 残高 (ja) / Balance (en) when the balance column header is rendered` | `dbaccess.sql` を上から適用した結果で、列見出しのキーが ja「残高」/ en「Balance」になる |

**ファイル**: tests/frontend/pages/dashboard-balance-header.test.js

---

### pages/transaction-list-none-account-label.test.js

入出金一覧の「指定なし」口座の表示の回帰テスト (潜在スキャン scan2-M8)。以前は DB に保存された口座名「指定なし」をそのまま出していたので、英語表示でも「Main Bank → 指定なし」となっていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should render common.unspecified, not the stored name, when one side is NONE` | 口座コードが NONE の側は `common.unspecified` で表示し、保存された「指定なし」は出さない |

**ファイル**: tests/frontend/pages/transaction-list-none-account-label.test.js

---

### pages/transaction-list-account-missing.test.js

入出金一覧で、大分類が使う口座が「未指定」のままの行 (口座の必須チェックより前に保存されたもの) を目立たせることを確かめる。こうした行は支出・収入として数えられる一方、どの口座の残高も動かさない。抜けている側を赤字の「⚠ 口座未指定」(`transaction_mgmt.account_missing_label`) にし、口座欄の下に `transaction_mgmt.account_missing_hint` を表示する。使わない側は普通の「未指定」のまま。こうした予定の行は確定できない (バックエンドが `account_required` で断る)。

**テスト数**: 8件

| テスト | 説明 |
|--------|------|
| `should render every transaction when the list is loaded` | 6 件の行がすべて表示される (前提の確認) |
| `should mark the From account and show the hint when an expense has no From account` | 出金元が未指定の支出は出金元を「⚠ 口座未指定」にし、補足を表示する |
| `should mark nothing when an expense has a From account` | 出金元がある支出は何も目立たせない (入金先は普通の「未指定」) |
| `should mark the To account and show the hint when an income has no To account` | 入金先が未指定の収入は入金先を「⚠ 口座未指定」にし、補足を表示する |
| `should mark nothing when an income has a To account` | 入金先がある収入は何も目立たせない |
| `should mark the From account when a transfer has no From account` | 出金元が未指定の振替は出金元を目立たせる |
| `should mark the To account when a transfer has no To account` | 入金先が未指定の振替は入金先を目立たせる |
| `should show the account-required message when confirming a scheduled row is refused for its account` | こうした予定の行で「確定」を押し、バックエンドが `account_required` で断ったときは `transaction_mgmt.account_required` のトーストを出す |

**ファイル**: tests/frontend/pages/transaction-list-account-missing.test.js

---

### pages/transaction-list-summary.test.js

一覧の2行目（摘要）のテスト。ヘッダーのメモはほとんど書かれないため、先頭明細の品名を表示し、明細が複数なら etc. を付ける。

**テスト数**: 7件

| テスト | 説明 |
|--------|------|
| `should label the column as the description when the list is shown` | 見出しを「摘要」（`transaction_mgmt.summary_label`）にする |
| `should show the item name alone when the transaction has one detail` | 明細1件なら品名だけを表示 |
| `should add etc. after the first item name when the transaction has several details` | 明細が複数なら先頭の品名の後に etc. を付ける |
| `should show the memo when the transaction has no details` | 明細がなければメモを表示 |
| `should show a dash when the transaction has neither details nor a memo` | 明細もメモもなければ「-」 |
| `should cut a long item name to 20 characters and keep etc. when it is long` | 長い品名は 20 文字で切り、etc. は残す（ツールチップは全文） |
| `should prefer the item name over the memo when the transaction has both` | 品名とメモの両方があれば品名を優先 |

**ファイル**: tests/frontend/pages/transaction-list-summary.test.js

---

### pages/transaction-detail-none-account-label.test.js

明細画面の上部 (取引情報) の「指定なし」口座の表示の回帰テスト (潜在スキャン scan2-M8)。入出金一覧と同じく、保存された口座名「指定なし」がそのまま出ていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should render common.unspecified, not the stored name, when the account is NONE` | 口座コードが NONE の口座は `common.unspecified` で表示し、保存された「指定なし」は出さない |

**ファイル**: tests/frontend/pages/transaction-detail-none-account-label.test.js

---

### pages/dashboard-balance-sign.test.js

ダッシュボードの金額表示の回帰テスト (潜在スキャン scan2-A2)。以前は推移グラフの収支の吹き出しが絶対値で、赤字 3 万円が「¥30,000」と黒字に見えていた。縦軸の目盛りはマイナスが「¥-30,000」、プラスが「¥30K」「¥1.5M」の略記、口座別残高は「¥-1,234」だった。集計画面と同じ「-¥30,000」の形にそろえ、略記はやめて金額をそのまま出す (読み上げや、K・M に慣れていない人への配慮。2026-10-07 ボノさん判断)。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should show the minus sign when the balance is a -30,000 deficit (scan2-A2)` | 収支 -30,000 の吹き出しが「-¥30,000」になる |
| `should show the full signed amount, without K / M, when the axis ticks are drawn (scan2-A2)` | 推移グラフと棒グラフの目盛りが「-¥30,000」「¥1,500,000」「¥0」のように略さず符号付きで出る |
| `should put the minus sign before ¥ when an account balance is negative (scan2-A2)` | 口座別残高が「¥1,500,000」「-¥1,234」になる |

**ファイル**: tests/frontend/pages/dashboard-balance-sign.test.js

---

### pages/dashboard-default-period.test.js

ダッシュボードを開いたときの対象月の回帰テスト (潜在スキャン scan2-A3)。以前は暦の月で決めていたので、起算日 25 日・今日 9 月 10 日だと、まるごと未来の「9 月」(9/25〜10/24) が開いていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should default to the August period that contains today when the start day is 25 and today is 2026-09-10 (scan2-A3)` | 今日を含む「8 月」の期間で開き、その月のデータを読み込む |

**ファイル**: tests/frontend/pages/dashboard-default-period.test.js

---

### pages/dashboard-stale-reload.test.js

ダッシュボードの再読み込みの回帰テスト (潜在スキャン scan2-A4)。以前は 9 月から 3 月へ素早く切り替えると、遅れて届いた 9 月の結果でグラフと見出しが 9 月に戻っていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should not overwrite the newer March charts when a slower, older September load finishes later (scan2-A4)` | 古い 9 月の結果は捨てられ、グラフと見出しは 3 月のまま |

**ファイル**: tests/frontend/pages/dashboard-stale-reload.test.js

---

### single-flight.test.js

送信ハンドラの二重実行防止 `singleFlight` (`res/js/single-flight.js`) のテスト (潜在監査 M19)。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| should ignore a second call when the first is still in flight | 実行中の再送信を無視する |
| should call preventDefault on every submit when some submits are ignored | 無視した送信でも `preventDefault` を呼ぶ |
| should accept a new call when the previous one has resolved | 完了後は次の送信を受け付ける |
| should release the guard when the handler throws | ハンドラが例外を投げてもガードを解除する |

**ファイル**: tests/frontend/single-flight.test.js

---

### pages/product-management-page.test.js

実際の商品マスタ画面の回帰テスト (潜在監査 M5)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should keep manufacturer_id on save when the product's manufacturer is disabled (M5)` | 無効化されたメーカーに紐付く商品を無変更で保存しても `manufacturer_id` が保たれる (無効メーカーを「（非表示）」付きで選択肢に追加) |

**ファイル**: tests/frontend/pages/product-management-page.test.js

---

### pages/product-management-link-draft.test.js

明細 → 商品マスタへのジャンプ (`?return_to=`) で商品を追加したときの回帰テスト (潜在監査 L17)。明細の下書きには名前が完全一致した商品だけを紐付け、検索の別候補を紐付けない。あわせて、下書きが無いとき・検索結果が 0 件のとき・紐付けで他の項目が保たれることも試す。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should leave the detail draft alone when no product name matches exactly (L17)` | 完全一致が無ければ、下書きの商品紐付けと品名を変えない |
| `should link the detail draft to the product when its name matches exactly (L17)` | 部分一致の候補が先に並んでも、完全一致の商品を紐付ける |
| `should not create a detail draft when the product is added without one` | 下書きが無ければ作らない |
| `should leave the detail draft alone when the search returns no candidates` | 検索結果が 0 件なら下書きを変えない |
| `should keep all non-product fields when the detail draft is linked to the product` | 紐付けても商品以外の項目はそのまま |

**ファイル**: tests/frontend/pages/product-management-link-draft.test.js

---

### pages/shop-management-disabled.test.js

店舗マスタ画面の無効化の回帰テスト (潜在監査 M7)。使用中の店舗は削除できず「代わりに無効化してください」と案内していたが、無効化する手段が無かった。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should list disabled shops, marked, when "show disabled" is on (M7)` | 「非表示も表示」で無効な店舗を非表示ラベル付きで一覧に出す |
| `should not let a late "show disabled" response overwrite a newer list when the toggle changes again (M7)` | 切替の連打で遅れて届いた古い応答が新しい一覧を上書きしない |
| `should send the disabled checkbox when adding a shop (M7)` | 追加時に「非表示」チェックを `isDisabled` として送る |
| `should show and send the disabled state when editing a shop (M7)` | 編集時にチェック状態を表示し、変更を送る (再有効化) |

**ファイル**: tests/frontend/pages/shop-management-disabled.test.js

---

### pages/shop-management-side-trip-back.test.js

入出金ウィンドウの「店舗管理」から店舗マスタへ寄り道したときの戻るボタン。これまで戻る手段は、店舗の保存成功と、メニューの「管理 → 入出金管理」だけだった。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should show the back button and go to the transaction page when it is clicked on the side trip` | 呼び出し元が入出金管理 (`transaction_mgmt`) のとき「← 入出金入力に戻る」ボタンを表示し、押すと入出金管理へ移る (入出金ウィンドウは保存済みの状態から復元される) |

**ファイル**: tests/frontend/pages/shop-management-side-trip-back.test.js

---

### pages/shop-management-no-side-trip-back.test.js

メニューから店舗マスタを開いたとき (寄り道ではないとき) は戻り先がないので、戻るボタンを出さない。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should hide the back button when the page is not opened from the transaction window` | 寄り道でなければ「← 入出金入力に戻る」ボタンは非表示 |

**ファイル**: tests/frontend/pages/shop-management-no-side-trip-back.test.js

---

### pages/transaction-management-disabled-shop.test.js

入出金画面で無効な店舗を使った取引の回帰テスト (潜在監査 M7)。選択肢に無効な店舗が無く「未指定」に落ち、保存で店舗が消えていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should keep a disabled shop selected when editing a transaction that names it (M7)` | 編集時は無効な店舗を非表示ラベル付きで選択したまま保存する |
| `should not offer a disabled shop when the transaction is new (M7)` | 新規取引では無効な店舗を選択肢に出さない |

**ファイル**: tests/frontend/pages/transaction-management-disabled-shop.test.js

---

### pages/account-management-disabled.test.js

口座マスタ画面の無効化の回帰テスト (潜在監査 M7)。使用中の口座は削除できず「代わりに無効化してください」と案内していたが、無効化する手段が無かった。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should list disabled accounts, marked, when "show disabled" is on (M7)` | 「非表示も表示」で無効な口座を非表示ラベル付きで一覧に出す (NONE は出さない) |
| `should not let a late "show disabled" response overwrite a newer list when the toggle changes again (M7)` | 切替の連打で遅れて届いた古い応答が新しい一覧を上書きしない |
| `should send the disabled checkbox when adding an account (M7)` | 追加時に「非表示」チェックを `isDisabled` として送る |
| `should show and send the disabled state when editing an account (M7)` | 編集時にチェック状態を表示し、変更を送る (再有効化) |

**ファイル**: tests/frontend/pages/account-management-disabled.test.js

### pages/account-management-save-error-keeps-form.test.js

口座マスタの保存失敗時の回帰テスト (潜在スキャン scan2-M4)。以前は保存に失敗しても入力画面が閉じ、入力内容が消えていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should keep the window open and the typed input when add_account fails with duplicate_code` | 口座コードの重複でバックエンドが拒否しても、画面が開いたまま入力が残る |
| `should keep the window open when a whitespace-only name is stopped before add_account` | 空白だけの名前を入力チェックで止めたときも、画面が開いたまま残る |

**ファイル**: tests/frontend/pages/account-management-save-error-keeps-form.test.js

---

### pages/account-management-validation-i18n.test.js

口座マスタの入力チェックと一覧読み込みエラーの i18n 回帰テスト (潜在スキャン scan2-R8 の続き)。以前は `Account name is required` などの英語が直書きで、口座コード・テンプレート・初期残高のメッセージは存在しない要素を指していたため表示もされなかった。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should show the i18n required message when the account code is empty` | 口座コードが空なら入力欄の下に `validation.required` を出す |
| `should show the i18n required message when the account name is empty` | 口座名が空白だけなら `validation.required` を出す |
| `should show the i18n required message when no template is selected` | テンプレート未選択なら `validation.required` を出す |
| `should show the i18n amount message when the initial balance is empty` | 初期残高が空なら `common.error_amount_not_integer` を出す |
| `should show only the localized message, not the backend detail, when the list fails to load` | 一覧の読み込み失敗時は `account_mgmt.failed_to_load` だけを出し、バックエンドの英語の詳細は出さない |

**ファイル**: tests/frontend/pages/account-management-validation-i18n.test.js

---

### pages/account-management-code-max-length.test.js

口座コードの文字数上限の回帰テスト。以前は口座コードに上限がなく、256 文字を超えるコードも保存できていた (DB の `VARCHAR(50)` は SQLite では強制されない)。上限は新規登録時だけで、登録後はコードを変更できないため、既存の長いコードはそのまま編集できる。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should show a 50-character counter and cut typed input at 50 when an account is added` | 新規登録では口座コード欄に「n / 50」の文字数カウンタが出て、50 文字を超えた入力は切り詰められる |
| `should stop a 51-character code before add_account with the max-length message when an account is added` | 51 文字のコードは `add_account` を呼ぶ前に止まり、`validation.max_length` のメッセージが出る |
| `should send a 50-character code to add_account when an account is added` | 50 文字のコードはそのまま `add_account` に送られる |
| `should keep an existing code longer than 50 characters and send it to update_account when an account is edited` | 編集では口座コード欄が読み取り専用でカウンタもなく、50 文字を超える既存のコードも切り詰めずに `update_account` に送られる |

**ファイル**: tests/frontend/pages/account-management-code-max-length.test.js

---

### pages/transaction-management-disabled-account.test.js

入出金画面で無効な口座を使った取引の回帰テスト (潜在監査 M7)。選択肢に無効な口座が無く、保存で口座が失われていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should keep a disabled account selected when editing a transaction that names it (M7)` | 編集時は無効な口座を非表示ラベル付きで選択したまま保存する |
| `should not offer a disabled account when the transaction is new (M7)` | 新規取引では無効な口座を選択肢に出さない |

**ファイル**: tests/frontend/pages/transaction-management-disabled-account.test.js

---

### pages/transaction-management-category1-has-details.test.js

明細がある取引の大分類変更の回帰テスト (潜在監査 M2)。ヘッダーの大分類だけが変わり、収入の明細が支出の円グラフに混ざっていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should explain why the category cannot change and keep the window open when the transaction has details (M2)` | バックエンドの `category1_has_details` を受けて `transaction_mgmt.category1_has_details` を表示し、モーダルを開いたままにする |

**ファイル**: tests/frontend/pages/transaction-management-category1-has-details.test.js

---

### pages/transaction-management-cancellation.test.js

取引全体のキャンセル（支出 + アプリが作る返金）の画面テスト。通常の支出・キャンセル済みの支出・その返金の3件で実際の入出金画面を起動する。

**テスト数**: 12件

| テスト | 説明 |
|--------|------|
| `should mark the cancelled expense and its refund when the list shows a cancelled pair` | 一覧でキャンセル済みの支出に「キャンセル済」、返金に「キャンセル返金」の印を付ける |
| `should offer the cancellation and keep the fields editable when an actual expense is edited` | 実際の支出の編集ではキャンセル登録ボタンを出し、項目は編集可のまま |
| `should register the cancellation with the refund date and close the windows when the dialog is submitted` | ダイアログの返金日時で `cancel_transaction` を呼び（`YYYY-MM-DD HH:MM:00`）、成功トーストを出して両ウィンドウを閉じる |
| `should explain the refusal and keep the dialog open when the refund date is before the expense` | `cancellation_date_before_expense` を i18n トーストで説明し、ダイアログを開いたままにする |
| `should ask to save first and not open the dialog when the edit window has unsaved changes` | 未保存の変更があるときは保存を促し、ダイアログを開かない |
| `should explain the pair and lock its amount, category and accounts when a cancelled expense is edited` | キャンセル済みの支出の編集で説明を出し、金額・種別・口座・予定を無効化（メモ・日時は編集可） |
| `should keep the locked total when the tax settings of a cancelled expense are changed` | キャンセル済みの支出で税設定を変えても、ロック中の合計額を再計算しない（税設定は編集可） |
| `should start the refund date at the current minute when the expense is in the past` | 返金日時の初期値は現在時刻（分まで） |
| `should start the refund date at the expense when the expense is later than now` | 支出が現在より後なら、返金日時の初期値は支出の日時（支出より前を提案しない） |
| `should unlock the fields again when an ordinary transaction is edited after a refund` | 返金の編集のあと通常の取引を開くと、ロックが外れ説明も消える |
| `should say the refund goes too when a cancelled expense is deleted` | キャンセル済みの支出の削除確認で、返金も削除されると伝える |
| `should say the cancellation is undone when a refund is deleted` | 返金の削除確認で、キャンセルが取り消されると伝え、削除を実行する |

**ファイル**: tests/frontend/pages/transaction-management-cancellation.test.js

---

### modal-open-awaits-onopen.test.js

共有 `Modal` クラスの `open()` の回帰テスト (潜在監査 L6)。`onOpen` の完了を待たずに戻っていたため、入出金画面の下書き復元が後から走る初期化で上書きされていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should settle only after onOpen has finished when onOpen is async (L6)` | 非同期の `onOpen` が終わるまで `open()` の Promise は完了しない (モーダルはすぐ表示) |
| `should settle at once when onOpen is synchronous (L6)` | 同期の `onOpen` ならすぐ完了する |

**ファイル**: tests/frontend/modal-open-awaits-onopen.test.js

---

### pages/transaction-management-restore-draft.test.js

入出金画面の新規取引の下書き復元の回帰テスト (潜在監査 L6)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should keep the restored draft instead of the window's late defaults when the defaults arrive after the restore (L6)` | 復元した日付・店舗・メモが、モーダル自身の初期化 (フォームのリセット・現在日時) で上書きされない |

**ファイル**: tests/frontend/pages/transaction-management-restore-draft.test.js

### pages/transaction-management-shop-roundtrip-draft.test.js

入出金の入力中に店舗管理へ移動して戻る往復の回帰テスト (潜在スキャン scan2-T4)。以前は予定フラグが保存されず、編集中の大分類・口座・税設定も DB の値に戻っていた。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should keep a new transaction scheduled when it makes the shop round trip (T4a)` | 新規で「予定」にチェックして往復しても、チェックが残り予定として保存される |
| `should keep edit-mode changes to rounding, account and memo when the edit makes the shop round trip (T4b)` | 編集中に変えた丸め・口座と、空にしたメモが往復後も残る |
| `should keep category1 cleared when it was cleared in edit mode before the shop round trip (T4c)` | 編集中に空にした大分類が、往復後も DB の値に戻らず空のまま残る (#170 の CodeRabbit 指摘) |

**ファイル**: tests/frontend/pages/transaction-management-shop-roundtrip-draft.test.js

### pages/transaction-management-rejected-save-keeps-form.test.js

入出金の保存が止められた・失敗したときの回帰テスト (潜在スキャン scan2-T5)。以前は入力画面が閉じ、入力内容が消えていた。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should keep the form open when a TRANSFER has both accounts "Unspecified" (T5)` | 出金元・入金先とも「指定なし」の振替を止めても、画面が開いたまま入力が残る |
| `should keep the form open when parseAmountStrict rejects the total ("1e3") (T5)` | 金額 `1e3` を入力チェックで止めても、画面が開いたまま残る |
| `should keep the form open when the backend returns a generic error (T5)` | バックエンドの一般的なエラーでも、画面が開いたまま残る |

**ファイル**: tests/frontend/pages/transaction-management-rejected-save-keeps-form.test.js

---

### pages/transaction-management-restore-disabled-shop.test.js

下書き保存後に無効化された店舗の復元の回帰テスト (潜在監査 M7、L6 修正で到達可能になった)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should not give a restored new transaction a shop when the shop was disabled after the draft was saved (M7)` | 新規取引の復元では無効化された店舗を選ばず「未指定」にする |

**ファイル**: tests/frontend/pages/transaction-management-restore-disabled-shop.test.js

---

### pages/transaction-management-restore-reopened.test.js

下書き復元の途中でモーダルを閉じて開き直した場合の回帰テスト (潜在監査 L6)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should not write the draft into a window when it was reopened while the restore was waiting (L6)` | 復元が待っている間に閉じて開き直したモーダルには、古い下書きを書き込まない |

**ファイル**: tests/frontend/pages/transaction-management-restore-reopened.test.js

---

### pages/transaction-management-add-account-groups.test.js

新規追加ウィンドウの口座欄 (出金元・入金先) の表示を確かめるテスト。以前は、収入や支出の取引を編集して閉じたあとに新規追加を開くと、大分類は未選択なのに、前の取引で隠した口座欄が隠れたままだった。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should show both account fields when the add window is opened first` | 最初に開いた新規追加では、口座欄を両方表示する |
| `should show both account fields when the add window is opened after editing an income` | 収入の取引を編集して閉じたあとの新規追加でも、口座欄を両方表示する |
| `should show both account fields when the add window is opened after editing an expense` | 支出の取引を編集して閉じたあとの新規追加でも、口座欄を両方表示する |
| `should hide the unused account field when an income is opened after the add window` | 新規追加のあとに収入の取引を開くと、使わない出金元の欄を隠す |

**ファイル**: tests/frontend/pages/transaction-management-add-account-groups.test.js

---

### pages/aggregation-monthly-page.test.js

実際の月次集計画面の回帰テスト (潜在監査 M11 / M12)。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should render common.unspecified when group_name is empty (M12)` | 空の `group_name` を `common.unspecified` で表示 |
| `should not count one transfer (FROM row + TO row) twice in the total row when the axis is account (M11)` | 口座軸の合計行は件数・平均を「—」で表示 (振替の二重計上を避ける) |
| `should not count one transaction spanning two groups twice in the total row when the axis is category2 (M11)` | 費目2軸の合計行も件数・平均を「—」で表示 |
| `should still sum the count into the total row when the axis is category1 (M11)` | 費目1軸では従来どおり件数を合計 (比較用) |
| `should put the minus sign before the yen symbol when the amount is negative (L12)` | 負の金額を「-¥1,234」と表示 (潜在監査 L12) |

**ファイル**: tests/frontend/pages/aggregation-monthly-page.test.js

---

### pages/aggregation-yearly-total-count.test.js

実際の年次集計画面 (共通レンダラ `renderResults`) の回帰テスト (潜在監査 M11)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should not count one transfer twice in the shared total row when the axis is account (M11)` | 口座軸の合計行は件数・平均を「—」で表示 |

**ファイル**: tests/frontend/pages/aggregation-yearly-total-count.test.js

### pages/aggregation-default-period-monthly.test.js

月次集計を開いたときの対象月の回帰テスト (潜在スキャン scan2-A3)。以前は暦の月で決めていたので、起算日 25 日・今日 9 月 10 日だと、まるごと未来の「9 月」が開いていた (ダッシュボードと同じ問題、#178 で修正済み)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should open on the August period that contains today when the start day is 25 and today is 2026-09-10 (scan2-A3)` | 今日を含む「8 月」の期間で開く |

**ファイル**: tests/frontend/pages/aggregation-default-period-monthly.test.js

### pages/aggregation-default-period-yearly.test.js

年次集計を開いたときの対象年の回帰テスト (潜在スキャン scan2-A3)。以前は暦の年で決めていたので、年度の開始が 4/1・今日 2026 年 2 月 10 日だと、まるごと未来の「2026 年度」(2026/4/1〜2027/3/31) が開いていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should open on the 2025 period that contains today when the year starts on 04-01 and today is 2026-02-10 (scan2-A3)` | 今日を含む「2025 年度」で開く |

**ファイル**: tests/frontend/pages/aggregation-default-period-yearly.test.js

### pages/aggregation-monthly-stale.test.js

月次集計の再実行の回帰テスト (潜在スキャン scan2-A4)。以前は古い要求の結果を捨てる仕組みが無く、遅れて届いた古い結果が新しい表を上書きしたり、古い要求のエラーが新しい表を消したりしていた。シナリオは 5 画面共通で `pages/_aggregation-stale.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should drop the older result when a slower, older request finishes later (scan2-A4)` | 遅れて届いた古い結果は捨てられ、新しい表のまま |
| `should neither show the error nor clear the table when an older request fails later (scan2-A4)` | 遅れて失敗した古い要求のエラーは出ず、新しい表も消えない |
| `should keep the loading state until the latest request finishes when an older request finishes first (scan2-A4)` | 古い要求が先に終わっても読み込み中の表示は消えず、最後の要求が終わったときに消える |
| `should not strand the running request when an Execute is stopped by the input checks (scan2-A4)` | 入力チェックで止まった実行は要求を始めないので、実行中の要求は「最後」のままで、終わると読み込み中の表示が消える (CodeRabbit on #179) |

**ファイル**: tests/frontend/pages/aggregation-monthly-stale.test.js

### pages/aggregation-daily-stale.test.js

日次集計の再実行の回帰テスト (潜在スキャン scan2-A4)。以前は古い要求の結果を捨てる仕組みが無く、遅れて届いた古い結果が新しい表を上書きしたり、古い要求のエラーが新しい表を消したりしていた。シナリオは 5 画面共通で `pages/_aggregation-stale.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should drop the older result when a slower, older request finishes later (scan2-A4)` | 遅れて届いた古い結果は捨てられ、新しい表のまま |
| `should neither show the error nor clear the table when an older request fails later (scan2-A4)` | 遅れて失敗した古い要求のエラーは出ず、新しい表も消えない |
| `should keep the loading state until the latest request finishes when an older request finishes first (scan2-A4)` | 古い要求が先に終わっても読み込み中の表示は消えず、最後の要求が終わったときに消える |
| `should not strand the running request when an Execute is stopped by the input checks (scan2-A4)` | 入力チェックで止まった実行は要求を始めないので、実行中の要求は「最後」のままで、終わると読み込み中の表示が消える (CodeRabbit on #179) |

**ファイル**: tests/frontend/pages/aggregation-daily-stale.test.js

### pages/aggregation-weekly-stale.test.js

週次集計の再実行の回帰テスト (潜在スキャン scan2-A4)。以前は古い要求の結果を捨てる仕組みが無く、遅れて届いた古い結果が新しい表を上書きしたり、古い要求のエラーが新しい表を消したりしていた。シナリオは 5 画面共通で `pages/_aggregation-stale.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should drop the older result when a slower, older request finishes later (scan2-A4)` | 遅れて届いた古い結果は捨てられ、新しい表のまま |
| `should neither show the error nor clear the table when an older request fails later (scan2-A4)` | 遅れて失敗した古い要求のエラーは出ず、新しい表も消えない |
| `should keep the loading state until the latest request finishes when an older request finishes first (scan2-A4)` | 古い要求が先に終わっても読み込み中の表示は消えず、最後の要求が終わったときに消える |
| `should not strand the running request when an Execute is stopped by the input checks (scan2-A4)` | 入力チェックで止まった実行は要求を始めないので、実行中の要求は「最後」のままで、終わると読み込み中の表示が消える (CodeRabbit on #179) |

**ファイル**: tests/frontend/pages/aggregation-weekly-stale.test.js

### pages/aggregation-period-stale.test.js

期間指定集計の再実行の回帰テスト (潜在スキャン scan2-A4)。以前は古い要求の結果を捨てる仕組みが無く、遅れて届いた古い結果が新しい表を上書きしたり、古い要求のエラーが新しい表を消したりしていた。シナリオは 5 画面共通で `pages/_aggregation-stale.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should drop the older result when a slower, older request finishes later (scan2-A4)` | 遅れて届いた古い結果は捨てられ、新しい表のまま |
| `should neither show the error nor clear the table when an older request fails later (scan2-A4)` | 遅れて失敗した古い要求のエラーは出ず、新しい表も消えない |
| `should keep the loading state until the latest request finishes when an older request finishes first (scan2-A4)` | 古い要求が先に終わっても読み込み中の表示は消えず、最後の要求が終わったときに消える |
| `should not strand the running request when an Execute is stopped by the input checks (scan2-A4)` | 入力チェックで止まった実行は要求を始めないので、実行中の要求は「最後」のままで、終わると読み込み中の表示が消える (CodeRabbit on #179) |

**ファイル**: tests/frontend/pages/aggregation-period-stale.test.js

### pages/aggregation-yearly-stale.test.js

年次集計の再実行の回帰テスト (潜在スキャン scan2-A4)。以前は古い要求の結果を捨てる仕組みが無く、遅れて届いた古い結果が新しい表を上書きしたり、古い要求のエラーが新しい表を消したりしていた。シナリオは 5 画面共通で `pages/_aggregation-stale.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should drop the older result when a slower, older request finishes later (scan2-A4)` | 遅れて届いた古い結果は捨てられ、新しい表のまま |
| `should neither show the error nor clear the table when an older request fails later (scan2-A4)` | 遅れて失敗した古い要求のエラーは出ず、新しい表も消えない |
| `should keep the loading state until the latest request finishes when an older request finishes first (scan2-A4)` | 古い要求が先に終わっても読み込み中の表示は消えず、最後の要求が終わったときに消える |
| `should not strand the running request when an Execute is stopped by the input checks (scan2-A4)` | 入力チェックで止まった実行は要求を始めないので、実行中の要求は「最後」のままで、終わると読み込み中の表示が消える (CodeRabbit on #179) |

**ファイル**: tests/frontend/pages/aggregation-yearly-stale.test.js

### pages/aggregation-monthly-language-change.test.js

月次集計の言語切替の回帰テスト。集計結果のグループ名はバックエンドが要求時の言語で返すため、集計後に言語を切り替えても表のグループ名が元の言語のまま残っていた。最後に始めた集計 (表示中、または応答待ち) を同じ条件でやり直す。シナリオは 5 画面共通で `pages/_aggregation-language.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should not run the aggregation when the language is changed before any result is shown` | 一度も実行していなければ、言語切替では集計しない |
| `should run the aggregation again when the language is changed after a result is shown` | 結果の表示後に言語を切り替えると集計をやり直し、グループ名が新しい言語になる |
| `should run it with the shown conditions when the form was edited after the result` | 結果の表示後に条件欄を書き換えて (入力チェックで止まる値にして) も、やり直しは表示中の結果と同じ条件で行う |
| `should run it again when the language is changed while the first aggregation is running` | 最初の集計の応答前に言語を切り替えてもやり直し、遅れて届いた元の言語の結果は捨てる |

**ファイル**: tests/frontend/pages/aggregation-monthly-language-change.test.js

### pages/aggregation-daily-language-change.test.js

日次集計の言語切替の回帰テスト。集計結果のグループ名はバックエンドが要求時の言語で返すため、集計後に言語を切り替えても表のグループ名が元の言語のまま残っていた。最後に始めた集計 (表示中、または応答待ち) を同じ条件でやり直す。シナリオは 5 画面共通で `pages/_aggregation-language.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should not run the aggregation when the language is changed before any result is shown` | 一度も実行していなければ、言語切替では集計しない |
| `should run the aggregation again when the language is changed after a result is shown` | 結果の表示後に言語を切り替えると集計をやり直し、グループ名が新しい言語になる |
| `should run it with the shown conditions when the form was edited after the result` | 結果の表示後に条件欄を書き換えて (入力チェックで止まる値にして) も、やり直しは表示中の結果と同じ条件で行う |
| `should run it again when the language is changed while the first aggregation is running` | 最初の集計の応答前に言語を切り替えてもやり直し、遅れて届いた元の言語の結果は捨てる |

**ファイル**: tests/frontend/pages/aggregation-daily-language-change.test.js

### pages/aggregation-weekly-language-change.test.js

週次集計の言語切替の回帰テスト。集計結果のグループ名はバックエンドが要求時の言語で返すため、集計後に言語を切り替えても表のグループ名が元の言語のまま残っていた。最後に始めた集計 (表示中、または応答待ち) を同じ条件でやり直す。シナリオは 5 画面共通で `pages/_aggregation-language.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should not run the aggregation when the language is changed before any result is shown` | 一度も実行していなければ、言語切替では集計しない |
| `should run the aggregation again when the language is changed after a result is shown` | 結果の表示後に言語を切り替えると集計をやり直し、グループ名が新しい言語になる |
| `should run it with the shown conditions when the form was edited after the result` | 結果の表示後に条件欄を書き換えて (入力チェックで止まる値にして) も、やり直しは表示中の結果と同じ条件で行う |
| `should run it again when the language is changed while the first aggregation is running` | 最初の集計の応答前に言語を切り替えてもやり直し、遅れて届いた元の言語の結果は捨てる |

**ファイル**: tests/frontend/pages/aggregation-weekly-language-change.test.js

### pages/aggregation-period-language-change.test.js

期間指定集計の言語切替の回帰テスト。集計結果のグループ名はバックエンドが要求時の言語で返すため、集計後に言語を切り替えても表のグループ名が元の言語のまま残っていた。最後に始めた集計 (表示中、または応答待ち) を同じ条件でやり直す。シナリオは 5 画面共通で `pages/_aggregation-language.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should not run the aggregation when the language is changed before any result is shown` | 一度も実行していなければ、言語切替では集計しない |
| `should run the aggregation again when the language is changed after a result is shown` | 結果の表示後に言語を切り替えると集計をやり直し、グループ名が新しい言語になる |
| `should run it with the shown conditions when the form was edited after the result` | 結果の表示後に条件欄を書き換えて (入力チェックで止まる値にして) も、やり直しは表示中の結果と同じ条件で行う |
| `should run it again when the language is changed while the first aggregation is running` | 最初の集計の応答前に言語を切り替えてもやり直し、遅れて届いた元の言語の結果は捨てる |

**ファイル**: tests/frontend/pages/aggregation-period-language-change.test.js

### pages/aggregation-yearly-language-change.test.js

年次集計の言語切替の回帰テスト。集計結果のグループ名はバックエンドが要求時の言語で返すため、集計後に言語を切り替えても表のグループ名が元の言語のまま残っていた。最後に始めた集計 (表示中、または応答待ち) を同じ条件でやり直す。シナリオは 5 画面共通で `pages/_aggregation-language.js` にある。

**テスト数**: 4件

| テスト | 説明 |
|--------|------|
| `should not run the aggregation when the language is changed before any result is shown` | 一度も実行していなければ、言語切替では集計しない |
| `should run the aggregation again when the language is changed after a result is shown` | 結果の表示後に言語を切り替えると集計をやり直し、グループ名が新しい言語になる |
| `should run it with the shown conditions when the form was edited after the result` | 結果の表示後に条件欄を書き換えて (入力チェックで止まる値にして) も、やり直しは表示中の結果と同じ条件で行う |
| `should run it again when the language is changed while the first aggregation is running` | 最初の集計の応答前に言語を切り替えてもやり直し、遅れて届いた元の言語の結果は捨てる |

**ファイル**: tests/frontend/pages/aggregation-yearly-language-change.test.js

### language-menu-late-render.test.js

`language-menu.js` の回帰テスト。言語メニューの項目は menu.js がコールバック無しで 1 回、画面がコールバック付きでもう 1 回描く。どちらも `get_language_names` を待つので、コールバック無しの描画が後に終わると、項目は画面のコールバック (集計のやり直しなど) を呼ばなかった。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should run the screen callback when the callback-less render finishes last` | コールバック無しの描画が後に終わっても、項目は画面が最後に渡したコールバックを呼ぶ |

**ファイル**: tests/frontend/language-menu-late-render.test.js

### pages/dashboard-bar-top10.test.js

実際のダッシュボードを起動する回帰テスト (潜在スキャン scan2-A1)。支出の合計は負の値なのに符号付きで降順に並べていたため、棒グラフには小さい支出から並び、上位 10 件から最大の支出 (家賃など) が落ちていた。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should draw the largest expense category first and keep it in the top 10 when there are more than 10 categories (scan2-A1)` | 支出を金額の大きさ順に並べ、最大の支出が先頭に来て上位 10 件に残る |

**ファイル**: tests/frontend/pages/dashboard-bar-top10.test.js

---

### pages/dashboard-recalc-confirm.test.js

実際のダッシュボードを起動する回帰テスト。「ヘッダ合計を一括再計算」の確認がブラウザ標準の `confirm()` で、他のウィンドウとデザインが違っていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should not recalculate when the app confirmation window is cancelled` | アプリの確認ウィンドウが開き、キャンセルすると再計算しない |
| `should recalculate when the confirm button of the app window is pressed` | 確認ボタン (`maintenance.recalc_button`) を押すと再計算する |

**ファイル**: tests/frontend/pages/dashboard-recalc-confirm.test.js

---

### confirm-dialog.test.js

`confirm-dialog.js` (ブラウザ標準の `confirm()` に代わるアプリの確認ウィンドウ) のテスト。ダッシュボードの再計算・元に戻す、口座の削除、費目の非表示、予定入出金の確定、入出金の削除の 6 か所で使う。

**テスト数**: 10件

| テスト | 説明 |
|--------|------|
| `should open an app window with the message, title and button labels when called` | `.modal` のウィンドウに本文 (改行を保つ)・見出し (`common.confirm`)・ボタン名を出す |
| `should show markup in the message as plain text when a name contains it` | 本文に HTML (口座名など) が含まれても、要素にせず文字のまま出す |
| `should resolve true and close when the confirm button is pressed` | 確認ボタンで true を返して閉じる |
| `should resolve false and close when it is closed with %s` (4 ケース) | キャンセル・×・Esc・ウィンドウの外のクリックでは false を返して閉じる |
| `should move Tab and Shift+Tab between its buttons and put the focus on Cancel when it opens` | 開いたときはキャンセルにフォーカスし、Tab / Shift+Tab でボタン間を移る |
| `should use the danger color when the action deletes` | 削除では確認ボタンが赤 (`btn-danger`)、それ以外は `btn-primary` |
| `should answer an earlier, still open question with false when a new one is asked` | 開いたままの前の確認は、新しい確認が来たら false で終わる |

**ファイル**: tests/frontend/confirm-dialog.test.js

---

### no-native-confirm.test.js

`res/js` のどのスクリプトもブラウザ標準の `confirm()` を呼ばないことを確かめる (コメントは除く)。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should not call the native confirm() when the screen scripts are read` | `confirm(` と、グローバルオブジェクト経由の `window.confirm(` / `self.confirm(` / `globalThis.confirm(` の呼び出しが無い (`obj.confirm(` のような他のオブジェクトのメソッドは対象外) |

**ファイル**: tests/frontend/no-native-confirm.test.js

---

### pages/index-admin-recovery.test.js

ログイン画面の管理者の復旧 (menu.js から呼ぶ admin-recovery.js)。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should show the recovery code once before the login form when setup succeeds` | 初回設定のあと、ログインフォームより先に復旧コードを1回だけ表示し、「書き留めました」で画面から消す |
| `should show one message for a wrong name or code when the recovery is refused` | 名前かコードが違うときは、どちらでも `recovery.invalid` を表示 |
| `should not send the form when the recovery code is empty` | 復旧コードが空なら送らず `recovery.code_required` を表示 |
| `should return to the login form with a success message when the code is right` | 正しいコードなら名前・コード・新しいパスワードを送り、ログインフォームに戻って `recovery.success` を表示 |
| `should show the reset notice when the administrator set the password` | 管理者が再設定したユーザーのログインでは `login.password_reset_notice` を消えない警告として表示 |

**ファイル**: tests/frontend/pages/index-admin-recovery.test.js

---

### pages/index-upgrade-login.test.js

1つのデータベースだった版から更新したあとのログイン (index.html の menu.js)。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should take the recovery code off the screen when logging out while it is shown` | 復旧コードの表示中にログアウトすると、画面から消す |
| `should show the recovery code before going on when the administrator logs in the first time` | 更新後の管理者の初回ログインでは、先へ進む前に復旧コードを1回だけ表示する |
| `should say the administrator must log in first when a general user logs in before them` | 管理者より先に一般ユーザーがログインすると `error.admin_login_required` を表示 |

**ファイル**: tests/frontend/pages/index-upgrade-login.test.js

---

### pages/index-missing-common-database.test.js

共通ファイルがないときの起動 (index.html の menu.js)。ユーザーがいないのにデータファイルがあるときは、初期設定ではなくバックアップから戻す案内を出す。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should explain how to restore the backup instead of setup when user files exist without users` | ユーザーのデータファイルがあって共通ファイルがないときは、初期設定とログインを出さず、戻し方の案内を出す |

**ファイル**: tests/frontend/pages/index-missing-common-database.test.js

---

### pages/index-setup-page.test.js

初回セットアップ画面 (`index.html` 上の menu.js) の回帰テスト (潜在監査 L25)。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should reject the admin setup without calling register_admin when the username is blank (L25)` | 空白のみのユーザー名は `register_admin` を送らず `error.username_required` を表示 |
| `should report the username, not the password, when the backend rejects a blank username (L25)` | バックエンドの「Username cannot be empty」をパスワードではなくユーザー名のエラーとして表示 |
| `should show the duplicate-username message when the backend reports duplicate_name (L25)` | `duplicate_name` で `error.username_duplicate` を表示 |

**ファイル**: tests/frontend/pages/index-setup-page.test.js

---

### pages/category-management-page.test.js

実際の費目管理画面の回帰テスト (潜在監査 L19)。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should show the not-found message and reload the tree when moving a vanished category (L19)` | 存在しなくなった費目の移動で `category_mgmt.not_found` を表示しツリーを再読込 |
| `should show the not-found message and reload the tree when showing a vanished category (L19)` | 存在しなくなった費目の再表示でも同様 |

**ファイル**: tests/frontend/pages/category-management-page.test.js

---

### pages/category-management-move-buttons.test.js

実際の費目管理画面で、↑/↓ ボタンが非表示の費目を数えないことを確かめる (潜在スキャン scan2-M5)。非表示の費目は表示中の費目の後ろに並ぶ。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should not let the last visible CATEGORY2 move down when only hidden ones follow (scan2-M5)` | 表示中の最初の中分類は「↑」、最後の中分類は「↓」が押せない (後ろに非表示があっても)。非表示の行には ↑/↓ が無い |
| `should not let the last visible CATEGORY3 move down when only hidden ones follow (scan2-M5)` | 小分類でも同じ |

**ファイル**: tests/frontend/pages/category-management-move-buttons.test.js

---

### pages/transaction-management-filter-hidden-category.test.js

実際の入出金一覧で、費目フィルタに非表示の費目も出ることを確かめる (潜在スキャン scan2-M7)。入力用の選択肢からは外したまま。

**テスト数**: 1件

| テスト | 説明 |
|--------|------|
| `should offer a hidden CATEGORY2 and its CATEGORY3, labelled as hidden, when the list filter is shown (scan2-M7)` | 非表示の中分類「外食」とその小分類が `common.disabled_label` 付きで選べる。表示中の「食費」はラベル無しのまま |

**ファイル**: tests/frontend/pages/transaction-management-filter-hidden-category.test.js

---

### pages/transaction-management-save-before-details.test.js

実際の入出金一覧の編集ウィンドウで、「明細管理」を押したときに保存していないヘッダーの変更が消えないことを確かめる (潜在スキャン scan2-T6)。確認はアプリ内のダイアログ (`#save-before-details-modal`) で出し、ブラウザ標準の `confirm()` は使わない (全テストで呼ばれないことを確認)。

**テスト数**: 5件

| テスト | 説明 |
|--------|------|
| `should save the edited header values when leaving for the details (T6)` | 日付・合計・メモ・予定フラグを変えて「明細管理」を押すと確認ダイアログ (`transaction_mgmt.save_before_details_confirm`) が出て、「保存」で通常の保存によりヘッダーを保存してから移動する |
| `should not save twice when the button is clicked again while saving (T6)` | 保存中にダイアログの「保存」をもう一度押しても、保存は 1 回だけで、保存が終わるまで移動しない |
| `should stay in the edit window without saving when the dialog is cancelled (T6)` | ダイアログで「キャンセル」を押すと、保存も移動もせず、編集ウィンドウが入力した値のまま残る |
| `should close only the dialog, not the edit window behind it, when Esc is pressed (T6)` | Esc キーはダイアログだけを閉じ、後ろの編集ウィンドウは入力した値のまま残る |
| `should move on at once, without asking or saving, when nothing was changed (T6)` | 変更がなければ確認も保存もせずにすぐ移動する |

**ファイル**: tests/frontend/pages/transaction-management-save-before-details.test.js

---

### pages/transaction-management-edit-roundtrip.test.js

実際の入出金一覧の編集ウィンドウで、保存済みヘッダーを開いたときの表示と、保存したときに送る値を確かめる。

**テスト数**: 10件

| テスト | 説明 |
|--------|------|
| `should show the date and time without seconds when the saved date has seconds` | `2026-09-01 10:30:45` は `2026-09-01T10:30` と表示する |
| `should show midnight when the saved date has no time` | 時刻のない日付は 00:00 として表示する |
| `should show an empty memo when the saved memo is null` | メモが null なら空欄で表示する |
| `should show the saved values when a header is opened` | メモ (改行・日本語)、予定フラグ、大分類、出金元口座、合計、端数処理、内税/外税を保存値どおりに表示する |
| `should send the date with :00 seconds when an edited header is saved` | 日時 `2026-09-20T18:05` を `2026-09-20 18:05:00` として送る |
| `should send the memo trimmed when it has surrounding spaces` | メモの前後の空白を取って送る |
| `should send a null memo when the memo has only spaces` | 空白だけのメモは null として送る |
| `should send the account codes with NONE when an account is not chosen` | 口座はコードで送り、未指定は `NONE` のまま送る |
| `should send the saved values back when a header is saved without changes` | 変更せずに保存すると、読み込んだ値をそのまま `update_transaction_header` に送る |
| `should send the converted values to save_transaction_header when a new header is saved` | 新規作成では同じ変換をした値を `save_transaction_header` に送る |

**ファイル**: tests/frontend/pages/transaction-management-edit-roundtrip.test.js

---

### pages/transaction-management-edit-accounts.test.js

実際の入出金一覧の編集ウィンドウで、大分類によって出金元・入金先の欄がどう変わるかと、保存ボタンを押したときの確認を確かめる。口座欄は大分類の名前で決まる (支出は出金元、収入は入金先、振替とそれ以外は両方)。

**テスト数**: 14件

| テスト | 説明 |
|--------|------|
| `should show only the From account when the category is an expense` | 支出では出金元だけを表示する |
| `should show only the To account when the category is an income` | 収入では入金先だけを表示する |
| `should show both accounts when the category is a transfer` | 振替では両方を表示する |
| `should show both accounts when the category is not an expense, income or transfer` | 支出・収入・振替のどれでもない大分類では両方を表示する |
| `should hide both accounts and set them to NONE when no category is chosen` | 大分類を未選択にすると両方を隠し、両方を `NONE` に戻す |
| `should set the To account to NONE when a transfer is changed to an expense` | 振替から支出に変えると、隠れる入金先を `NONE` に戻す (出金元はそのまま) |
| `should set the From account to NONE when a transfer is changed to an income` | 振替から収入に変えると、隠れる出金元を `NONE` に戻す (入金先はそのまま) |
| `should keep both accounts when an expense is changed to a transfer` | 支出から振替に変えたとき、出金元を残したまま入金先と一緒に保存する |
| `should send the header when every field is filled in` | すべて入力済みなら保存ボタンでヘッダーを送る |
| `should not send the header when the date is blank` | 日時が空なら送らず、ウィンドウを開いたままにする |
| `should not send the header when no category is chosen` | 大分類が未選択なら送らない (`required`) |
| `should not send the header when the total is blank` | 合計が空なら送らない (`required`) |
| `should send a total of 0 when the total is 0` | 合計 0 はそのまま 0 として送る |
| `should show the same-account message and not send when a transfer has the same account twice` | 出金元と入金先が同じ振替は送らず、`transaction_mgmt.transfer_same_account` を表示する |

**ファイル**: tests/frontend/pages/transaction-management-edit-accounts.test.js

---

### pages/transaction-management-edit-shop.test.js

実際の入出金一覧の編集ウィンドウで、店舗欄の選択肢、保存済みヘッダーを開いたときの店舗、保存時に送る店舗を確かめる。

**テスト数**: 11件

| テスト | 説明 |
|--------|------|
| `should list Unspecified first and then the shops when the window opens` | 先頭が「未指定」、その後に店舗が get_shops の順で並ぶ |
| `should select Unspecified when a new header is opened` | 新規追加では「未指定」が選ばれている |
| `should select the saved shop when the header has a shop` | 保存済みヘッダーの店舗が選ばれる |
| `should select Unspecified when the saved header has no shop` | 店舗が null のヘッダーは「未指定」になる |
| `should select Unspecified when the saved shop is not in the list` | 一覧に無い店舗のヘッダーは「未指定」になる |
| `should send the saved shop back when a header is saved without changes` | 変更せずに保存すると、保存済みの店舗をそのまま送る |
| `should send the shop as an integer when a shop is chosen` | 選んだ店舗を整数の `shopId` として送る |
| `should send the last chosen shop when the shop is changed twice` | 店舗を 2 回変えると、最後に選んだ店舗を送る |
| `should send null when the shop is changed to Unspecified` | 「未指定」に戻すと null を送る |
| `should send null when a new header is saved with no shop` | 店舗なしの新規ヘッダーは null を送る |
| `should send the shop as an integer when a new header is saved with a shop` | 店舗ありの新規ヘッダーは整数の `shopId` を送る |

**ファイル**: tests/frontend/pages/transaction-management-edit-shop.test.js

---

### pages/transaction-management-edit-modal-errors.test.js

実際の入出金一覧の編集ウィンドウで、どのヘッダーを扱うか (タイトル・読み込むヘッダー・閉じた後の保存先) と、読み込み・保存に失敗したときの表示を確かめる。

**テスト数**: 11件

| テスト | 説明 |
|--------|------|
| `should show the edit title and load that header when a transaction is opened from the list` | 一覧から開くと編集のタイトルになり、その取引のヘッダーを読み込む |
| `should show the add title and load no header when the add window is opened` | 新規追加では追加のタイトルになり、ヘッダーを読み込まない |
| `should save a new header when the add window is opened after an edit window is closed` | 編集ウィンドウを閉じた後の新規追加は、更新ではなく新しいヘッダーとして保存する |
| `should update the second transaction when it is opened after the first is closed` | 1 件目を閉じて 2 件目を開くと、2 件目を更新する |
| `should show the save-failed message with the backend message and keep the window open when the backend refuses the save` | 保存を断られると `transaction_mgmt.failed_to_save` とバックエンドのメッセージを表示し、ウィンドウは開いたまま |
| `should show the save-failed message with the text when the backend answers a plain string` | エラーが文字列のときは、その文字列を添えて表示する |
| `should show the memo limit under the memo and no toast when the backend refuses the memo` | バックエンドがメモの長さで断ると、トーストではなくメモ欄の下に上限超過を表示する |
| `should show the save-failed message when a validation error is not about the memo` | メモ以外の入力エラーは保存失敗のトーストで表示し、メモ欄には出さない |
| `should show no memo message when the window is opened again after a memo error` | メモのエラーの後でウィンドウを開き直すと、メモ欄のエラーは消えている |
| `should show the load-failed message with the backend message when the header cannot be loaded` | ヘッダーを読み込めないと `transaction_mgmt.failed_to_load` とバックエンドのメッセージを表示する |
| `should show the load-failed message with the text when loading answers a plain string` | 読み込みエラーが文字列のときは、その文字列を添えて表示する |

**ファイル**: tests/frontend/pages/transaction-management-edit-modal-errors.test.js

---

### pages/transaction-management-amounts.test.js

実際の入出金一覧と編集ウィンドウで、合計金額の表示と読み取りを確かめる。parseAmountStrict 自体は [parse-amount-strict.test.js](#parse-amount-stricttestjs) が確かめる。

**テスト数**: 12件

| テスト | 説明 |
|--------|------|
| `should show the total with ¥ and commas when it is 1000 or more` | 一覧の合計は `¥` 付きで 3 桁ごとにカンマを入れる (`¥1,234,567`) |
| `should show the total with ¥ and no comma when it is below 1000` | 1000 未満はカンマなし (`¥999`) |
| `should show ¥0 when the total is 0` | 0 は `¥0` |
| `should show the saved total as plain digits when a header is opened` | 編集ウィンドウの合計欄はカンマなしの数字で表示する |
| `should send the saved total back when a header is saved without changes` | 変更せずに保存すると、保存済みの合計をそのまま送る |
| `should send the typed total as a number when it is plain digits` | 数字だけの入力は数値として送る |
| `should not send the header when the total has a comma` | 「1,000」は入力欄自体のチェックで止まり、送らない |
| `should not send the header when the total has a decimal point` | 「1099.5」は入力欄自体のチェックで止まり、送らない |
| `should not send the header when the total is negative` | 「-5」は入力欄自体のチェックで止まり、送らない |
| `should show the whole-number message under the total and not send when it is in scientific notation` | 「1e3」は合計欄の下に `common.error_amount_not_integer` を表示し、送らない |
| `should show the whole-number message under the total and not send when it is past the safe integer range` | 安全な整数の範囲を超える数字も同じく断る |
| `should clear the whole-number message when the total is fixed and saved again` | 直して保存し直すとメッセージが消え、送られる |

**ファイル**: tests/frontend/pages/transaction-management-amounts.test.js

---

### pages/transaction-management-account-required.test.js

実際の入出金一覧の編集ウィンドウで、大分類が使う口座を「未指定」のまま保存しようとすると断ることを確かめる (支出は出金元、収入は入金先、振替は両方)。以前は保存でき、ダッシュボードは「未指定」の口座を表示しないため、支出・収入としては数えられるのにどの口座の残高も動かなかった。

**テスト数**: 7件

| テスト | 説明 |
|--------|------|
| `should refuse an expense and mark the From account when it is unspecified` | 出金元が未指定の支出は送らず、出金元の欄の下に `transaction_mgmt.from_account_required` を表示してウィンドウを開いたままにする |
| `should refuse an income and mark the To account when it is unspecified` | 入金先が未指定の収入は送らず、入金先の欄の下に `transaction_mgmt.to_account_required` を表示する |
| `should refuse a transfer and mark the From account when only the To account is chosen` | 出金元が未指定の振替を断り、出金元の欄にだけ表示する |
| `should refuse a transfer and mark the To account when only the From account is chosen` | 入金先が未指定の振替を断り、入金先の欄にだけ表示する |
| `should send an income when its To account is chosen` | 入金先を指定した収入は送る (出金元は `NONE` のまま) |
| `should clear the account message when the save is tried again with the account chosen` | 口座を選んで保存し直すとメッセージが消え、保存する |
| `should show the account-required message and keep the window open when the backend refuses with account_required` | バックエンドが `account_required` で断ったときは `transaction_mgmt.account_required` のトーストを出し、ウィンドウを開いたままにする |

**ファイル**: tests/frontend/pages/transaction-management-account-required.test.js

---

### pages/user-management-password-page.test.js

ユーザー管理画面 (管理者セッション) のパスワード検証の回帰テスト (潜在監査 L24 / L31)。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should report the error on the password field when the password is 16 spaces (L24)` | 空白16文字のパスワードは、未定義キー `user_mgmt.empty_name` をユーザー名欄に出さず、パスワードのエラーとして表示 |
| `should reject the password in the frontend when it is 8 emoji (16 UTF-16 units) (L31)` | 文字数を UTF-16 単位ではなく文字 (コードポイント) で数え、絵文字8文字を拒否 |

**ファイル**: tests/frontend/pages/user-management-password-page.test.js

---

### pages/user-management-nonadmin-page.test.js

ユーザー管理画面 (一般ユーザーセッション) の回帰テスト (潜在監査 L30)。

**テスト数**: 3件

| テスト | 説明 |
|--------|------|
| `should not offer the Add User button when the user is not an admin (L30)` | 一般ユーザーには「ユーザー追加」ボタンを出さない |
| `should hide the empty footer line under the list when the user is not an admin (L30)` | ボタンを隠したあとに区切り線 (フッター) だけが残らないよう、フッターごと隠す |
| `should show no delete button on the own row when the user is not an admin (L30)` | 一般ユーザーの自分の行に削除ボタンを出さない |

**ファイル**: tests/frontend/pages/user-management-nonadmin-page.test.js

---

### pages/index-setup-password-length.test.js

初回セットアップ画面のパスワード文字数の回帰テスト (潜在監査 L31)。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should reject the password on the frontend when admin setup gets 8 emoji (8 chars) (L31)` | 管理者セットアップで絵文字8文字を拒否 |
| `should reject the password on the frontend when user setup gets 8 emoji (8 chars) (L31)` | 一般ユーザーセットアップでも同様 |

**ファイル**: tests/frontend/pages/index-setup-password-length.test.js

---

### release-bundle-excludes-tests.test.js

アプリに同梱されるフォルダ (tauri.conf.json の `build.frontendDist`) にテストが入っていないことの確認。テストが `res/tests` にあった頃は、テストファイルと Jest の `node_modules` がすべてリリース版に入っていた。

**テスト数**: 2件

| テスト | 説明 |
|--------|------|
| `should find no test files when the bundled frontend folder is walked` | 同梱フォルダにテストファイル (`*.test.js` など) がない |
| `should find no node_modules folder when the bundled frontend folder is walked` | 同梱フォルダに `node_modules` がない |

**ファイル**: tests/frontend/release-bundle-excludes-tests.test.js

---

## 集計機能テスト

### aggregation-daily.test.js

日次集計機能のテスト。

**テスト数**: 16件 (jest 実測)

| テストカテゴリ | 説明 |
|--------------|------|
| UI初期化 | 画面の初期表示 |
| 日付入力バリデーション | 日付入力の検証 |
| 集計実行 | 集計処理の実行 |
| Enterキー実行 | Enterキーでの集計実行 |
| グルーピング軸変更 | 集計軸の変更 |
| 口座メモ表示 | 口座メモの表示 |

**ファイル**: tests/frontend/aggregation-daily.test.js

---

### aggregation-weekly.test.js

週次集計機能のテスト。

**テスト数**: 22件 (jest 実測)

| テストカテゴリ | 説明 |
|--------------|------|
| UI初期化 | 画面の初期表示 |
| 基準日バリデーション | 基準日入力の検証 |
| 週開始曜日選択 | 週の開始曜日選択 |
| 集計実行 | 集計処理の実行 |
| 週範囲計算 | 週の範囲計算 |
| グルーピング軸変更 | 集計軸の変更 |
| 口座メモ表示 | 口座メモの表示 |
| 異なる曜日 | 異なる曜日での動作 |

**ファイル**: tests/frontend/aggregation-weekly.test.js

---

### aggregation-monthly.test.js

月次集計機能のテスト。

**テスト数**: 33件 (jest 実測)

| テストカテゴリ | 説明 |
|--------------|------|
| UI初期化 | 画面の初期表示 |
| 年入力バリデーション | 年入力の検証 |
| 月選択 | 月の選択 |
| 年スピナーボタン | 年の増減ボタン |
| 集計実行 | 集計処理の実行 |
| 口座メモ表示 | 口座メモの表示 |
| フィルタートグル | フィルターの切り替え |
| グルーピング軸変更 | 集計軸の変更 |
| 未来日付バリデーション | 未来日付の検証 |

**ファイル**: tests/frontend/aggregation-monthly.test.js

---

### aggregation-yearly.test.js

年次集計機能のテスト。

**テスト数**: 21件 (jest 実測)

| テストカテゴリ | 説明 |
|--------------|------|
| UI初期化 | 画面の初期表示 |
| 年入力バリデーション | 年入力の検証 |
| 年スピナーボタン | 年の増減ボタン |
| 年度開始月選択 | 年度開始月の選択 |
| 集計実行 | 集計処理の実行 |
| 会計年度期間 | 会計年度の期間計算 |
| グルーピング軸変更 | 集計軸の変更 |
| 口座メモ表示 | 口座メモの表示 |

**ファイル**: tests/frontend/aggregation-yearly.test.js

---

### aggregation-period.test.js

期間集計機能のテスト。

**テスト数**: 23件 (jest 実測)

| テストカテゴリ | 説明 |
|--------------|------|
| UI初期化 | 画面の初期表示 |
| 日付範囲バリデーション | 開始日・終了日の検証 |
| 集計実行 | 集計処理の実行 |
| 一般的なユースケース | よくある使い方のテスト |
| グルーピング軸変更 | 集計軸の変更 |
| 口座メモ表示 | 口座メモの表示 |
| 境界値ケース | 境界値のテスト |

**ファイル**: tests/frontend/aggregation-period.test.js

---

## 共通ヘルパー (jest 総計に含めない)

テストファイルが import する補助モジュール。単体ではテストとして走らない。

### aggregation-test-helpers.js

集計機能テスト (aggregation-*.test.js) が共通で import する mock / fixture ヘルパー。単体でテストとして走ることはない。

**ファイル**: tests/frontend/aggregation-test-helpers.js

---

### pages/_user-self-edit-checks.js

ユーザー管理画面で自分自身を編集するときの確認。管理者用と一般ユーザー用の 2 つのテストが、呼ぶコマンドだけ変えて使う (16 件)。自分の行の保存は名前変更だけでも現在のパスワードが必須で、それを DB と照合するコマンド (名前変更だけなら `newPassword` は null) を通る。パスワードなしの名前変更コマンドは使わない。

| テスト | 説明 |
|--------|------|
| `should show the current password, password and confirmation fields when the own row is edited` | 自分の編集では現在のパスワード・パスワード・確認入力の 3 欄を出す |
| `should rename with the current password when only the user name is changed` | 名前だけ変える場合も、現在のパスワードを付けて照合するコマンドで送る (前後の空白を除いた名前、newPassword は null) |
| `should send no new user name when the user name is unchanged` | 名前を変えなければ username は null |
| `should refuse a rename and send nothing when the current password is not entered` | 現在のパスワードなしの名前変更は `error.current_password_required` で断る |
| `should show the incorrect-password message under the current password when the backend refuses it` | バックエンドが現在のパスワードの不一致で断ると、現在のパスワード欄の下に `error.old_password_incorrect` を出す |
| `should change the password with the current password when all three are entered` | 3 欄とも入力すると、再暗号化のコマンドに現在のパスワードと新しいパスワードを送る |
| `should send the new user name with the password change when both are changed` | 名前とパスワードを両方変えると、再暗号化のコマンドに新しい名前も入る |
| `should refuse with the right message and send nothing when %s` (8 ケース) | 確認入力が違う・空・確認入力だけ入力 → `error.password_mismatch`、空白 16 文字 → `error.password_empty`、15 文字・UTF-16 で 19 単位の 15 文字 → `error.password_too_short`、短くて確認入力も違う → `error.password_mismatch`、現在のパスワードなし → `error.current_password_required` |
| `should refuse an empty user name under the field and send nothing even when the password is valid` | 名前が空白だけなら、パスワードが正しくても名前欄の下に `validation.required` を出して送らない |

**ファイル**: tests/frontend/pages/_user-self-edit-checks.js

### line-height-language.test.js

言語を切り替えても行の高さが変わらないことのテスト。すべてのページが `menu.css` を読み込み、`body` に単位なしの line-height を与えてフォーム部品がそれを受け継ぐこと、どのスタイルシートも `normal` に戻さないことを確かめる。

**テスト数**: 35件

**ファイル**: tests/frontend/line-height-language.test.js

---

### pages/account-management-template-language.test.js

口座マスタ画面のテンプレート名が表示言語に従うことのテスト。日本語で開くと日本語、ダイアログを開いたまま英語に切り替えると英語になり、選んだテンプレートはそのまま残る。

**テスト数**: 3件

**ファイル**: tests/frontend/pages/account-management-template-language.test.js

---

### pages/dashboard-changelog-labels.test.js

「ヘッダ合計を一括再計算」の変更ログで、税の端数処理と税区分の名前を dashboard.js に書いた日英の語ではなく i18n キーで表示することのテスト。

**テスト数**: 1件

**ファイル**: tests/frontend/pages/dashboard-changelog-labels.test.js

---

### pages/recurring-rule-language-change.test.js

繰り返し予定画面で英語に切り替えると、費目の選択肢とルール一覧が英語で描き直され、選んでいた値は残ることのテスト。

**テスト数**: 1件

**ファイル**: tests/frontend/pages/recurring-rule-language-change.test.js

---

### pages/transaction-detail-language-change.test.js

明細画面で英語に切り替えると、明細一覧の費目名が英語で描き直されることのテスト。

**テスト数**: 1件

**ファイル**: tests/frontend/pages/transaction-detail-language-change.test.js

---

### pages/transaction-management-account-groups-by-code.test.js

入出金ウィンドウで出金元・入金先のどちらを出すかを、表示名ではなく費目コード（EXPENSE: 出金元、INCOME: 入金先、TRANSFER: 両方）で決めることのテスト。

**テスト数**: 3件

**ファイル**: tests/frontend/pages/transaction-management-account-groups-by-code.test.js

---

### pages/transaction-management-language-change.test.js

入出金一覧の費目名が日本語で始まり、英語に切り替えると一覧とフィルターが英語で描き直されることのテスト。

**テスト数**: 2件

**ファイル**: tests/frontend/pages/transaction-management-language-change.test.js

---

### project-rules.test.js

ソースを読んでプロジェクトのルールを確かめるテスト。SQL は sql_queries.rs だけ、すべての i18n キーに日英の文言、import に `.js`、定数は consts.rs / consts.js、型は src/types、本体ファイルに Rust テストを置かない、camelCase の名前、ファイルが分割の上限を超えない。

**テスト数**: 9件

**ファイル**: tests/frontend/project-rules.test.js

---

## テスト統計サマリー

| カテゴリ | テスト数 |
|---------|---------|
| **画面別テスト** | **83件** |
| pages/index-setup-validation.test.js | 34 |
| pages/user-management-admin-validation.test.js | 33 |
| pages/user-management-self-edit-validation.test.js | 16 |
| **機能別テスト** | **611件** |
| transaction-detail-tax-calculation.test.js | 33 |
| toast.test.js | 14 |
| custom-validity.test.js | 11 |
| tax-calc.test.js | 12 |
| pages/transaction-detail-draft-storage.test.js | 6 |
| pages/transaction-detail-product-link.test.js | 9 |
| pages/transaction-detail-form-page.test.js | 20 |
| pages/product-management-product-draft.test.js | 7 |
| pages/manufacturer-management-product-draft.test.js | 6 |
| modal-double-submit.test.js | 6 |
| modal-stale-save-close.test.js | 2 |
| modal-utils-focus-trap.test.js | 11 |
| header-recalc-focus-trap.test.js | 4 |
| pages/recurring-rule-delete-focus-trap.test.js | 4 |
| pages/transaction-detail-focus-trap.test.js | 6 |
| nav-button-and-amount-style.test.js | 20 |
| indicators-wrap.test.js | 4 |
| pages/product-management-side-trip-return.test.js | 5 |
| pages/manufacturer-management-side-trip-return.test.js | 4 |
| master-crud.test.js | 30 |
| attach-char-counter-ime.test.js | 8 |
| aggregation-error-translate.test.js | 13 |
| aggregation-latest-request.test.js | 2 |
| parse-amount-strict.test.js | 24 |
| format-amount.test.js | 3 |
| format-local-date.test.js | 22 |
| period-end-date.test.js | 2 |
| period-containing.test.js | 16 |
| aggregation-render-unspecified.test.js | 5 |
| pages/transaction-detail-page.test.js | 3 |
| pages/transaction-detail-included-typing.test.js | 1 |
| pages/transaction-detail-unreachable-included-price.test.js | 1 |
| pages/transaction-detail-hidden-category.test.js | 2 |
| pages/transaction-detail-product-suggest.test.js | 6 |
| pages/transaction-management-page.test.js | 4 |
| pages/user-management-page.test.js | 4 |
| pages/user-management-reset-log.test.js | 2 |
| pages/user-management-delete-last-user.test.js | 1 |
| pages/user-management-delete-page.test.js | 9 |
| pages/index-logout-hides-user-setup.test.js | 3 |
| pages/index-login-page.test.js | 12 |
| pages/file-menu-handlers.test.js | 5 |
| pages/recurring-rule-page.test.js | 4 |
| pages/recurring-rule-account-required.test.js | 6 |
| pages/recurring-rule-double-submit.test.js | 1 |
| pages/recurring-rule-period-range.test.js | 5 |
| pages/recurring-rule-anchor-follows-start.test.js | 2 |
| pages/product-management-edit-manufacturer-roundtrip.test.js | 1 |
| pages/recurring-rule-derived-total.test.js | 2 |
| pages/recurring-rule-cycle-options.test.js | 3 |
| pages/recurring-rule-cycle-label-i18n.test.js | 2 |
| pages/recurring-rule-date-order.test.js | 5 |
| pages/recurring-rule-reset.test.js | 1 |
| pages/recurring-rule-rounding-recalc.test.js | 2 |
| pages/menu-i18n-seed.test.js | 2 |
| pages/i18n-literal-user-text.test.js | 7 |
| pages/dashboard-balance-header.test.js | 1 |
| pages/transaction-list-none-account-label.test.js | 1 |
| pages/transaction-list-account-missing.test.js | 8 |
| pages/transaction-list-summary.test.js | 7 |
| pages/transaction-detail-none-account-label.test.js | 1 |
| pages/dashboard-balance-sign.test.js | 3 |
| pages/dashboard-default-period.test.js | 1 |
| pages/dashboard-stale-reload.test.js | 1 |
| single-flight.test.js | 4 |
| pages/product-management-page.test.js | 1 |
| pages/product-management-link-draft.test.js | 5 |
| pages/shop-management-disabled.test.js | 4 |
| pages/shop-management-side-trip-back.test.js | 1 |
| pages/shop-management-no-side-trip-back.test.js | 1 |
| pages/transaction-management-disabled-shop.test.js | 2 |
| pages/account-management-disabled.test.js | 4 |
| pages/account-management-save-error-keeps-form.test.js | 2 |
| pages/account-management-validation-i18n.test.js | 5 |
| pages/account-management-code-max-length.test.js | 4 |
| pages/transaction-management-disabled-account.test.js | 2 |
| pages/transaction-management-category1-has-details.test.js | 1 |
| pages/transaction-management-cancellation.test.js | 12 |
| modal-open-awaits-onopen.test.js | 2 |
| pages/transaction-management-restore-draft.test.js | 1 |
| pages/transaction-management-shop-roundtrip-draft.test.js | 3 |
| pages/transaction-management-rejected-save-keeps-form.test.js | 3 |
| pages/transaction-management-restore-disabled-shop.test.js | 1 |
| pages/transaction-management-restore-reopened.test.js | 1 |
| pages/transaction-management-add-account-groups.test.js | 4 |
| pages/aggregation-monthly-page.test.js | 5 |
| pages/aggregation-yearly-total-count.test.js | 1 |
| pages/aggregation-default-period-monthly.test.js | 1 |
| pages/aggregation-default-period-yearly.test.js | 1 |
| pages/aggregation-monthly-stale.test.js | 4 |
| pages/aggregation-daily-stale.test.js | 4 |
| pages/aggregation-weekly-stale.test.js | 4 |
| pages/aggregation-period-stale.test.js | 4 |
| pages/aggregation-yearly-stale.test.js | 4 |
| pages/aggregation-monthly-language-change.test.js | 4 |
| pages/aggregation-daily-language-change.test.js | 4 |
| pages/aggregation-weekly-language-change.test.js | 4 |
| pages/aggregation-period-language-change.test.js | 4 |
| pages/aggregation-yearly-language-change.test.js | 4 |
| language-menu-late-render.test.js | 1 |
| pages/dashboard-bar-top10.test.js | 1 |
| pages/dashboard-recalc-confirm.test.js | 2 |
| confirm-dialog.test.js | 10 |
| no-native-confirm.test.js | 1 |
| pages/index-admin-recovery.test.js | 5 |
| pages/index-upgrade-login.test.js | 3 |
| pages/index-missing-common-database.test.js | 1 |
| pages/index-setup-page.test.js | 3 |
| pages/category-management-page.test.js | 2 |
| pages/category-management-move-buttons.test.js | 2 |
| pages/transaction-management-filter-hidden-category.test.js | 1 |
| pages/transaction-management-save-before-details.test.js | 5 |
| pages/transaction-management-edit-roundtrip.test.js | 10 |
| pages/transaction-management-edit-accounts.test.js | 14 |
| pages/transaction-management-edit-shop.test.js | 11 |
| pages/transaction-management-edit-modal-errors.test.js | 11 |
| pages/transaction-management-amounts.test.js | 12 |
| pages/transaction-management-account-required.test.js | 7 |
| pages/user-management-password-page.test.js | 2 |
| pages/user-management-nonadmin-page.test.js | 3 |
| pages/index-setup-password-length.test.js | 2 |
| release-bundle-excludes-tests.test.js | 2 |
| **集計機能テスト** | **115件** |
| aggregation-daily.test.js | 16 |
| aggregation-weekly.test.js | 22 |
| aggregation-monthly.test.js | 33 |
| aggregation-yearly.test.js | 21 |
| aggregation-period.test.js | 23 |
| **総計 (jest)** | **829件** |

総計は 画面別 + 機能別 + 集計機能 の合計。

---

## テストの実行方法

### すべてのテストを実行

```bash
cd tests/frontend
npm test
```

### 特定のテストファイルのみ実行

```bash
cd tests/frontend
npm test pages/index-setup-validation.test.js
npm test pages/index-login-page.test.js
npm test pages/user-management-delete-page.test.js
```

### 特定のテストケースのみ実行

```bash
npm test -- --testNamePattern="Empty Password"
npm test -- --testNamePattern="Username Validation"
```

### カバレッジレポート生成

```bash
npm run test:coverage
```

### 権威的なカウントを再取得する

`--json` を付けて jest を走らせ、per-file の実測値を採取。統計サマリー更新時はこれをソースに。`--silent` は付けない (assertion 数が 0 になる)。

```bash
cd tests/frontend
node --experimental-vm-modules node_modules/jest/bin/jest.js --json > /tmp/jest.json
node -e "const j=JSON.parse(require('fs').readFileSync('/tmp/jest.json','utf8')); \
  j.testResults.map(r=>({f:r.name.replace(/^.*\\//,''),n:r.assertionResults.length})) \
  .sort((a,b)=>a.f.localeCompare(b.f)).forEach(r=>console.log(String(r.n).padStart(4)+'  '+r.f)); \
  console.log('total:',j.numTotalTests);"
```

---

## 関連ドキュメント

- [バックエンドテストインデックス](BACKEND_TEST_INDEX.md) - Rustテストの完全一覧
- [テスト概要](TEST_OVERVIEW.md) - テスト戦略と実行ガイド
- [テスト設計](TEST_DESIGN.md) - テストアーキテクチャと設計思想
- [テスト結果](TEST_RESULTS.md) - 最新のテスト実行結果
