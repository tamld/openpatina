#!/bin/sh
# Decides what a change needs, for ci.yml. usage: git diff --name-only ... | scripts/scope.sh
# In doubt a file counts as code: a check too many costs minutes, one too few costs trust.
set -eu
code=false package=false any=false
while read -r file; do
    any=true
    case "$file" in
        assets/*) code=true ;;
        *.md | *.svg | LICENSE | openspec/* | .github/ISSUE_TEMPLATE/* | .github/CODEOWNERS) ;;
        Cargo.* | .github/workflows/build.yml | .github/workflows/release.yml | .github/workflows/verify.yml | scripts/*) code=true package=true ;;
        *) code=true ;;
    esac
done
"$any" || code=true package=true # no list at all: something went wrong before
echo "code=$code"
echo "package=$package"
