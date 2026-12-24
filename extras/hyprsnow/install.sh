#!/usr/bin/env bash
set -euo pipefail

# Official upstream, pinned to the revision installed with this rice (1.0.4).
export CARGO_TARGET_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/hyprsnow-build"
cargo install --locked --force --root "$HOME/.local" --bin hyprsnow \
    --git https://github.com/spinualexandru/hyprsnow.git \
    --rev da7ad53d3e8978087ade0ba3cb83e83d43cadb72
