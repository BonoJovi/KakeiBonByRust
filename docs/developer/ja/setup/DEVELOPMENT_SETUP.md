# 開発環境セットアップガイド

**最終更新**: 2026-12-31 JST

KakeiBon の開発に参加するための環境の作り方です。

---

## 目次

1. [前提条件](#前提条件)
2. [必要なツールのインストール](#必要なツールのインストール)
3. [プロジェクトのクローン](#プロジェクトのクローン)
4. [依存関係のインストール](#依存関係のインストール)
5. [データベース](#データベース)
6. [ビルドと実行](#ビルドと実行)
7. [テストの実行](#テストの実行)
8. [トラブルシューティング](#トラブルシューティング)

---

## 前提条件

- **OS**: Linux、Windows（動作確認済み）、macOS（未確認）
- **ディスク容量**: ビルド成果物を含めて数GB
- **メモリ**: 8GB以上を推奨（初回のビルドで多く使う）

---

## 必要なツールのインストール

### 1. Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustc --version
```

必要なバージョンは `Cargo.toml` の `rust-version` にあります。古ければ `rustup update` で上げます。

### 2. Tauri CLI

```bash
cargo install tauri-cli --version "^2"
```

### 3. Node.js

画面のテスト（Jest）に使います。対応するバージョンは `package.json` の `engines` にあります。nvm で入れるのが手軽です。

```bash
nvm install --lts
node --version
```

### 4. システムのライブラリ

Tauri v2 が必要とするものです。最新の一覧は [Tauri の Prerequisites](https://v2.tauri.app/start/prerequisites/) にあります。

#### Linux (Debian/Ubuntu)

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

#### Linux (Fedora)

```bash
sudo dnf install webkit2gtk4.1-devel \
  openssl-devel \
  curl \
  wget \
  file \
  libappindicator-gtk3-devel \
  librsvg2-devel \
  libxdo-devel
sudo dnf group install "c-development"
```

#### Linux (Arch)

```bash
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
  appmenu-gtk-module libappindicator-gtk3 librsvg xdotool
```

#### Windows

- Visual Studio の C++ ビルドツール
- WebView2 ランタイム（Windows 10/11 には通常入っている）

---

## プロジェクトのクローン

```bash
git clone https://github.com/BonoJovi/KakeiBonByRust.git
cd KakeiBonByRust
git switch dev
```

作業はすべて `dev` ブランチで行います。

---

## 依存関係のインストール

```bash
cargo fetch                          # Rust のクレート
cd tests/frontend && npm install     # Jest
```

---

## データベース

準備は要りません。アプリが起動時に `~/.kakeibon/KakeiBonCommon.sqlite3`（ユーザー・鍵・文言）を作り、ユーザーの登録時に `~/.kakeibon/users/<USER_ID>.sqlite3`（そのユーザーの家計簿、SQLCipher で暗号化）を作ります。共通ファイルの中身は次のように見られます。ユーザーごとのファイルは鍵がないと開けません。

```bash
sqlite3 ~/.kakeibon/KakeiBonCommon.sqlite3 ".tables"
```

最初からやり直すときは、アプリを閉じてから `~/.kakeibon/` の `KakeiBonCommon.sqlite3`（`-wal`、`-shm` も）と `users` フォルダを一緒に別の場所へ移します。テストは一時的なDBを使うので、このファイルには触れません。

---

## ビルドと実行

```bash
cargo tauri dev      # 開発用に起動
cargo tauri build    # リリースビルド。成果物は target/release/bundle/ の下
```

画面の変更を確かめるときは、アプリを再起動します。

---

## テストの実行

```bash
./scripts/run-all-tests.sh          # Rust と Jest の両方
cargo test                          # Rust だけ
cd tests/frontend && npm test       # Jest だけ
```

詳しくは [テスト概要](../../../testing/ja/TEST_OVERVIEW.md) を見てください。

---

## トラブルシューティング

### `webkit2gtk-4.1` が見つからない

Tauri v2 は WebKitGTK 4.1 を使います。4.0 の開発パッケージでは足りないので、上の手順で 4.1 を入れます。

### COSMIC と fcitx5 の環境で Shift+Tab が Tab になる

`scripts/dev-fcitx.sh` で起動すると、`GTK_IM_MODULE=fcitx` を付けて `cargo tauri dev` を実行し、この問題を避けられます。

### テストが失敗する

まず失敗したテストだけを実行し直します（`cargo test <テスト名>`、`npm test -- <ファイル名>`）。Jest は `npx jest` ではなく `npm test` で実行します。

---

## 次のステップ

- [開発者ガイド](../guides/DEVELOPER_GUIDE.md)
- [アーキテクチャ設計](../design/ARCHITECTURE.md)
- [APIリファレンス](../api/API_COMMON.md)

---

## サポート

- [GitHub Issues](https://github.com/BonoJovi/KakeiBonByRust/issues)
- [Discussions](https://github.com/BonoJovi/KakeiBonByRust/discussions)
