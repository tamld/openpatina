#!/bin/sh
# Many sessions at once, half of them killed. Fails if a record is lost or cannot be found.
# usage: scripts/load.sh <records> <sessions> <seconds>
set -eu
cd "$(dirname "$0")/.."
records="${1:?usage: scripts/load.sh <records> <sessions> <seconds>}"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT
cargo build --release --locked --example load
target/release/examples/load seed "$dir/data" "$records"
target/release/examples/load run "$dir/data" "$2" "$3" 10 20 kill | tee "$dir/out.txt"
grep -q "own_write_not_found_at_once=0 .* missing=0 not_searchable=0 behind=0" "$dir/out.txt"
