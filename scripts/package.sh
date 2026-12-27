#!/bin/sh
# Builds recall for one target and packs it into dist/, with a checksum.
# CI and people use the same script: scripts/package.sh <target> <version>
set -eu
cd "$(dirname "$0")/.."
target="${1:?usage: scripts/package.sh <target> <version>}"
version="${2:?usage: scripts/package.sh <target> <version>}"
# Do not put the home folder of the builder into the program.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
cargo build --release --locked --bin recall --target "$target"
program=recall
case "$target" in *windows*) program=recall.exe ;; esac
name="recall-$version-$target"
rm -rf "dist/$name"
mkdir -p "dist/$name"
cp "target/$target/release/$program" README.md LICENSE CHANGELOG.md "dist/$name/"
cd dist
tar -czf "$name.tar.gz" "$name"
rm -rf "$name"
if command -v sha256sum >/dev/null; then sha256sum "$name.tar.gz"; else shasum -a 256 "$name.tar.gz"; fi > "$name.tar.gz.sha256"
cat "$name.tar.gz.sha256"
