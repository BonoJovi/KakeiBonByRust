# 開発者ガイド

**最終更新**: 2026-12-31 JST

## 概要

KakeiBon の開発に加わる人のための入口です。決まりごとの本体は、リポジトリ直下の `CLAUDE.md` と各専門資料にあります。この資料はそこへの道案内です。

---

## プロジェクトの概要

- Tauri v2 のデスクトップ家計簿アプリ（Rust + 素の JavaScript + SQLite）
- 日本語と英語に対応。画面の文言はすべて国際化リソースから出す
- 動作確認済みは Linux と Windows。macOS は未確認
- ライセンスは MIT
- バージョンと依存は `Cargo.toml`、`package.json`、`tests/frontend/package.json` を見る（資料には書き写さない）

全体の構造は [アーキテクチャ設計](../design/ARCHITECTURE.md)、ファイルごとの役割は [プロジェクト構成](../../../../.ai-context/architecture/PROJECT_STRUCTURE.md) にあります。

---

## 開発環境

手順は [開発環境セットアップ](../setup/DEVELOPMENT_SETUP.md) にあります。要点は次のとおりです。

- Rust は `rustup` で入れる。必要なバージョンは `Cargo.toml` の `rust-version`
- Node.js は `package.json` の `engines` に合うもの
- Linux では WebKitGTK などの開発パッケージが要る

---

## よく使うコマンド

```bash
cargo tauri dev                    # 開発用に起動
cargo test                         # Rust のテスト
cd tests/frontend && npm test      # 画面のテスト (Jest)
./scripts/run-all-tests.sh         # 両方を CI と同じ形で
python3 .claude/skills/docs-sync/scripts/docs_check.py   # 資料とコードの一致
./scripts/check-release-docs.sh    # バージョンと日付の一致
./scripts/check-release.sh         # リリース前の確認
cargo tauri build                  # リリースビルド
```

画面の変更を確かめるときは、ブラウザの再読み込みではなくアプリを再起動します。

---

## 決まりごと

`CLAUDE.md` に一覧があります。特に次を守ります。

- 作業はすべて `dev` ブランチで行う。`main` はリリース専用
- SQL はすべて `src/sql_queries.rs` に置き、プリペアドステートメントで実行する
- 本番の Rust コードでは `unwrap()` を使わない
- JavaScript の import には `.js` を付ける
- 画面の文言は国際化リソースから出す。リソースを足すときは RESOURCE_ID の最大値を確かめる（`/i18n-add`）
- 入力チェックは画面とバックエンドの両方で同じ内容にする
- コミットメッセージは英語で `type(scope): description`
- 名前の付け方、定義の置き場所、ファイルを分ける目安も `CLAUDE.md` にある

詳しくは [コーディング規約](CODING_STANDARDS.md) を見てください。

---

## 自動チェック

決まりごとの多くは、人や Claude が覚えていなくても検査されます。

| いつ | 何を | 設定 |
|------|------|------|
| Claude Code のターンの終わり | clippy、Rust と Jest のテスト、資料の確認（変わったファイルに関係するものだけ） | `.claude/checks.conf` |
| feature ブランチへのプッシュ、dev へのプルリクエスト | clippy とテスト | `.github/workflows/feature-branch-test.yml` |
| プルリクエスト | 資料の確認 | `.github/workflows/docs-check.yml` |

`tests/frontend/project-rules.test.js` は、SQL の置き場所や命名などの決まりを Jest の中で確かめます。

---

## よくある作業

| 作業 | 手順 |
|------|------|
| コマンドを足す | `src/commands/<分野>.rs` に書き、`src/lib.rs` の `generate_handler!` に登録する。API リファレンスの日英両方に節を足す |
| テーブルを変える | [データベース移行ガイド](DATABASE_MIGRATION.md) |
| 文言を足す | [翻訳ガイド](translation-guide.md)、`/i18n-add` |
| リリースする | `/release`。3つのバージョンファイル（`Cargo.toml`、`tauri.conf.json`、`package.json`）を揃え、`Cargo.lock` の差分も含める |
| 資料を直す | `docs-sync` スキル（`.claude/skills/docs-sync/SKILL.md`） |

---

## テスト

- Rust: 各モジュールの横の `unit_tests/` に置く。共通の道具は `src/unit_tests/test_helpers.rs`
- 画面: `tests/frontend/`。`pages/` は本物の HTML と画面のモジュールを読み込んで試す
- 不具合を直すときは、先に失敗するテストを書く

詳しくは [テスト概要](../../../testing/ja/TEST_OVERVIEW.md) を見てください。

---

## 関連ドキュメント

- [ドキュメント索引](../../../INDEX_ja.md)
- [アーキテクチャ設計](../design/ARCHITECTURE.md)
- [APIリファレンス](../api/API_COMMON.md)
- [データベース設計](../design/DATABASE_DESIGN.md)
- [コーディング規約](CODING_STANDARDS.md)
- [開発環境セットアップ](../setup/DEVELOPMENT_SETUP.md)
- [貢献ガイド](../../../../CONTRIBUTING_ja.md)
