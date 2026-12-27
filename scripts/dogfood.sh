#!/bin/sh
# This project keeps its own decisions with recall. A stranger who clones it must be able to use them.
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --bin recall
RECALL_HOME="$(mktemp -d)" && export RECALL_HOME
trap 'rm -rf "$RECALL_HOME"' EXIT
recall=target/debug/recall
files="$(find docs/decisions -name 'D-*.md' | wc -l | tr -d ' ')"
say() { echo "dogfood: $*" >&2; exit 1; }
$recall guide | grep -q "$files decision files" || say "guide does not mention the $files files"
$recall import docs/decisions --project openpatina 2>&1 | tee "$RECALL_HOME/out.txt"
grep -q "^changed $files " "$RECALL_HOME/out.txt" || say "not all of the $files files were imported"
if grep -q "not valid" "$RECALL_HOME/out.txt"; then say "a file has a broken header"; fi
$recall ask "name of the project" | grep "D-20261227-name-the-project-openpatina" || say "ask does not find the decision about the name"
