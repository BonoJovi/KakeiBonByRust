# KakeiBon by Rust ドキュメント索引

**最終更新**: 2026-12-31 JST

KakeiBon by Rust のドキュメントの一覧です。英語版は [INDEX_en.md](INDEX_en.md) です。

---

## 目次

- [利用者向け](#利用者向け)
- [開発者向け](#開発者向け)
- [APIリファレンス](#apiリファレンス)
- [設計](#設計)
- [テスト](#テスト)
- [画面別クイックリファレンス](#画面別クイックリファレンス)
- [履歴資料](#履歴資料)
- [ドキュメントをコードと合わせる仕組み](#ドキュメントをコードと合わせる仕組み)
- [その他](#その他)

---

## 利用者向け

| ドキュメント | 説明 |
|------------|------|
| [インストールガイド](user/ja/INSTALLATION_GUIDE.md) | OS ごとのインストール方法 |
| [セットアップガイド](user/ja/SETUP_GUIDE.md) | インストールから家計簿を付け始めるまで |
| [クイックスタートガイド](user/ja/QUICK_START_GUIDE.md) | 5分で最初の入出金を記録するまで |
| [ユーザーマニュアル](user/ja/USER_MANUAL.md) | すべての機能の説明 |
| [集計機能ユーザーガイド](user/ja/AGGREGATION_USER_GUIDE.md) | 日次・週次・月次・年次・期間別集計の使い方 |
| [FAQ](user/ja/FAQ.md) | よくある質問 |
| [トラブルシューティング](user/ja/TROUBLESHOOTING.md) | 問題の解決方法 |

---

## 開発者向け

| ドキュメント | 説明 |
|------------|------|
| [開発環境セットアップ](developer/ja/setup/DEVELOPMENT_SETUP.md) | Rust、Tauri CLI、Node.js の準備とビルド |
| [開発者ガイド](developer/ja/guides/DEVELOPER_GUIDE.md) | 開発の進め方、自動チェック、ファイルの置き場所 |
| [コーディング規約](developer/ja/guides/CODING_STANDARDS.md) | 命名、定義の置き場所、ファイルの分け方、Rust / JavaScript の書き方 |
| [データベース移行ガイド](developer/ja/guides/DATABASE_MIGRATION.md) | スキーマを変えるときの手順 |
| [翻訳ガイド](developer/ja/guides/translation-guide.md) | 画面の文言（日英）を追加・変更する手順 |
| [ドキュメントポリシー](developer/en/guides/DOCUMENTATION_POLICY.md) | ドキュメントの書き方と同期のルール（日英併記） |

プロジェクトのルールの正本はリポジトリ直下の [CLAUDE.md](../CLAUDE.md) です。

---

## APIリファレンス

フロントエンドから呼ぶ Tauri コマンドの説明です。登録されたすべてのコマンドが、どれかのページに載っています（[自動チェック](#ドキュメントをコードと合わせる仕組み)で確かめています）。

| ドキュメント | 内容 | 主な画面 |
|------------|------|---------|
| [共通API](developer/ja/api/API_COMMON.md) | 呼び出しの決まり、エラーの形、セッション、翻訳、暗号化 | 全画面 |
| [認証・セットアップAPI](developer/ja/api/API_AUTH.md) | 管理者・一般ユーザーの登録、ログイン | index.html |
| [ユーザー管理API](developer/ja/api/API_USER.md) | ユーザーの追加・編集・削除 | user-management.html |
| [費目管理API](developer/ja/api/API_CATEGORY.md) | 3階層の費目 | category-management.html |
| [口座管理API](developer/ja/api/API_ACCOUNT.md) | 口座とテンプレート | account-management.html |
| [入出金管理API](developer/ja/api/API_TRANSACTION.md) | ヘッダー、明細、予定、キャンセル、再計算 | transaction-management.html、transaction-detail-management.html |
| [繰り返し予定API](developer/ja/api/API_RECURRING.md) | 繰り返しルールと予定入出金の生成 | recurring-rule.html |
| [マスタデータAPI](developer/ja/api/API_MASTER_DATA.md) | 店舗、メーカー、商品 | shop / manufacturer / product-management.html |
| [集計API](developer/ja/api/API_AGGREGATION.md) | 集計、ダッシュボード、口座残高 | aggregation*.html、dashboard.html |
| [設定API](developer/ja/api/API_SETTINGS.md) | 言語、フォントサイズ、集計起算日 | 全画面（メニュー）、user-management.html |

---

## 設計

| ドキュメント | 説明 |
|------------|------|
| [アーキテクチャ](developer/ja/design/ARCHITECTURE.md) | 全体の構成、モジュール、データの流れ |
| [データベース設計](developer/ja/design/DATABASE_DESIGN.md) | 全テーブルの定義とインデックス |
| [セキュリティ設計](design/SECURITY_DESIGN.md) | 認証、パスワード、暗号化 |
| [UI設計](design/UI_DESIGN.md) | 画面の作りの方針 |

---

## テスト

| ドキュメント | 説明 |
|------------|------|
| [テスト概要](testing/ja/TEST_OVERVIEW.md) | テストの種類と実行方法 |
| [テスト設計](testing/ja/TEST_DESIGN.md) | テストの書き方 |
| [バックエンドテスト索引](testing/ja/BACKEND_TEST_INDEX.md) | Rust のテスト（一部） |
| [フロントエンドテスト索引](testing/ja/FRONTEND_TEST_INDEX.md) | Jest のテストファイル |

---

## 画面別クイックリファレンス

| 画面 | API | 利用者向けの説明 |
|------|-----|----------------|
| ログイン・初期設定（index.html） | [認証](developer/ja/api/API_AUTH.md) | [初期設定](user/ja/USER_MANUAL.md#初期設定) |
| ユーザー管理（user-management.html） | [ユーザー管理](developer/ja/api/API_USER.md)、[設定](developer/ja/api/API_SETTINGS.md) | [ユーザー管理](user/ja/USER_MANUAL.md#ユーザー管理) |
| 費目管理（category-management.html） | [費目管理](developer/ja/api/API_CATEGORY.md) | [費目管理](user/ja/USER_MANUAL.md#費目管理) |
| 口座管理（account-management.html） | [口座管理](developer/ja/api/API_ACCOUNT.md) | [口座管理](user/ja/USER_MANUAL.md#口座管理) |
| 店舗・メーカー・商品管理 | [マスタデータ](developer/ja/api/API_MASTER_DATA.md) | [店舗管理](user/ja/USER_MANUAL.md#店舗管理) |
| 入出金管理（transaction-management.html） | [入出金管理](developer/ja/api/API_TRANSACTION.md) | [入出金管理](user/ja/USER_MANUAL.md#入出金管理) |
| 明細管理（transaction-detail-management.html） | [入出金管理](developer/ja/api/API_TRANSACTION.md) | [入出金明細の登録](user/ja/USER_MANUAL.md#入出金明細の登録) |
| 繰り返し予定（recurring-rule.html） | [繰り返し予定](developer/ja/api/API_RECURRING.md) | [繰り返し予定](user/ja/USER_MANUAL.md#繰り返し予定) |
| 集計（aggregation*.html） | [集計](developer/ja/api/API_AGGREGATION.md) | [集計機能ユーザーガイド](user/ja/AGGREGATION_USER_GUIDE.md) |
| ダッシュボード（dashboard.html） | [集計](developer/ja/api/API_AGGREGATION.md) | [ダッシュボード](user/ja/USER_MANUAL.md#ダッシュボード) |

---

## 履歴資料

当時の作業の記録です。今のコードとは違うところがあります。各ページの先頭に「履歴資料」と書いてあります。

- **画面の実装ガイド**: [ユーザー管理UI](developer/ja/guides/USER_MANAGEMENT_UI.md)、[費目管理UI](developer/ja/guides/CATEGORY_MANAGEMENT_UI.md)、[口座管理UI](developer/ja/guides/ACCOUNT_MANAGEMENT_UI.md)、[入出金管理UI](developer/ja/guides/TRANSACTION_MANAGEMENT_UI.md)、[入出金管理UI V2](developer/ja/guides/TRANSACTION_MANAGEMENT_UI_V2.md)、[IS_DISABLED実装ガイド](developer/ja/guides/IS_DISABLED_IMPLEMENTATION_GUIDE.md)
- **機能の実装記録**: [I18N実装](developer/ja/guides/I18N_IMPLEMENTATION.md)、[I18Nリソース](developer/ja/guides/I18N_RESOURCES.md)、[動的言語メニュー](developer/ja/guides/DYNAMIC_LANGUAGE_MENU.md)、[フォントサイズ](developer/ja/guides/font-size-implementation.md)、[設定管理](developer/ja/guides/SETTINGS_MANAGEMENT.md)、[ユーザー管理](developer/ja/guides/USER_MANAGEMENT.md)、[暗号化管理](developer/ja/guides/ENCRYPTION_MANAGEMENT.md)、[データベース設定](developer/ja/guides/DATABASE_CONFIGURATION.md)
- **詳細設計**: [入出金設計 V2](design/architecture/TRANSACTION_DESIGN_V2_ja.md)、[セッション管理仕様](design/architecture/session-management-spec.md)、[税額計算ロジック](design/architecture/tax-calculation-logic.md)
- **要件と判断の記録**: [入出金要件定義](design/requirements/TRANSACTION_REQUIREMENTS.md)、[設計問題と修正](design/decisions/DESIGN_ISSUES_AND_FIXES.md)
- **テスト結果**: [テスト実行結果](testing/ja/TEST_RESULTS.md)
- **セキュリティアラート**: [Dependabot アラート #1](security/alerts/dependabot-alert-1-glib.md)

---

## ドキュメントをコードと合わせる仕組み

ドキュメントがコードからずれないように、自動のチェックがあります。

- **チェック用スクリプト**: `python3 .claude/skills/docs-sync/scripts/docs_check.py check`。リンク切れ、存在しないファイルの記載、APIリファレンスに載っていないコマンド、テーブル定義の漏れ、日英の見出しの食い違いなどを見つけます
- **実行のタイミング**: プルリクエストごとの CI（`.github/workflows/docs-check.yml`）と、Claude Code の作業の終わり（`.claude/checks.conf` の `docs`）
- **手順**: Claude Code の `docs-sync` スキル（[SKILL.md](../.claude/skills/docs-sync/SKILL.md)）。KakeiBon 固有の設定は [docs-sync.json](docs-sync.json) にあります
- **ルール**: [ドキュメントポリシー](developer/en/guides/DOCUMENTATION_POLICY.md)

---

## その他

| ドキュメント | 説明 |
|------------|------|
| [プロジェクト参加者](etc/PROJECT_PARTICIPANTS.md) | 開発者・貢献者 |
| [AI開発メトリクス](etc/AI_DEVELOPMENT_METRICS.md) | AI を使った開発の統計 |
| [アクセシビリティ指標](etc/ACCESSIBILITY_INDICATORS.md) | アクセシビリティの対応状況 |
| [ルートREADME](../README.md) | プロジェクトのトップページ |
| [日本語README](../README_ja.md) | 日本語の案内 |
| [CHANGELOG](../CHANGELOG_ja.md) | 変更履歴 |
| [CONTRIBUTING](../CONTRIBUTING_ja.md) | 貢献の方法 |
| [CODE_OF_CONDUCT](../CODE_OF_CONDUCT_ja.md) | 行動規範 |
