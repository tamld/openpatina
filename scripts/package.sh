#!/bin/sh
# Builds recall for one system and packs it into dist/. The release and people use the same script.
# usage: scripts/package.sh <linux|windows|darwin> <amd64|arm64|all>     macOS: `all` is one file for both kinds of Mac
set -eu
cd "$(dirname "$0")/.."
os="${1:?usage: scripts/package.sh <linux|windows|darwin> <amd64|arm64|all>}"
arch="${2:?usage: scripts/package.sh <linux|windows|darwin> <amd64|arm64|all>}"
case "$os-$arch" in
    linux-amd64) targets=x86_64-unknown-linux-musl ;;
    linux-arm64) targets=aarch64-unknown-linux-musl ;;
    windows-amd64) targets=x86_64-pc-windows-msvc ;;
    windows-arm64) targets=aarch64-pc-windows-msvc ;;
    darwin-all) targets="aarch64-apple-darwin x86_64-apple-darwin" ;;
    *) echo "unknown system: $os $arch" >&2; exit 1 ;;
esac
# Do not put the home folder of the builder into the program.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
# On Windows the C runtime goes into the program, so that nothing has to be installed first.
[ "$os" != windows ] || export RUSTFLAGS="$RUSTFLAGS -C target-feature=+crt-static"
for target in $targets; do
    rustup target add "$target"
    cargo build --release --locked --bin recall --target "$target"
done
name="openpatina_$(scripts/version.sh)_${os}_$arch"
rm -rf "dist/$name"* && mkdir -p "dist/$name"
case "$os" in
    windows) cp "target/$targets/release/recall.exe" "dist/$name/" ;;
    linux) cp "target/$targets/release/recall" "dist/$name/" ;;
    darwin)
        lipo -create -output "dist/$name/recall" target/aarch64-apple-darwin/release/recall target/x86_64-apple-darwin/release/recall
        codesign --force --sign - "dist/$name/recall" # no Apple account, but Apple silicon refuses a file without any signature
        ;;
esac
cp README.md LICENSE CHANGELOG.md "dist/$name/"
python="$(command -v python3 || command -v python)"
# shellcheck disable=SC2086 # one word for each target
PYTHONIOENCODING=utf-8 "$python" scripts/licenses.py $targets > "dist/$name/LICENSES-OF-PARTS.txt"
cd "dist/$name"
if [ "$os" = windows ]; then
    powershell -NoProfile -Command "Compress-Archive -Path * -DestinationPath ../$name.zip"
else
    tar -czf "../$name.tar.gz" ./*
fi
cd .. && rm -rf "$name"
ls -l "$name"*
