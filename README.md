# [Book] KakeiBon by Rust（家計簿）

<div align="center">

> **A Modern Household Budget App with Focus on Readability and Usability**  
> **見やすさと使いやすさを追求した、モダンな家計簿アプリケーション**

[![Version](https://img.shields.io/badge/Version-2.9.0-blue)](https://github.com/BonoJovi/KakeiBonByRust/releases/tag/v2.9.0)
[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-v2.11.1-blue.svg)](https://tauri.app/)
[![Tests](https://img.shields.io/badge/tests-1254%20passing-brightgreen.svg)](#test-results--テスト結果)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/bonojovi)

[[J][P] 日本語詳細](README_ja.md) | [[G][B] English Details](README_en.md)

</div>

---

## [Love] Message from Developer / 開発者からのメッセージ

<div style="border: 3px solid #4a90e2; padding: 20px; margin: 20px 0; background-color: #f8f9fa; font-size: 1.1em;">

### 愛すべきKakeiBonユーザの皆さんへ

いつもKakeiBonに気を留めていただき、誠にありがとうございます。
プロジェクト発案者のBonoJovi(Yoshihiro NAKAHARA)です。

**Ver.2.9.0を正式リリースいたしました！**

Ver.2.9.0 は Fable-5 レビューの一括対応リリースです。金額・日付の正確性、トランザクション原子性、i18n の 3 領域を横断する 15 件の修正に加え、管理者による他ユーザー編集の解禁と、TRANSFER で FROM==TO を弾くガードの 2 件を同梱しています。金額入力は小数・カンマ・全角数字を明示的に拒否するようになり、集計バナーの英語 UI への「指定なし」漏れ、商品オートコンプリートの `%` / `_` 誤マッチ、JST 未明の日付前日ずれといった小さな綻びをまとめて塞いでいます。

主な変化：

- **参照中マスタは削除拒否 + 無効化への誘導**: 口座・店舗・メーカー・商品を、以下から参照されているときは削除できなくなりました。トーストで「使用中のため削除できません。代わりに無効化してください」と案内されます。
  - **口座**: 入出金 (FROM/TO) と繰り返し予定 (FROM/TO)
  - **店舗**: 入出金と繰り返し予定
  - **メーカー**: 商品マスタ (無効化された商品も参照とみなします)
  - **商品**: 入出金明細
- **非参照なら従来通り**: 使われていないマスタはこれまでと同様、削除ボタンで論理削除できます。挙動が変わるのは「参照中に削除しようとした場合だけ」です。
- **他ユーザーの参照はブロックしません**: マスタはユーザー毎にスコープされているので、同名 / 同 ID が別ユーザーで使われていても自分の削除は通ります (安全性強化ですが、あなたの操作は自由です)。

内部の改善：

- 4 マスタ横断で共通の削除ロックガード (`ApiError::in_use`) を新設、全マスタで同じパターン
- 参照件数は `SELECT EXISTS(...)` の早期打ち切り SQL で高速に判定
- テスト総数 535 → 551 (+16)、全 PASS。「参照中 → 拒否」「他ユーザー参照 → 通る」の両方をマスタ毎に pin

安定版リリースをご利用になりたい方は、[mainブランチ](https://github.com/BonoJovi/KakeiBonByRust/tree/main)をご参照ください。

現在ご覧いただいている dev ブランチは開発版となり、次期バージョンの機能を開発中です。
最新の機能をいち早く試してみたい方は、こちらの dev ブランチをお使いください。

今後も引き続き機能拡充を進めていく予定です。
GitHub の issue や e メールでのメッセージも受け付けていますので、応援メッセージや将来的に実装してほしい機能など、ちょっとしたことでも良いのでご連絡いただければ幸いです。

それでは、引き続き KakeiBon をご愛顧頂ますよう、お願い申し上げます。

**2026-08-26 (JST) Written by Yoshihiro NAKAHARA**

---

### To All Beloved KakeiBon Users

Thank you for your continued interest in KakeiBon.
I'm BonoJovi (Yoshihiro NAKAHARA), the project initiator.

**We have officially released Ver.2.9.0!**

Ver.2.9.0 is the Fable-5 review rollup. Fifteen fixes across three surfaces (money / date correctness, transactional atomicity, and i18n) plus two user-visible additions: administrators can now edit other users, and a transfer whose FROM and TO accounts are identical is refused instead of silently double-counting. Money inputs now explicitly reject decimals, locale commas, and full-width digits; the aggregation banner no longer leaks Japanese "指定なし" onto the English UI; product autocomplete matches `%` and `_` literally; and the recurring-rule modal's date defaults respect the browser's local timezone so a pre-09:00 JST session no longer shows yesterday's date.

Key changes:

- **Referenced masters are refused deletion and guided to disable**: accounts, shops, manufacturers, and products can no longer be deleted while any of the following names them. You get a toast saying *"Cannot delete this X because it is still used by Y. Disable it instead."*
  - **Accounts**: transactions (FROM/TO) and recurring rules (FROM/TO)
  - **Shops**: transactions and recurring rules
  - **Manufacturers**: products (disabled products still count as a reference)
  - **Products**: transaction details
- **Unused masters still delete the same way**: nothing changes if the row is not referenced anywhere — the delete button still performs a logical delete. Only the "referenced but you tried to delete anyway" case changes.
- **Cross-user references do NOT block your delete**: masters are user-scoped, so a same-name / same-id row belonging to another user does not affect your delete (this is a safety enhancement — your own actions stay free).

Under the hood:

- A shared delete-lock guard (`ApiError::in_use`) is added across all four masters — same pattern everywhere
- Reference presence is checked with `SELECT EXISTS(...)` early-termination SQL
- Test total: 535 → 551 (+16), all passing. Each master pins both "referenced → refused" and "cross-user reference → still succeeds"

If you would like to use the stable release version, please refer to the [main branch](https://github.com/BonoJovi/KakeiBonByRust/tree/main).

The dev branch you are currently viewing is the development version, where we are working on features for the next release.
If you want to try the latest features early, please use this dev branch.

We will continue to enhance the features incrementally, so please look forward to continuous improvements.
We welcome messages via GitHub issues or email, whether it's words of encouragement or suggestions for features you'd like to see in the future — any feedback is appreciated.

Thank you for your continued support of KakeiBon.

**2026-08-26 (JST) Written by Yoshihiro NAKAHARA**

</div>

---

## ⚠️ Errata / 訂正のお知らせ

過去に外部公開したコンテンツ（記事・LinkedIn 投稿・社内ドキュメント等）で、KakeiBon の規模を **「v1.0.0 リリース時 35,000 行」** と表記した箇所がありますが、これは **誤り** です。

v1.0.0 時点の実数（[`count_lines.sh`](count_lines.sh) で計測、2026-05-05 確認）：

- **Code total: 10,394 行** / Grand total: 10,396 行

「35,000 行」は v1.0.2 時点の Code total（38,562 行）に近く、**v1.0.0 時点の規模と認識していた数値が、実際には v1.0.2 時点のものだった可能性が高い**です。同じ誤りに基づく派生数値（「11.67 倍生産性」「35,000 行 ÷ 1ヶ月」など）も同様に正しくありません。

全タグの正確な行数履歴は **[`docs/etc/CODE_LINE_HISTORY.md`](docs/etc/CODE_LINE_HISTORY.md)** を一次情報源としてください。

### 開示 / Disclosure

この誤認の発生について、可能性として **発信者（中原 祥博 / BonoJovi）の統合失調症由来の認知の歪み（誤認）** が関与した可能性があります。発信者は統合失調症の診断を受けて通院中であり（[Message from Developer](#love-message-from-developer--開発者からのメッセージ) でも触れている通り）、思い込みや認識のずれが数値の誤計上につながった可能性は否定できません。

今後は数値を引用する際、必ず `count_lines.sh` と `CODE_LINE_HISTORY.md` で再計測を行います。本訂正をもって、過去の公開数値に対する正規の修正記録とします。

---

Some past externally-published content (articles, LinkedIn posts, internal docs) stated KakeiBon's size as **"35,000 lines at the v1.0.0 release"** — this figure is **incorrect**.

Actual v1.0.0 figures (measured via [`count_lines.sh`](count_lines.sh) on 2026-05-05):

- **Code total: 10,394 lines** / Grand total: 10,396 lines

The "35,000" figure is closest to the v1.0.2 code total (38,562 lines), suggesting it was a v1.0.2-era number that was misattributed to v1.0.0. Derived claims (e.g. "11.67× productivity", "35,000 lines / month") are wrong for the same reason.

The canonical per-tag history is in **[`docs/etc/CODE_LINE_HISTORY.md`](docs/etc/CODE_LINE_HISTORY.md)**.

### Disclosure

The author (Yoshihiro NAKAHARA / BonoJovi), who is openly diagnosed with schizophrenia and currently undergoing treatment (as also referenced in the Developer Message above), acknowledges that **cognitive distortions associated with the condition may have contributed to this misattribution**. Going forward, all cited figures will be re-measured against `count_lines.sh` and `CODE_LINE_HISTORY.md` before publication. This errata serves as the canonical correction record for any prior published numbers.

---

## 📸 Screenshots / スクリーンショット

<table>
<tr>
<td align="center"><b>Dashboard / ダッシュボード</b></td>
<td align="center"><b>Edit Transaction / 入出金編集</b></td>
</tr>
<tr>
<td><img src="docs/screenshots/01-dashboard.png" alt="Dashboard" width="500"></td>
<td><img src="docs/screenshots/02-edit-transaction.png" alt="Edit Transaction" width="500"></td>
</tr>
<tr>
<td align="center"><b>Edit Detail / 明細編集</b></td>
<td align="center"><b>User Management / ユーザー管理</b></td>
</tr>
<tr>
<td><img src="docs/screenshots/03-edit-detail.png" alt="Edit Detail" width="500"></td>
<td><img src="docs/screenshots/04-user-management.png" alt="User Management" width="500"></td>
</tr>
</table>

---

## [Handshake] Join Our Community / コミュニティに参加

**Help make KakeiBon accessible to users worldwide!**
**KakeiBonを世界中のユーザーに届けるお手伝いをしてください！**

We welcome **all types of contributions** - not just code! Whether you're a developer, translator, or user, there's a way for you to contribute.
**あらゆる形の貢献**を歓迎します—コードだけではありません！開発者、翻訳者、ユーザーのいずれであっても、貢献する方法があります。

---

### [World] Translators Wanted! / 翻訳者募集！
**No programming experience needed! / プログラミング経験不要！**

Help make KakeiBon available in your language:
あなたの言語でKakeiBonを利用可能にするお手伝いをしてください：

- ✅ **Currently Supported / 現在サポート**: Japanese (ja), English (en)
- [Globe] **Seeking / 募集中**: Chinese (zh), Korean (ko), French (fr), German (de), Spanish (es), and more!

**How to contribute:**
- Add support for a new language / 新しい言語のサポートを追加
- Improve existing translations / 既存の翻訳を改善
- Review translation accuracy / 翻訳の正確性をレビュー

[Book] **[Translation Guide](docs/developer/en/guides/translation-guide.md)** | **[翻訳ガイド](docs/developer/ja/guides/translation-guide.md)**
🆕 **[Submit Translation Request](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=translation.yml)**

---

### [Test] Testers Wanted! / テスター募集！
**No programming experience needed! / プログラミング経験不要！**

**[Party] NEW: v1.0.7 Multi-Platform Binaries Now Available!**
**[Party] 新着: v1.0.7でマルチプラットフォームバイナリが利用可能に！**

We've just released Windows and macOS binaries through our new CI/CD pipeline, but we **urgently need real hardware testing** as the developer doesn't have access to Windows/Mac environments!

CI/CDパイプライン導入によりWindows/macOSバイナリのリリースを開始しましたが、開発者がWindows/Mac環境を持っていないため、**実機での動作確認が緊急に必要です**！

**Platform Status:**
- ✅ **Linux**: Verified and tested by developer / 開発者により検証済み・テスト済み
- ⚠️ **Windows**: **Binary available but untested on real hardware!** / **バイナリは利用可能だが実機未テスト！**
- ⚠️ **macOS (Intel & Apple Silicon)**: **Binary available but untested on real hardware!** / **バイナリは利用可能だが実機未テスト！**

**What we need from you:**
**お願いしたいこと：**
- [Search] Download and test the latest release on your Windows/Mac / Windows/Macで最新リリースをダウンロード＆テスト
- [Bug] Report any bugs or issues you encounter / 遭遇したバグや問題を報告
- ✅ Confirm if basic features work correctly / 基本機能が正常に動作するか確認
- [Comment] Share your experience (UI/UX feedback welcome!) / 使用感を共有（UI/UXフィードバック歓迎！）
- 🆕 **Review test case validity** - Check if our 800+ tests make sense! / **テストケースの妥当性をレビュー** - 800件以上のテストが妥当かチェック！

**Download:** [Latest Release](https://github.com/BonoJovi/KakeiBonByRust/releases/latest)

[Book] **[Test Overview](docs/testing/en/TEST_OVERVIEW.md)** | **[テスト概要](docs/testing/ja/TEST_OVERVIEW.md)**
[BlueBook] **[Backend Test Index](docs/testing/en/BACKEND_TEST_INDEX.md)** (201 tests) | **[バックエンドテストインデックス](docs/testing/ja/BACKEND_TEST_INDEX.md)** (201件)
[GreenBook] **[Frontend Test Index](docs/testing/en/FRONTEND_TEST_INDEX.md)** (599 tests) | **[フロントエンドテストインデックス](docs/testing/ja/FRONTEND_TEST_INDEX.md)** (599件)
🆕 **[Submit Testing Feedback](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=testing-feedback.yml)**

---

### [Idea] Feature Requests & Feedback / 機能リクエスト & フィードバック

Have ideas to make KakeiBon better?
KakeiBonをより良くするアイデアはありますか？

- 🆕 **[Submit Feature Request](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=feature_request.md)**
- [Bug] **[Report a Bug](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=bug_report.md)**
- [Comment] **[Join Discussions](https://github.com/BonoJovi/KakeiBonByRust/discussions)**

---

### [PC] Developers / 開発者

For code contributions:
コード貢献について：

- [List] **[Contributing Guide](CONTRIBUTING.md)**
- [Fix] **[Development Documentation](docs/developer/en/)**

---

**Every contribution, no matter how small, makes KakeiBon better for everyone.**
**どんなに小さな貢献でも、KakeiBonをみんなにとってより良いものにします。**

**Thank you for your support! / ご支援ありがとうございます！**

---

## [Note] Technical Articles / 技術記事

**Read more about AI-assisted development and other technical insights on Qiita!**  
**AI支援開発やその他の技術的知見についてQiitaで詳しく紹介しています！**

We share articles not only about KakeiBon development but also about AI collaboration techniques, design philosophy, and various technical topics.  
KakeiBon開発だけでなく、AI協働手法、設計思想、その他さまざまな技術トピックについて記事を公開しています。

[Point] **[Visit Qiita Profile / Qiitaプロフィールを見る](https://qiita.com/BonoJovi/)**

---

## [Bookmark] Table of Contents / 目次

- [[WIP] Development Status / 開発状況](#-development-status--開発状況)
- [[Chart] Repository Statistics / リポジトリ統計](#-repository-statistics--リポジトリ統計)
- [[Books] Legacy Version / 前身プロジェクト](#-legacy-version--前身プロジェクト)
- [✨ Key Features / 主な特徴](#-key-features--主な特徴)
- [[Rocket] Current Features / 実装済み機能](#-current-features--実装済み機能)
- [[PC] Technology Stack / 技術スタック](#-technology-stack--技術スタック)
- [[Package] Installation / インストール](#-installation--インストール)
- [[Test] Test Results / テスト結果](#-test-results--テスト結果)
- [[Books] Documentation / ドキュメント](#-documentation--ドキュメント)
- [[Handshake] Contributing / コントリビューション](#-contributing--コントリビューション)
- [[Doc] License / ライセンス](#-license--ライセンス)
- [[Star] Development Roadmap / 開発ロードマップ](#-development-roadmap--開発ロードマップ)

---

## [WIP] Development Status / 開発状況

**[Fire] Actively Under Development / 鋭意開発中**

Development is progressing smoothly, and we strive to update daily!  
開発は順調に進んでおり、できるだけ日々更新するようにしています！

**Project Started / プロジェクト開始**: 2025-10-22 (JST)
**Last Updated / 最終更新**: 2026-01-08 (JST)

> **[Robot] AI-Assisted Development / AI支援開発**  
> This project's source code and documentation are **100% generated** with the assistance of generative AI (GitHub Copilot, Claude), supervised and reviewed by the developer. This demonstrates the potential of AI-assisted development.  
> 本プロジェクトのソースコードおよびドキュメントは、生成AI（GitHub Copilot、Claude）の支援により**100%生成**され、開発者による監修とレビューを経ています。これは、AI支援開発の可能性を示す事例です。
> 
> [Chart] **[See AI Development Metrics & Quality Analysis →](docs/etc/AI_DEVELOPMENT_METRICS.md)**  
> **[AI開発の生産性と品質分析を見る →](docs/etc/AI_DEVELOPMENT_METRICS.md)**

<!-- STATS_START -->
## 📊 Repository Statistics / リポジトリ統計

<div align="center">

### 📈 Daily Traffic / 日次トラフィック

![Daily Traffic Stats](docs/stats_graph_daily.png)

### 📊 Cumulative Traffic / 累積トラフィック

![Cumulative Traffic Stats](docs/stats_graph_cumulative.png)

| Metric | Count |
|--------|-------|
| 👁️ **Total Views** / 総閲覧数 | **73** |
| 📦 **Total Clones** / 総クローン数 | **1,288** |

*Last Updated / 最終更新: 2026-12-16 01:12 UTC*

</div>
<!-- STATS_END -->

---

## [Books] Legacy Version / 前身プロジェクト

**Looking for the stable Lazarus/Free Pascal version? / 安定版（Lazarus/Free Pascal版）をお探しですか？**

[Point] **[KakeiBon (Original)](https://github.com/BonoJovi/KakeiBon)** - すぐに使える完成版！

The original KakeiBon is a **fully functional household budget app** ready to use right now!  
元祖KakeiBonは、**今すぐ使える完成版の家計簿アプリ**です！

**Key Differences / 主な違い:**
- ✅ **Stable & Production-Ready** / **安定版・本番利用可能**
- [Package] **Pre-built Binaries Available** / **ビルド済みバイナリあり**（[Releases](https://github.com/BonoJovi/KakeiBon/releases/)）
- [J][P] **Japanese Interface Only** / **日本語インターフェース専用**
- [Desktop]️ **Linux & Windows Support** / **Linux & Windows 対応**
- [Text] **Large Fonts & Accessibility** / **大きな文字とアクセシビリティ**

**Why Rust Version? / なぜRust版？**

This Rust rewrite offers:
- ⚡ **Better Performance** / より高速
- [Lock] **Enhanced Security** (Argon2 + AES-256-GCM) / 強化されたセキュリティ
- [Globe] **Full Multilingual Support** / 完全多言語対応
- [Art] **Modern Architecture** / モダンなアーキテクチャ
- [Crystal] **Future Expandability** / 将来の拡張性

[Idea] **Try both and choose what works best for you!** / 両方試して、お好みの方をお使いください！

---

## ✨ Key Features / 主な特徴

### [Art] NOT Vibe Coding / NOTバイブコーディング
Built with **proper planning and documentation first**, not vibes  
雰囲気ではなく、**きちんとした計画とドキュメント作成**を先に行う開発スタイル

### [User] Clear User-First Policy / 明確なユーザーファーストポリシーによる設計
Every feature is designed with **explicit user needs and usability** in mind  
すべての機能は**明確なユーザーニーズと使いやすさ**を念頭に置いて設計されています

### [Text] Large, Easy-to-Read Text / 大きな文字で見やすい
Designed with high visibility in mind - comfortable for long-term use  
視認性を重視した設計で、長時間の使用でも目が疲れにくい

### [Build]️ Enterprise-Grade Architecture / エンタープライズグレードのアーキテクチャ
**Session-Based Authentication** throughout all 52 API functions  
**セッションベース認証**を全52個のAPI関数で実装

- [Key] **Secure Session Management** / セキュアなセッション管理
- [Users] **User Isolation** / ユーザーデータの完全分離
- ✅ **Zero Hardcoded User IDs** / ハードコードされたユーザーID排除
- [Test] **800 Tests (100% Pass)** / 800テスト（100%合格）

### [Target] Intuitive User Interface / 直感的な操作性
Simple and clear UI that anyone can master quickly  
誰でもすぐに使いこなせる、シンプルで分かりやすいUI

### ♿ Accessibility Support / アクセシビリティ対応
- **Font Size Adjustment**: Small/Medium/Large/Custom (10-30px)  
  **フォントサイズ調整**: 小/中/大/カスタム（10-30px）
- **Keyboard Navigation**: Fully supported  
  **キーボードナビゲーション**: 完全対応
- **Focus Indicators**: Clear visual feedback  
  **フォーカスインジケーター**: 明確な視覚フィードバック

### [Globe] Multilingual Support / 多言語対応
Switch between Japanese and English seamlessly  
日本語・英語の切り替えが可能

### [Lock] Strong Security / 強固なセキュリティ
- Argon2id password hashing / パスワードハッシュ化
- AES-256-GCM data encryption / データ暗号化
- Role-based access control / ロールベースのアクセス制御

---

## [Rocket] Current Features / 実装済み機能

| Feature / 機能 | Description / 説明 | Status / ステータス |
|----------------|-------------------|---------------------|
| [Key] **Session Management**<br/>**セッション管理** | In-memory session state management<br/>メモリ内セッション状態管理 | ✅ Complete<br/>完成 |
| [Money] **Category Management**<br/>**費目管理** | Hierarchical category system (Major/Middle/Minor)<br/>大分類・中分類・小分類の階層的管理 | ✅ Complete<br/>完成 |
| [Users] **User Management**<br/>**ユーザー管理** | Multi-user support (Admin/General)<br/>マルチユーザー対応（管理者/一般） | ✅ Complete<br/>完成 |
| [Bank] **Account Management**<br/>**口座管理** | Account master data management<br/>口座マスタ管理 | ✅ Complete<br/>完成 |
| [Shop] **Shop Management**<br/>**店舗管理** | Shop master data management<br/>店舗マスタ管理 | ✅ Complete<br/>完成 |
| [Factory] **Manufacturer Management**<br/>**メーカー管理** | Manufacturer master data with IS_DISABLED feature<br/>IS_DISABLED機能付きメーカーマスタ管理 | ✅ Complete<br/>完成 |
| [Package] **Product Management**<br/>**商品管理** | Product master data with manufacturer linkage<br/>メーカー連携付き商品マスタ管理 | ✅ Complete<br/>完成 |
| [World] **Multilingual**<br/>**多言語対応** | Dynamic language switching (JP/EN) - 992 resources<br/>日本語・英語の動的切り替え - 992リソース | ✅ Complete<br/>完成 |
| [Fix] **Customization**<br/>**カスタマイズ** | Font size, language preferences<br/>フォントサイズ、言語設定 | ✅ Complete<br/>完成 |
| [Note] **Transaction Management**<br/>**入出金管理** | Header-level CRUD, filters, pagination<br/>ヘッダレベルCRUD、フィルター、ページネーション | ✅ Complete<br/>完成 |
| [Receipt] **Transaction Details**<br/>**入出金明細** | CRUD operations with smart tax calculation, automatic rounding detection<br/>スマート税計算付きCRUD操作、端数処理自動検出 | ✅ Complete<br/>完成 |
| [Chart] **Reports**<br/>**集計・レポート** | Monthly/annual summaries, graphs<br/>月次・年次レポート、グラフ | [WIP] In Progress<br/>開発中 |

---

## [PC] Technology Stack / 技術スタック

| Category / カテゴリ | Technology / 技術 | Details / 詳細 |
|---------------------|-------------------|----------------|
| **Frontend** / **フロントエンド** | Vanilla JavaScript + HTML5 + CSS3 | ES6 Modules |
| **Backend** / **バックエンド** | Rust + Tauri | v2.8.5 |
| **Database** / **データベース** | SQLite | WAL mode |
| **Security** / **セキュリティ** | Argon2id + AES-256-GCM | Password hashing + Data encryption |
| **Testing** / **テスト** | Jest + Cargo Test | 1013 tests passing (Rust: 390, JS: 623) |
| **i18n Resources** / **翻訳** | JSON-based | 984 resources (505 unique keys, 2 languages) |
| **Code Lines** / **コード行数** | Total / 合計 | ~49,789 lines (Rust: 20,173, JS: 11,796, HTML: 4,011, CSS: 6,683, SQL: 7,126) |

---

## [Package] Installation / インストール

### Windows: Installing a Release / リリース版のインストール

1. Download `KakeiBon_x.y.z_x64-setup.exe` (or `KakeiBon_x.y.z_x64_en-US.msi`) from the [Releases page](https://github.com/BonoJovi/KakeiBonByRust/releases/latest). Download it only from this page.
2. Run the downloaded file.
3. If Windows shows **"Windows protected your PC"** (SmartScreen), click **"More info"**, then **"Run anyway"**.

The installer is not code-signed, so Windows shows this warning for it. The warning does not mean that a problem was found in the file.

1. [Releases ページ](https://github.com/BonoJovi/KakeiBonByRust/releases/latest)から `KakeiBon_x.y.z_x64-setup.exe`（または `KakeiBon_x.y.z_x64_en-US.msi`）をダウンロードします。ダウンロードは必ずこのページから行ってください。
2. ダウンロードしたファイルを実行します。
3. 「WindowsによってPCが保護されました」（SmartScreen）と表示されたら、「詳細情報」をクリックし、続けて「実行」をクリックします。

インストーラにコード署名がないため、Windows がこの警告を出します。ファイルに問題が見つかったという意味ではありません。

To build from source, see below. / ソースからビルドする場合は、以下を参照してください。

### Prerequisites / 前提条件
- Rust 1.70+ (Install via [rustup](https://rustup.rs/) / [rustup](https://rustup.rs/)でインストール)
- Node.js 20+ (for Tauri CLI and the frontend tests / Tauri CLI・フロントエンドテスト用)

### Build & Run / ビルド・実行

```bash
# Clone repository / リポジトリをクローン
git clone https://github.com/BonoJovi/KakeiBonByRust.git
cd KakeiBonByRust

# Run in development mode / 開発モードで起動
cargo tauri dev

# Production build / プロダクションビルド
cargo tauri build
```

---

## [Test] Test Results / テスト結果

```
Backend (Rust) / バックエンド:    390 passing ✅
Frontend (JavaScript) / フロント:  623 passing ✅
Total Tests / 総テスト数:          1013 passing ✅
Success Rate / 成功率:            100%
```

**Recent Improvements / 最近の改善**:
- ✅ **Test Coverage Expansion** / **テストカバレッジ拡大** (2026-05-19)
  - Total test count increased from 800 to 973 tests
  - Backend tests expanded from 201 to 350 tests (recurring rule logic + bounded-field validation)
  - Frontend tests expanded from 599 to 623 tests (toast component + validation coverage)

**Test Count Methodology / テスト件数計測方法**:
- **Current count (973)**: Counts only actual executable test cases (Rust: 350, JavaScript: 623)
- **Methodology / 方法**: Industry-standard test counting (test() and it() blocks only)
- **Note / 注意**: Test count increases reflect actual new test implementations, not measurement changes
  テスト件数の増加は、実際の新規テスト実装を反映しています

See [Test Overview](docs/testing/en/TEST_OVERVIEW.md) for details / 詳細は [テスト概要](docs/testing/ja/TEST_OVERVIEW.md) を参照

---

## [Books] Documentation / ドキュメント

### For Users / ユーザー向け
- [Fix] **Troubleshooting / トラブルシューティング**
  - [English](docs/user/en/TROUBLESHOOTING.md) / [日本語](docs/user/ja/TROUBLESHOOTING.md)

### For Developers / 開発者向け

#### Core Guides / コアガイド
- [Build]️ **Developer Guide / 開発者ガイド**
  - [English](docs/developer/en/guides/DEVELOPER_GUIDE.md) / [日本語](docs/developer/ja/guides/DEVELOPER_GUIDE.md)
- [Test] **Testing Documentation / テストドキュメント**
  - [Book] **[Test Overview](docs/testing/en/TEST_OVERVIEW.md)** / **[テスト概要](docs/testing/ja/TEST_OVERVIEW.md)** - Test strategy and execution guide
  - [BlueBook] **[Backend Test Index](docs/testing/en/BACKEND_TEST_INDEX.md)** / **[バックエンドテストインデックス](docs/testing/ja/BACKEND_TEST_INDEX.md)** - Complete Rust test list (350 tests)
  - [GreenBook] **[Frontend Test Index](docs/testing/en/FRONTEND_TEST_INDEX.md)** / **[フロントエンドテストインデックス](docs/testing/ja/FRONTEND_TEST_INDEX.md)** - Complete JavaScript test list (623 tests)

#### API Documentation / API ドキュメント
- [Folder] **Category Management API / 費目管理 API**
  - [English](docs/developer/en/api/API_CATEGORY.md) / [日本語](docs/developer/ja/api/API_CATEGORY.md)
- [Shop] **Master Data API (Shop, Manufacturer, Product) / マスタデータ API (店舗・メーカー・商品)**
  - [English](docs/developer/en/api/API_MASTER_DATA.md) / [日本語](docs/developer/ja/api/API_MASTER_DATA.md)
- [Money] **Transaction Management API / 入出金管理 API**
  - [English](docs/developer/en/api/API_TRANSACTION.md) / [日本語](docs/developer/ja/api/API_TRANSACTION.md)

#### UI Documentation / UI ドキュメント
- [Users] **User Management UI / ユーザー管理 UI**
  - [English](docs/developer/en/guides/USER_MANAGEMENT_UI.md) / [日本語](docs/developer/ja/guides/USER_MANAGEMENT_UI.md)
- [Bank] **Account Management UI / 口座管理 UI**
  - [English](docs/developer/en/guides/ACCOUNT_MANAGEMENT_UI.md) / [日本語](docs/developer/ja/guides/ACCOUNT_MANAGEMENT_UI.md)
- [Folder] **Category Management UI / 費目管理 UI**
  - [English](docs/developer/en/guides/CATEGORY_MANAGEMENT_UI.md) / [日本語](docs/developer/ja/guides/CATEGORY_MANAGEMENT_UI.md)
- [Factory] **Manufacturer & Product Management / メーカー・商品管理**
  - [English](docs/etc/MANUFACTURER_PRODUCT_MANAGEMENT.md) / [日本語](docs/etc/MANUFACTURER_PRODUCT_MANAGEMENT.md)
- [Money] **Transaction Management UI / 入出金管理 UI**
  - [English](docs/developer/en/guides/TRANSACTION_MANAGEMENT_UI_V2.md) / [日本語](docs/developer/ja/guides/TRANSACTION_MANAGEMENT_UI_V2.md)

#### Feature Implementation / 機能実装
- [Abacus] **Tax Calculation Logic / 税計算ロジック**
  - [Bilingual / 日英併記](docs/design/architecture/tax-calculation-logic.md)
- [Globe] **I18N Implementation / 国際化実装**
  - [English](docs/developer/en/guides/I18N_IMPLEMENTATION.md) / [日本語](docs/developer/ja/guides/I18N_IMPLEMENTATION.md)
- [World] **I18N Resources / 国際化リソース**
  - [English](docs/developer/en/guides/I18N_RESOURCES.md) / [日本語](docs/developer/ja/guides/I18N_RESOURCES.md)
- [Globe] **Dynamic Language Menu / 動的言語メニュー**
  - [English](docs/developer/en/guides/DYNAMIC_LANGUAGE_MENU.md) / [日本語](docs/developer/ja/guides/DYNAMIC_LANGUAGE_MENU.md)
- [Text] **Font Size Implementation / フォントサイズ実装**
  - [English](docs/developer/en/guides/font-size-implementation.md) / [日本語](docs/developer/ja/guides/font-size-implementation.md)
- ♿ **Accessibility Indicators / アクセシビリティインジケーター**
  - [English](docs/etc/ACCESSIBILITY_INDICATORS.md) / [日本語](docs/etc/ACCESSIBILITY_INDICATORS.md)
- [No] **IS_DISABLED Implementation / IS_DISABLED実装**
  - [English](docs/developer/en/guides/IS_DISABLED_IMPLEMENTATION_GUIDE.md) / [日本語](docs/developer/ja/guides/IS_DISABLED_IMPLEMENTATION_GUIDE.md)

#### Database & Security / データベース・セキュリティ
- [Cabinet]️ **Database Configuration / データベース設定**
  - [English](docs/developer/en/guides/DATABASE_CONFIGURATION.md) / [日本語](docs/developer/ja/guides/DATABASE_CONFIGURATION.md)
- [Refresh] **Database Migration / データベースマイグレーション**
  - [English](docs/developer/en/guides/DATABASE_MIGRATION.md) / [日本語](docs/developer/ja/guides/DATABASE_MIGRATION.md)
- [Key] **Encryption Management / 暗号化管理**
  - [English](docs/developer/en/guides/ENCRYPTION_MANAGEMENT.md) / [日本語](docs/developer/ja/guides/ENCRYPTION_MANAGEMENT.md)
- [User] **User Management / ユーザー管理**
  - [English](docs/developer/en/guides/USER_MANAGEMENT.md) / [日本語](docs/developer/ja/guides/USER_MANAGEMENT.md)
- ⚙️ **Settings Management / 設定管理**
  - [English](docs/developer/en/guides/SETTINGS_MANAGEMENT.md) / [日本語](docs/developer/ja/guides/SETTINGS_MANAGEMENT.md)

#### Design Documents / 設計ドキュメント
- [Money] **Transaction Design V2 / 入出金設計 V2**
  - [English](docs/design/architecture/TRANSACTION_DESIGN_V2.md) / [日本語](docs/design/architecture/TRANSACTION_DESIGN_V2_ja.md)

### Project Information / プロジェクト情報
- [Users] **Project Participants / プロジェクト参加者**
  - [English](docs/etc/PROJECT_PARTICIPANTS.md) / [日本語](docs/etc/PROJECT_PARTICIPANTS.md)

---

## [Handshake] Contributing / コントリビューション

Contributions are welcome! / プルリクエストを歓迎します！

1. Fork this repository / このリポジトリをフォーク
2. Create a feature branch / フィーチャーブランチを作成  
   `git checkout -b feature/AmazingFeature`
3. Commit your changes / 変更をコミット  
   `git commit -m 'Add some AmazingFeature'`
4. Push to the branch / ブランチにプッシュ  
   `git push origin feature/AmazingFeature`
5. Open a Pull Request / プルリクエストを開く

See [CONTRIBUTING.md](CONTRIBUTING.md) for details / 詳細は [CONTRIBUTING.md](CONTRIBUTING.md) を参照

---

## [Doc] License / ライセンス

This project is licensed under the terms in the [LICENSE](LICENSE) file.  
このプロジェクトは [LICENSE](LICENSE) の下でライセンスされています。

---

## [Star] Development Roadmap / 開発ロードマップ

- [x] User management / ユーザー管理機能
- [x] Category management / 費目管理機能
- [x] Multilingual support / 多言語対応
- [x] Accessibility features / アクセシビリティ機能
- [x] Transaction management / 入出金データ管理
- [x] Monthly/annual reports / 月次・年次集計
- [ ] Data export (CSV) / データエクスポート（CSV）
- [ ] Backup & restore / バックアップ・リストア

---

<div align="center">

**Made with ❤️ and Rust**

[Report Bug / バグ報告](https://github.com/BonoJovi/KakeiBonByRust/issues) · [Request Feature / 機能リクエスト](https://github.com/BonoJovi/KakeiBonByRust/issues)

[![Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/bonojovi)

</div>
