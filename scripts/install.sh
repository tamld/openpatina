#!/bin/sh
# Builds recall and copies it to ~/.local/bin, or to the folder given as the first argument.
set -eu
cd "$(dirname "$0")/.."
target="${1:-$HOME/.local/bin}"
command -v cargo >/dev/null || { echo "cargo not found; install Rust first: https://rustup.rs" >&2; exit 1; }
cargo build --release --locked --bin recall
mkdir -p "$target"
# A new file, not an overwrite: running sessions keep the old program.
cp target/release/recall "$target/.recall.new"
mv -f "$target/.recall.new" "$target/recall"
"$target/recall" --version
case ":$PATH:" in *":$target:"*) ;; *) echo "note: $target is not in PATH" ;; esac
