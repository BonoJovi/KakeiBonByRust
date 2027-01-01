# インストールガイド

**バージョン**: 1.0.1  
**最終更新**: 2026-12-16 JST

---

## 目次

- [システム要件](#システム要件)
- [Linux へのインストール](#linux-へのインストール)
- [Windows へのインストール](#windows-へのインストール)
- [macOS へのインストール](#macos-へのインストール)
- [ソースからのビルド](#ソースからのビルド)
- [初回起動](#初回起動)
- [トラブルシューティング](#トラブルシューティング)

---

## システム要件

### 最小要件
- **OS**: Linux (Ubuntu 20.04+, Debian 11+), Windows 10+, macOS 10.15+
- **RAM**: 512MB
- **ディスク容量**: 100MB
- **ディスプレイ**: 1024x768 以上

### 推奨
- **RAM**: 1GB 以上
- **ディスプレイ**: 1920x1080 以上

---

## Linux へのインストール

### 方法1: ビルド済みパッケージを使用（推奨）

[Releases ページ](https://github.com/BonoJovi/KakeiBonByRust/releases/latest)から、次のどれかをダウンロードします。

- **Debian / Ubuntu**: `KakeiBon_x.y.z_amd64.deb`
  ```bash
  sudo apt install ./KakeiBon_x.y.z_amd64.deb
  ```
- **Fedora / RHEL**: `KakeiBon-x.y.z-1.x86_64.rpm`
  ```bash
  sudo dnf install ./KakeiBon-x.y.z-1.x86_64.rpm
  ```
- **その他のディストリビューション**: `KakeiBon_x.y.z_amd64.AppImage`
  ```bash
  chmod +x KakeiBon_x.y.z_amd64.AppImage
  ./KakeiBon_x.y.z_amd64.AppImage
  ```

### 方法2: ソースからビルド

#### 前提条件

KakeiBon は Tauri v2 を使用しており、以下のシステム依存関係が必要です：

```bash
# Ubuntu/Debian
sudo apt update
sudo apt install -y \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev

# Fedora/RHEL
sudo dnf install \
  webkit2gtk4.1-devel \
  openssl-devel \
  curl \
  wget \
  file \
  libappindicator-gtk3-devel \
  librsvg2-devel

# Arch Linux
sudo pacman -S \
  webkit2gtk \
  base-devel \
  curl \
  wget \
  file \
  openssl \
  appmenu-gtk-module \
  gtk3 \
  libappindicator-gtk3 \
  librsvg \
  libvips
```

**重要な注意事項:**
- パッケージ名はディストリビューションによって異なる場合があります
- ビルド時に依存関係エラーが発生した場合は、[GitHub Issues](https://github.com/BonoJovi/KakeiBonByRust/issues) で報告してください

#### Rust のインストール

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

#### KakeiBon のビルド

```bash
# リポジトリのクローン
git clone https://github.com/BonoJovi/KakeiBonByRust.git
cd KakeiBonByRust

# 最新のリリース版をチェックアウト（既定のブランチは dev）
git checkout main

# ビルド
cargo tauri build

# ビルドされたバイナリの場所
# ./target/release/bundle/
```

#### バイナリのインストール

```bash
# ローカル bin にコピー（例）
sudo cp target/release/kakeibon /usr/local/bin/

# または .deb パッケージをインストール（利用可能な場合）
sudo dpkg -i target/release/bundle/deb/kakeibon_1.0.1_amd64.deb
```

---

## Windows へのインストール

### 方法1: インストーラを使用（推奨）

1. [Releases ページ](https://github.com/BonoJovi/KakeiBonByRust/releases/latest)から `KakeiBon_x.y.z_x64-setup.exe`（または `KakeiBon_x.y.z_x64_en-US.msi`）をダウンロードします。ダウンロードは必ずこのページから行ってください。
2. ダウンロードしたファイルを実行します。
3. 「WindowsによってPCが保護されました」（SmartScreen）と表示されたら、「詳細情報」をクリックし、続けて「実行」をクリックします。

インストーラにコード署名がないため、Windows がこの警告を出します。ファイルに問題が見つかったという意味ではありません。

### 方法2: ソースからビルド

#### 前提条件

1. **Rust のインストール**: [rustup.rs](https://rustup.rs/) からダウンロード
2. **ビルドツールのインストール**: Visual Studio Build Tools または Visual Studio Community
3. **WebView2 のインストール**: Windows 11 では通常プリインストール済み（必要に応じて [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) からダウンロード）

#### ビルド

```powershell
# リポジトリのクローン
git clone https://github.com/BonoJovi/KakeiBonByRust.git
cd KakeiBonByRust

# 最新のリリース版をチェックアウト（既定のブランチは dev）
git checkout main

# ビルド
cargo tauri build

# ビルドされたバイナリの場所
# .\target\release\
```

問題が発生した場合は [GitHub Issues](https://github.com/BonoJovi/KakeiBonByRust/issues) で報告してください。

---

## macOS へのインストール

### 方法1: DMG を使用（推奨）

1. [Releases ページ](https://github.com/BonoJovi/KakeiBonByRust/releases/latest)から DMG をダウンロードします。Apple シリコン（M1 以降）は `KakeiBon_x.y.z_aarch64.dmg`、Intel の Mac は `KakeiBon_x.y.z_x64.dmg` です。
2. DMG を開き、**KakeiBon** を「アプリケーション」フォルダにドラッグします。
3. KakeiBon を開きます。Apple の署名がないため、macOS が「開けません」と表示します。「システム設定」→「プライバシーとセキュリティ」を開き、KakeiBon についての表示の横にある「このまま開く」をクリックして、確認します。

署名がないために出る警告で、アプリに問題が見つかったという意味ではありません。

### 方法2: ソースからビルド

#### 前提条件

1. **Xcode Command Line Tools のインストール**:
   ```bash
   xcode-select --install
   ```

2. **Rust のインストール**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

#### ビルド

```bash
# リポジトリのクローン
git clone https://github.com/BonoJovi/KakeiBonByRust.git
cd KakeiBonByRust

# 最新のリリース版をチェックアウト（既定のブランチは dev）
git checkout main

# ビルド
cargo tauri build

# ビルドされたバイナリの場所
# ./target/release/bundle/
```

**注意**: macOS のビルド手順は Tauri ドキュメントに基づいており、実環境での検証は行っていません。問題が発生した場合は [GitHub Issues](https://github.com/BonoJovi/KakeiBonByRust/issues) で報告してください。

---

## ソースからのビルド

詳細なビルド手順については、上記のプラットフォーム別セクションを参照してください。

### 開発ビルド

```bash
cargo tauri dev
```

### 本番ビルド

```bash
cargo tauri build
```

---

## 初回起動

### 1. 初期セットアップ

KakeiBon を初めて起動すると：

1. **管理者アカウント作成画面**が表示されます
2. 管理者ユーザー名を入力（3-20文字）
3. パスワードを入力（最低16文字）
4. 「管理者を作成」をクリック

### 2. データベースの場所

KakeiBon は以下のフォルダにデータを保存します：
- **Linux / macOS**: `$HOME/.kakeibon/`
- **Windows**: `%USERPROFILE%\.kakeibon\`

フォルダの中には、ログイン情報などの `KakeiBonCommon.sqlite3` と、ユーザーごとに暗号化した家計簿のデータ（`users/<ユーザーID>.sqlite3`）が入ります。バックアップはフォルダごと取ってください。

管理者を登録すると、**復旧コード**が一度だけ表示されます。管理者のパスワードを忘れたときに必要なので、書き留めて安全な場所に保管してください。

v2.10.0 以前から更新した場合は、最初に管理者でログインしてください（復旧コードはこのときに表示されます）。各ユーザーのデータは、本人が最初にログインしたときに新しいファイルへ移ります。

### 3. 次のステップ

ログイン後、以下のことができます：
- 一般ユーザーアカウントの作成（管理者のみ）
- カテゴリ階層の設定
- 口座の追加（銀行口座、現金、クレジットカード）
- 取引の記録開始

詳細な使い方については、[クイックスタートガイド](QUICK_START_GUIDE.md)を参照してください。

---

## トラブルシューティング

### 依存関係不足でビルドに失敗する

**Linux**: エラーメッセージで不足しているライブラリを確認し、パッケージマネージャーでインストールしてください。

例：
```bash
# "webkit2gtk" に関するエラーの場合
sudo apt install libwebkit2gtk-4.1-dev

# "libssl" に関するエラーの場合
sudo apt install libssl-dev
```

### データベースのアクセス権限エラー

`~/.kakeibon/` ディレクトリの権限を確認してください：

```bash
chmod 700 ~/.kakeibon/
chmod 600 ~/.kakeibon/*.sqlite3 ~/.kakeibon/users/*.sqlite3
```

### アプリケーションが起動しない

ログを確認してください：
```bash
# Linux
journalctl -xe
tail -f ~/.local/share/kakeibon/logs/*

# ターミナルから実行してコンソール出力を確認
./kakeibon
```

### その他の問題

[トラブルシューティングガイド](TROUBLESHOOTING.md) を参照するか、[GitHub Issues](https://github.com/BonoJovi/KakeiBonByRust/issues) で報告してください。

---

## 貢献

このガイドでカバーされていない問題に遭遇した場合：
1. 詳細を記載して [issue](https://github.com/BonoJovi/KakeiBonByRust/issues) を開いてください
2. OS、バージョン、エラーメッセージを明記してください
3. あなたのフィードバックがこのガイドの改善に役立ちます！

---

**次へ**: [クイックスタートガイド](QUICK_START_GUIDE.md)
