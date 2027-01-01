# Development Setup Guide

**Last Updated**: 2026-12-31 JST

How to prepare an environment for KakeiBon development.

---

## Table of Contents

1. [Prerequisites](#prerequisites)
2. [Installing the tools](#installing-the-tools)
3. [Cloning the project](#cloning-the-project)
4. [Installing dependencies](#installing-dependencies)
5. [Database](#database)
6. [Build and run](#build-and-run)
7. [Running tests](#running-tests)
8. [Troubleshooting](#troubleshooting)

---

## Prerequisites

- **OS**: Linux, Windows (tested), macOS (untested)
- **Disk space**: a few GB including build output
- **Memory**: 8 GB or more recommended (the first build uses a lot)

---

## Installing the tools

### 1. Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustc --version
```

The required version is `rust-version` in `Cargo.toml`. Run `rustup update` if yours is older.

### 2. Tauri CLI

```bash
cargo install tauri-cli --version "^2"
```

### 3. Node.js

Used for the screen tests (Jest). The supported versions are in `engines` of `package.json`. nvm is the easiest way to install it.

```bash
nvm install --lts
node --version
```

### 4. System libraries

What Tauri v2 needs. The current list is in the Tauri [Prerequisites](https://v2.tauri.app/start/prerequisites/).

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

- Visual Studio C++ build tools
- WebView2 runtime (usually present on Windows 10/11)

---

## Cloning the project

```bash
git clone https://github.com/BonoJovi/KakeiBonByRust.git
cd KakeiBonByRust
git switch dev
```

All work happens on the `dev` branch.

---

## Installing dependencies

```bash
cargo fetch                          # Rust crates
cd tests/frontend && npm install     # Jest
```

---

## Database

Nothing to prepare. At startup the app creates `~/.kakeibon/KakeiBonCommon.sqlite3` (users, keys, texts), and registering a user creates `~/.kakeibon/users/<USER_ID>.sqlite3` (that user's budget, encrypted with SQLCipher). To look inside the common file (per-user files need their key):

```bash
sqlite3 ~/.kakeibon/KakeiBonCommon.sqlite3 ".tables"
```

To start over, close the app and move `KakeiBonCommon.sqlite3` (including `-wal` and `-shm`) and the `users` folder in `~/.kakeibon/` somewhere else together. Tests use temporary databases and never touch this file.

---

## Build and run

```bash
cargo tauri dev      # Run for development
cargo tauri build    # Release build, output under target/release/bundle/
```

Restart the app to see a screen change.

---

## Running tests

```bash
./scripts/run-all-tests.sh          # Rust and Jest
cargo test                          # Rust only
cd tests/frontend && npm test       # Jest only
```

See the [test overview](../../../testing/en/TEST_OVERVIEW.md) for details.

---

## Troubleshooting

### `webkit2gtk-4.1` is not found

Tauri v2 uses WebKitGTK 4.1. The 4.0 development package is not enough: install 4.1 as above.

### Shift+Tab turns into Tab on COSMIC with fcitx5

Start with `scripts/dev-fcitx.sh`. It runs `cargo tauri dev` with `GTK_IM_MODULE=fcitx`, which avoids the problem.

### Tests fail

Run only the failing tests again first (`cargo test <name>`, `npm test -- <file>`). Run Jest with `npm test`, not `npx jest`.

---

## Next steps

- [Developer guide](../guides/DEVELOPER_GUIDE.md)
- [Architecture design](../design/ARCHITECTURE_en.md)
- [API reference](../api/API_COMMON.md)

---

## Support

- [GitHub Issues](https://github.com/BonoJovi/KakeiBonByRust/issues)
- [Discussions](https://github.com/BonoJovi/KakeiBonByRust/discussions)
