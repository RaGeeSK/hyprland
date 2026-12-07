#!/usr/bin/env bash
set -euo pipefail

SOURCE_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
BUILD_DIR="$HOME/.cache/teto-dots/quicksettings-target"
command -v cargo >/dev/null || { echo 'Install Rust/Cargo before building quicksettings.' >&2; exit 1; }
cargo build --release --locked --manifest-path "$SOURCE_DIR/Cargo.toml" --target-dir "$BUILD_DIR"
install -Dm755 "$BUILD_DIR/release/quicksettings" "$HOME/.local/bin/quicksettings"
install -Dm644 "$SOURCE_DIR/style.css" "$HOME/.config/quicksettings/style.css"
