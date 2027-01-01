# テスト概要

**最終更新**: 2026-12-31 JST

## 概要

KakeiBon のテストの全体像です。テストの件数は変わり続けるので、ここには書きません。実行すると表示されます。

---

## テストの種類

| 種類 | 場所 | 道具 | 試すこと |
|------|------|------|---------|
| Rust の単体テスト | 各モジュールの横の `unit_tests/` | `cargo test` | サービス、コマンド、移行、検証 |
| 潜在不具合の回帰テスト | `src/latent_audit/`、`src/services/latent_audit/` | `cargo test`（`scripts/run-latent-audit-tests.sh` で絞り込み） | 監査で見つけた不具合が戻らないこと |
| 画面のテスト | `tests/frontend/pages/` | Jest + jsdom | 本物の HTML と画面のモジュールを読み込み、操作して結果を確かめる |
| 共有モジュールのテスト | `tests/frontend/*.test.js` | Jest | 税計算、日付、モーダルなどの部品 |
| プロジェクトの決まり | `tests/frontend/project-rules.test.js` | Jest | SQL の置き場所、import、命名、ファイルの大きさ |

Rust の共通の道具:

- `src/unit_tests/test_helpers.rs`: テスト用DBの準備（`setup_test_db`、`create_test_admin` など）
- `src/unit_tests/validation_tests.rs`: 複数のモジュールで使うパスワードのテストスイート

---

## 実行方法

```bash
./scripts/run-all-tests.sh          # Rust と Jest の両方（CI と同じ）
cargo test                          # Rust のすべて
cargo test services::account        # モジュールで絞る
cargo test should_reject -- --nocapture   # 名前で絞り、出力も表示
cd tests/frontend && npm install    # 初回だけ
cd tests/frontend && npm test       # Jest のすべて
cd tests/frontend && npm test -- pages/recurring-rule   # ファイル名で絞る
```

Jest は `npx jest` ではなく `npm test` で実行します（ES モジュールのための `--experimental-vm-modules` が付きます）。Node.js の対応範囲は `tests/frontend/package.json` の `engines` にあります。

---

## 自動で実行されるとき

| いつ | 何を | 設定 |
|------|------|------|
| Claude Code のターンの終わり | 変わったファイルに関係するテスト | `.claude/checks.conf` |
| feature ブランチへのプッシュ、dev へのプルリクエスト | clippy、Rust と Jest のテスト | `.github/workflows/feature-branch-test.yml` |

---

## 新しいテストの追加

### Rust

テストは本体のファイルに書かず、横の `unit_tests/<モジュール>.rs` に置きます。本体の末尾で次のようにつなぐので、非公開の関数も試せます。

```rust
#[cfg(test)]
#[path = "unit_tests/account.rs"]
mod tests;
```

名前は `should_<結果>_when_<条件>` にします。不具合を直すときは、先に失敗するテストを書きます。

### JavaScript

アプリのルールの写しではなく、本物の画面を試します。`tests/frontend/pages/_page-harness.js` で画面を起動し、フォームに入力して送信し、表示されたメッセージと `invoke` に送られたコマンドを確かめます。

```javascript
// tests/frontend/pages/new-screen.test.js
import { jest } from '@jest/globals';
import { mockPageModules, loadPageBody, bootPage, flush, callsOf } from './_page-harness.js';

const { invoke } = mockPageModules(jest, {
    invoke: (cmd) => (cmd === 'save_something' ? 1 : null),
});

loadPageBody('new-screen.html');
await import('../../../res/js/new-screen.js');
await bootPage();

test('should show the required message and not save when the name is blank', async () => {
    document.getElementById('name').value = '   ';
    document.getElementById('new-form').dispatchEvent(
        new Event('submit', { cancelable: true, bubbles: true })
    );
    await flush(10);

    const nameError = document.getElementById('name').parentElement.querySelector('.validation-error');
    expect(nameError.textContent).toBe('validation.required');
    expect(callsOf(invoke, 'save_something')).toHaveLength(0);
});
```

複数の画面に共通の確認は、使うテストの横の補助ファイルにまとめます（例: `pages/_user-self-edit-checks.js`）。名前は `'should ... when ...'` にします。

### テストインデックス

主なテストは [バックエンドテストインデックス](BACKEND_TEST_INDEX.md) と [フロントエンドテストインデックス](FRONTEND_TEST_INDEX.md) に載せます。全件を載せる必要はありません。載せたテストの名前やファイルが変わると、`docs-sync` の確認が知らせます。

---

## 関連ドキュメント

- [テスト設計](TEST_DESIGN.md)
- [バックエンドテストインデックス](BACKEND_TEST_INDEX.md)
- [フロントエンドテストインデックス](FRONTEND_TEST_INDEX.md)
- [開発者ガイド](../../developer/ja/guides/DEVELOPER_GUIDE.md)
