# 翻訳ガイド

**バージョン**: 1.0
**最終更新**: 2026-12-31
**対象読者**: 翻訳者（プログラミング経験不要）

---

## [List] 目次

- [概要](#概要)
- [はじめに](#はじめに)
- [翻訳システムのアーキテクチャ](#翻訳システムのアーキテクチャ)
- [新しい言語を追加する方法](#新しい言語を追加する方法)
- [翻訳ワークフロー](#翻訳ワークフロー)
- [翻訳ガイドライン](#翻訳ガイドライン)
- [翻訳のテスト](#翻訳のテスト)
- [翻訳の提出](#翻訳の提出)
- [よくある質問](#よくある質問)

---

## 概要

KakeiBonは、データベース駆動の国際化（i18n）システムを使用しています。すべてのユーザー向けテキストは、SQLiteデータベースの`I18N_RESOURCES`テーブルに保存されています。

### 現在の状況

- **サポート言語**: 日本語（ja）、英語（en）
- **翻訳カバレッジ**: jaとenで100%

### なぜ貢献するのか？

あなたの翻訳は、KakeiBonを世界中のユーザーが利用できるようにします。プログラミング知識は不要です—対象言語に堪能であれば大丈夫です！

---

## はじめに

### 前提条件

**プログラミング経験は不要です！** 必要なのは以下だけです：

1. 対象言語への堪能さ
2. 家計簿・財務用語の基本的な理解
3. テキストエディタ（メモ帳、テキストエディット、または任意のエディタ）
4. オプション: KakeiBonをソースからビルドする能力（テスト用）

### クイックスタート

1. **あなたの言語がすでにサポートされているか確認**
   - 現在: 日本語（ja）、英語（en）
   - [未対応の翻訳リクエストを確認](https://github.com/BonoJovi/KakeiBonByRust/issues?q=label%3Atranslation)

2. **関心を表明**
   - [翻訳リクエストを提出](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=translation.yml)
   - 翻訳したい言語を指定

3. **翻訳テンプレートを入手**
   - CSVまたはスプレッドシートのテンプレートを提供します
   - すべての英語キーと値が含まれています

4. **翻訳して提出**
   - 翻訳を記入
   - GitHub IssueまたはEmailで提出

---

## 翻訳システムのアーキテクチャ

### 仕組み

```
┌─────────────────────────────────────────────────────────────┐
│                    SQLiteデータベース                         │
│                                                             │
│  ┌───────────────────────────────────────────────────────┐ │
│  │              I18N_RESOURCESテーブル                    │ │
│  ├──────────────┬──────────┬─────────────┬──────────────┤ │
│  │ RESOURCE_KEY │ LANG_CODE│   CATEGORY  │RESOURCE_VALUE│ │
│  ├──────────────┼──────────┼─────────────┼──────────────┤ │
│  │ app.title    │   en     │   general   │  KakeiBon    │ │
│  │ app.title    │   ja     │   general   │  家計簿      │ │
│  │ app.title    │   zh     │   general   │  记账本      │ │
│  └──────────────┴──────────┴─────────────┴──────────────┘ │
└─────────────────────────────────────────────────────────────┘
                            ↓
              ┌─────────────────────────────┐
              │   Rustバックエンド（Tauri）   │
              │   i18nサービス              │
              └─────────────────────────────┘
                            ↓
              ┌─────────────────────────────┐
              │   JavaScriptフロントエンド   │
              │   i18n.js                   │
              └─────────────────────────────┘
                            ↓
              ┌─────────────────────────────┐
              │   ユーザーインターフェース    │
              │   <span data-i18n="key">    │
              └─────────────────────────────┘
```

### データベーススキーマ

```sql
CREATE TABLE IF NOT EXISTS I18N_RESOURCES (
    RESOURCE_ID INTEGER NOT NULL,         -- 全言語で一意のID
    RESOURCE_KEY VARCHAR(256) NOT NULL,   -- キー（例: "common.save"）
    LANG_CODE VARCHAR(10) NOT NULL,       -- 言語コード（ja, en）
    RESOURCE_VALUE TEXT NOT NULL,         -- 訳文
    CATEGORY VARCHAR(64),                 -- 分類
    DESCRIPTION VARCHAR(512),             -- 説明
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(RESOURCE_ID),
    UNIQUE(RESOURCE_KEY, LANG_CODE)
);
```

定義は `res/sql/dbaccess.sql` にあります。

### 翻訳カテゴリ

| カテゴリ | 説明 | キーの例 |
|----------|------|----------|
| `general` | 一般的なUI要素 | `app.title`, `app.description` |
| `menu` | メニュー項目 | `menu.file`, `menu.settings` |
| `button` | ボタンラベル | `btn.save`, `btn.cancel` |
| `label` | フォームラベル | `label.username`, `label.password` |
| `msg` | メッセージ | `msg.save_success`, `msg.error` |
| `error` | エラーメッセージ | `error.invalid_input` |
| `validation` | バリデーションメッセージ | `validation.required` |
| `placeholder` | 入力プレースホルダー | `placeholder.search` |

---

## 新しい言語を追加する方法

### ステップ1: 言語コードの選択

**ISO 639-1**言語コードを使用します：

| 言語 | コード | 例 |
|------|--------|-----|
| 中国語（簡体字） | `zh` | 记账本 |
| 韓国語 | `ko` | 가계부 |
| フランス語 | `fr` | Livre de comptes |
| ドイツ語 | `de` | Haushaltsbuch |
| スペイン語 | `es` | Libro de cuentas |
| ポルトガル語 | `pt` | Livro de contas |
| イタリア語 | `it` | Libro dei conti |
| ロシア語 | `ru` | Домашняя бухгалтерия |

### ステップ2: 翻訳テンプレートをリクエスト

1. [Issues](https://github.com/BonoJovi/KakeiBonByRust/issues)にアクセス
2. 「New Issue」→「Translation Request」をクリック
3. 以下を記入:
   - **対象言語**: 例：「中国語（簡体字）」
   - **言語コード**: 例：「zh」
   - **あなたの対応可能性**: 翻訳できる？レビューできる？

### ステップ3: テンプレートを受け取る

メンテナーが以下を提供します：

- **CSVファイル**または**Google Sheets**:
  - 列A: `RESOURCE_KEY`
  - 列B: `CATEGORY`
  - 列C: `RESOURCE_VALUE (English)`（参照用）
  - 列D: `RESOURCE_VALUE (Your Language)`（記入用）

CSVの構造例：

```csv
RESOURCE_KEY,CATEGORY,ENGLISH,YOUR_LANGUAGE
app.title,general,KakeiBon,
app.description,general,Household Budget Manager,
menu.file,menu,File,
menu.settings,menu,Settings,
btn.save,button,Save,
btn.cancel,button,Cancel,
```

---

## 翻訳ワークフロー

### 1. 英語リファレンスの確認

すべての英語翻訳を読んで理解する：
- アプリの機能
- 各キーのコンテキスト
- トーンと丁寧さのレベル

### 2. キーの翻訳

各行について：
1. **コンテキストを理解**
   - このキーは何を表していますか？
   - UIのどこで使われていますか？
   - ボタン、ラベル、メッセージのどれですか？

2. **正確に翻訳**
   - 元の意味を維持
   - あなたの言語で自然な表現を使用
   - 文化的な適切性を考慮

3. **一貫性を保つ**
   - 全体を通して同じ用語を使用
   - 同じトーンと丁寧さのレベルを保つ

### 3. 特殊なケースの処理

#### 文字列内のパラメータ

一部の文字列には`{0}`、`{1}`のようなプレースホルダーが含まれています：

```
English: "Language changed to {0}."
Japanese: "言語を{0}に変更しました。"
Chinese: "语言已更改为{0}。"
```

**重要**: `{0}`、`{1}`のプレースホルダーは、あなたの言語で意味が通る位置に保持してください。

#### HTMLタグ

一部の文字列にはHTMLタグが含まれている場合があります：

```
English: "Click <strong>Save</strong> to continue."
```

**重要**: HTMLタグは保持し、テキスト内容のみを翻訳してください。

#### 単位と数値

地域差を考慮：
- 日付形式（MM/DD/YYYY vs DD/MM/YYYY）
- 通貨記号（¥ vs $ vs €）
- 数値区切り（1,000.00 vs 1.000,00）

---

## 翻訳ガイドライン

### 1. 正確性

✅ **良い例**: 元の意味を保った正確な翻訳
```
English: "Delete this account?"
Chinese: "删除此账户？"
```

❌ **悪い例**: 誤訳または省略
```
English: "Delete this account?"
Chinese: "删除？"（「this account」が欠落）
```

### 2. 一貫性

全体を通して一貫した用語を維持：

| 用語 | 日本語 | 中国語 | 韓国語 |
|------|--------|--------|--------|
| Account | 口座 | 账户 | 계좌 |
| Transaction | 入出金 | 交易 | 거래 |
| Category | 費目 | 类别 | 카테고리 |
| Budget | 予算 | 预算 | 예산 |

### 3. 自然な言語

あなたの言語にとって自然な表現を使用：

✅ **良い例**: ネイティブな自然な表現
```
English: "Are you sure you want to delete?"
Japanese: "本当に削除しますか？"
```

❌ **悪い例**: 直訳（不自然に聞こえる）
```
Japanese: "あなたは削除したいですか確実ですか？"
```

### 4. 丁寧さのレベル

KakeiBonは**丁寧だが過度にフォーマルでない**言語を使用：

- カジュアルすぎない（例：「これ保存する？」）
- フォーマルすぎない（例：「保存していただけますでしょうか」）
- プロフェッショナルでフレンドリー

### 5. 文化的適切性

文化的コンテキストを考慮：
- 金融用語は地域によって異なる場合があります
- 一部の概念は直接翻訳できない場合があります
- 文化的に適切な例を使用

---

## 翻訳のテスト

### オプション1: 視覚的レビュー

コンテキストで翻訳を確認：
1. CSV/スプレッドシートを読む
2. 各テキストがUIでどのように表示されるか想像
3. 一貫性と自然さをチェック

### オプション2: アプリでテスト（推奨）

ソースからKakeiBonをビルドできる場合：

1. **依存関係をインストール**（[インストールガイド](../../../user/ja/INSTALLATION_GUIDE.md)を参照）

2. **データベースに翻訳を追加**
   - メンテナーがこのステップをサポートします
   - または提供されたSQLスクリプトを使用

3. **ビルドして実行**
   ```bash
   cargo tauri build
   ./target/release/KakeiBon
   ```

4. **言語を切り替える**
   - 設定 → 言語 → あなたの言語を選択

5. **すべての画面を確認**
   - すべてのメニュー、ボタン、メッセージをチェック
   - 以下を探す：
     - 切り捨てられたテキスト（長すぎる）
     - ずれたUI要素
     - 誤った翻訳

6. **問題を報告**
   - スクリーンショットを撮る
   - 調整が必要なキーをメモ

---

## SQL INSERT文の作成

翻訳は `res/sql/dbaccess.sql` の INSERT 文として追加します。アプリは起動のたびにこのファイルを実行し、文言を上書きで反映するので、既存のDBにも新しい訳が届きます。`sql/init/i18n/` などルートの `sql/` フォルダーはアプリが読まないので、そこに置いても反映されません。

### SQLの形

```sql
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2569, 'common.save', 'zh', '保存', 'common', 'Save button', datetime('now')),
(2570, 'common.cancel', 'zh', '取消', 'common', 'Cancel button', datetime('now'));
```

### 手順

1. **RESOURCE_ID の最大値を確かめる**: `INSERT OR IGNORE` は使用中のIDの行を黙って捨てるので、必ず最大値の次から使います。メンテナーは `/i18n-add` スキルで確かめられます。手元では次のように調べます
   ```bash
   grep -oP "^\(\K[0-9]+(?=, *')" res/sql/dbaccess.sql | sort -n | tail -1
   ```
2. **行を足す**: 同じキーでも言語ごとに別のIDにします。シングルクォートは `''` と重ねます（例: `'It''s'`）
3. **確かめる**: Jest の `project-rules.test.js` は、すべてのキーに日本語と英語があることを検査します。ファイルを保存すると、IDの重複も検査されます
4. **アプリで見る**: アプリを再起動し、その言語に切り替えて画面を見ます

新しい言語を表示するには、訳の追加だけでなく、言語を受け付けるコード（`src/commands/settings.rs` の `normalize_language` と `src/consts.rs` の言語定数）の変更も要ります。メンテナーが行うので、訳だけ送ってもらえれば十分です。

### 検証チェックリスト

- [ ] RESOURCE_ID が最大値より大きく、重複していない
- [ ] シングルクォートを `''` にした
- [ ] LANG_CODE がそろっている
- [ ] ファイルが UTF-8 のまま
- [ ] アプリを再起動して表示を確かめた

### よくある問題

#### 問題1: 重複IDエラー

```
Error: UNIQUE constraint failed: I18N_RESOURCES.RESOURCE_ID
```

**解決策**: SQLファイル内の重複IDまたは既存IDとの競合を確認してください。

#### 問題2: SQL構文エラー

```
Error: near line 42: syntax error
```

**解決策**: 以下を確認：
- 行間のカンマが欠けている
- 最後の行の末尾のカンマ（削除する）
- エスケープされていないシングルクォート

#### 問題3: エンコーディングの問題

```
Error: Invalid UTF-8 sequence
```

**解決策**: SQLファイルがUTF-8エンコーディングで保存されていることを確認してください。

---

## 翻訳の提出

### 方法1: GitHub Issue（推奨）

1. 翻訳CSV/スプレッドシートを完成させる
2. 元の翻訳リクエストIssueにアクセス
3. 完成したファイルを添付
4. 注意事項や質問を追加

### 方法2: プルリクエスト（上級者向け）

Gitに慣れている場合：

1. リポジトリをフォーク
2. `res/sql/dbaccess.sql` に翻訳を追加
3. SQLマイグレーションファイルを作成（メンテナーがサポート）
4. プルリクエストを提出

### 方法3: Email

送信先: [bonojovi2741@gmail.com](mailto:bonojovi2741@gmail.com)
- 翻訳ファイルを添付
- 言語コードと注意事項を含める

---

## よくある質問

### Q: すべてのキーをすべて一度に翻訳する必要がありますか？

**A**: いいえ！段階的に翻訳できます：
1. 重要なキーから開始（アプリタイトル、メニュー項目、ボタン）
2. メッセージとエラーに移る
3. 使用頻度の低い文字列で完了

### Q: 翻訳が不確かな場合はどうすればよいですか？

**A**:
- GitHub Issueで質問する
- 複数の翻訳オプションを提供
- 不確実性をメモして、レビュアーが支援できるようにする

### Q: 既存の翻訳を改善できますか？

**A**: はい！現在の翻訳に問題を見つけた場合：
1. 翻訳改善Issueを提出
2. 現在の翻訳と提案する改善を提供
3. なぜあなたのバージョンがより良いか説明

### Q: 自分の言語に存在しない用語はどう扱いますか？

**A**: オプション：
1. 外来語を使用（例：「app」→「アプリ」）
2. 概念を説明する
3. コミュニティに提案を求める

### Q: 翻訳にクレジットされますか？

**A**: はい！コントリビューターは以下で認識されます：
- CHANGELOG.md
- コントリビューターセクション
- Gitコミット履歴

### Q: 間違えたらどうなりますか？

**A**: 心配ありません！すべての翻訳はレビューされます：
1. ネイティブスピーカーが翻訳をレビュー
2. メンテナーがアプリでテスト
3. ユーザーが問題を報告
4. 反復して改善

---

## 追加リソース

- **[コントリビューションガイド](../../../../CONTRIBUTING.md)**
- **[テストガイド](../../../testing/ja/TEST_OVERVIEW.md)**
- **[インストールガイド](../../../user/ja/INSTALLATION_GUIDE.md)**
- **[翻訳リクエストを提出](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=translation.yml)**

---

## サポートが必要ですか？

- **GitHub Issues**: [翻訳ディスカッション](https://github.com/BonoJovi/KakeiBonByRust/issues?q=label%3Atranslation)
- **Email**: [bonojovi2741@gmail.com](mailto:bonojovi2741@gmail.com)

---

**KakeiBonを世界中のユーザーに届けるお手伝いをしていただき、ありがとうございます！**

翻訳に貢献していただくあなたの時間と努力に深く感謝します。

**- KakeiBonチーム**
