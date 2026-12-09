#!/usr/bin/env bash
set -euo pipefail
lyrics_source_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cargo build --release --locked --manifest-path "$lyrics_source_dir/Cargo.toml"
mkdir -p "$HOME/.local/bin"
install -m 755 "$lyrics_source_dir/target/release/lyrics" "$HOME/.local/bin/lyrics.new"
mv -f "$HOME/.local/bin/lyrics.new" "$HOME/.local/bin/lyrics"
