#!/bin/sh
# Checks a published release: files complete, checksums, signature, built by this repository.
# usage: scripts/verify-release.sh [tag]     needs gh and cosign
set -eu
repo=tamld/openpatina
tag="${1:-}"
[ -n "$tag" ] || tag="$(gh release view --repo "$repo" --json tagName --jq .tagName)"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT
gh release download "$tag" --repo "$repo" --dir "$dir"
cd "$dir"
if command -v sha256sum >/dev/null; then sha256sum -c checksums.txt; else shasum -a 256 -c checksums.txt; fi
cosign verify-blob --bundle checksums.txt.sigstore.json \
    --certificate-identity "https://github.com/$repo/.github/workflows/release.yml@refs/tags/$tag" \
    --certificate-oidc-issuer https://token.actions.githubusercontent.com checksums.txt
for file in openpatina_*; do
    gh attestation verify "$file" --repo "$repo" --signer-workflow "$repo/.github/workflows/release.yml" --source-ref "refs/tags/$tag" >/dev/null
    echo "$file: built from $tag by $repo"
done
