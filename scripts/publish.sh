#!/bin/sh
# Publishes dist/ as a release. Can run again after a failure; never changes what is published already.
# usage: scripts/publish.sh <tag>
set -eu
cd "$(dirname "$0")/.."
tag="${1:?usage: scripts/publish.sh <tag>}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
draft="$(gh release list --limit 100 --json tagName,isDraft --jq ".[] | select(.tagName == \"$tag\") | .isDraft")"
case "$draft" in
    "") ;;
    true) echo "a draft of an earlier try exists, starting again" && gh release delete "$tag" --yes ;;
    *) echo "$tag is published already; make a new version" >&2; exit 1 ;;
esac
scripts/release-notes.sh >"$work/notes.md"
gh release create "$tag" --draft --verify-tag --title "$tag" --notes-file "$work/notes.md" dist/*
# What people will get, not what was sent.
gh release download "$tag" --dir "$work/files"
diff -r dist "$work/files"
gh release edit "$tag" --draft=false --latest
