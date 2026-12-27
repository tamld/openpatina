#!/bin/sh
# Refuses a release in which a file is missing or too many, then writes dist/checksums.txt.
set -eu
cd "$(dirname "$0")/.."
v="$(scripts/version.sh)"
want="openpatina_$v.spdx.json
openpatina_${v}_darwin_all.tar.gz
openpatina_${v}_linux_amd64.tar.gz
openpatina_${v}_linux_arm64.tar.gz
openpatina_${v}_windows_amd64.zip
openpatina_${v}_windows_arm64.zip"
cd dist
rm -f checksums.txt
have="$(find . -type f | sed 's,^\./,,' | LC_ALL=C sort)"
[ "$have" = "$(echo "$want" | LC_ALL=C sort)" ] || { printf 'expected:\n%s\nfound:\n%s\n' "$want" "$have" >&2; exit 1; }
# The names are the ones from above, so the list cannot contain the file it is written to.
echo "$want" | while read -r file; do sha256sum "$file"; done > checksums.txt
sha256sum -c checksums.txt
