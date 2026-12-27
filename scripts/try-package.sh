#!/bin/sh
# Unpacks one file of a release and uses the program in it. usage: scripts/try-package.sh dist/<file>
set -eu
file="${1:?usage: scripts/try-package.sh <file>}"
want="recall $("$(dirname "$0")/version.sh")"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT
case "$file" in *.zip) # Git Bash on Windows has no unzip
        RECALL_ZIP="$(cygpath -w "$file")" RECALL_DIR="$(cygpath -w "$dir")" \
            powershell -NoProfile -Command 'Expand-Archive $env:RECALL_ZIP $env:RECALL_DIR -Force' ;; *) tar -xzf "$file" -C "$dir" ;; esac
[ "$("$dir/recall" --version | tr -d '\r')" = "$want" ] || { echo "not $want" >&2; exit 1; }
grep -q "Permission is hereby granted" "$dir/LICENSES-OF-PARTS.txt"
"$dir/recall" --home "$dir/data" add "packed file works"
"$dir/recall" --home "$dir/data" ask packed | grep "packed file works"
