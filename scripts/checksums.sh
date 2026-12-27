#!/bin/sh
# Refuses a release in which a file is missing or too many, then writes dist/checksums.txt.
set -eu
cd "$(dirname "$0")/.."
v="$(scripts/version.sh)"
want="agent-recall_$v.spdx.json
agent-recall_${v}_darwin_all.tar.gz
agent-recall_${v}_linux_amd64.tar.gz
agent-recall_${v}_linux_arm64.tar.gz
agent-recall_${v}_windows_amd64.zip
agent-recall_${v}_windows_arm64.zip"
cd dist
rm -f checksums.txt
have="$(find . -type f | sed 's,^\./,,' | LC_ALL=C sort)"
[ "$have" = "$(echo "$want" | LC_ALL=C sort)" ] || { printf 'expected:\n%s\nfound:\n%s\n' "$want" "$have" >&2; exit 1; }
sha256sum ./* | sed 's, \./, ,' > checksums.txt
sha256sum -c checksums.txt
