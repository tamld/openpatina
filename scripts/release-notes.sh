#!/bin/sh
# Text of a release: which file to take, how to check it, and the entry of the changelog.
set -eu
cd "$(dirname "$0")/.."
v="$(scripts/version.sh)"
f="agent-recall_$v"
cat <<END
| System | File |
|---|---|
| macOS, Apple silicon and Intel | \`${f}_darwin_all.tar.gz\` |
| Linux x86-64, any distribution | \`${f}_linux_amd64.tar.gz\` |
| Linux ARM64, any distribution | \`${f}_linux_arm64.tar.gz\` |
| Windows x86-64 | \`${f}_windows_amd64.zip\` |
| Windows ARM64 | \`${f}_windows_arm64.zip\` |

Check a download: \`sha256sum --ignore-missing -c checksums.txt\` (macOS: \`shasum -a 256 --ignore-missing -c checksums.txt\`).
Check that it was built here: \`gh attestation verify <file> -R tamld/agent-recall\`.

END
awk -v v="$v" '/^## /{on = ($2 == v); next} on' CHANGELOG.md
