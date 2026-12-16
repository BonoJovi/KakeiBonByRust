#!/usr/bin/env bash
# Run `cargo tauri dev` with GTK_IM_MODULE=fcitx.
#
# On COSMIC (Epoch 1.x) + Fcitx5, GTK apps without GTK_IM_MODULE talk to
# Fcitx5 through Wayland text-input-v3 / input-method-v2. In that path,
# holding Shift and pressing Tab again after leaving a text field reaches
# the app without Shift, so Shift+Tab turns into Tab. Using the fcitx GTK
# IM module avoids that path. Remove this workaround once COSMIC fixes it.
#
# Usage: ./scripts/dev-fcitx.sh [extra args for cargo tauri dev]

set -euo pipefail
cd "$(dirname "$0")/.."

exec env GTK_IM_MODULE=fcitx cargo tauri dev "$@"
