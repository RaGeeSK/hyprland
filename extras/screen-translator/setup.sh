#!/usr/bin/env bash
set -euo pipefail
SOURCE_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/screen-translator"
export SCREEN_TRANSLATOR_DATA="$DATA_DIR"
BUILD_DIR="${CARGO_TARGET_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/screen-translator-target}"
for dep in uv cargo grim slurp hyprctl; do
    command -v "$dep" >/dev/null || { echo "Missing dependency: $dep" >&2; exit 1; }
done
mkdir -p "$DATA_DIR"
uv venv --python 3.11 --allow-existing "$DATA_DIR/venv"
uv pip sync --python "$DATA_DIR/venv/bin/python" "$SOURCE_DIR/requirements.txt"
"$DATA_DIR/venv/bin/python" "$SOURCE_DIR/prepare.py"
install -m644 "$SOURCE_DIR/worker.py" "$DATA_DIR/worker.py"
# Exercise the actual backend; this also catches incompatible binary wheels.
printf 'Hello world. This translator works offline.' | "$DATA_DIR/venv/bin/python" "$DATA_DIR/worker.py" --text --language en
cargo build --release --locked --manifest-path "$SOURCE_DIR/Cargo.toml" --target-dir "$BUILD_DIR"
install -Dm755 "$BUILD_DIR/release/screen-translator" "$HOME/.local/bin/screen-translator"
install -Dm644 "$SOURCE_DIR/style.css" "${XDG_CONFIG_HOME:-$HOME/.config}/screen-translator/style.css"
echo 'Ready: screen-translator (Super+Shift+T in teto-dots).'
