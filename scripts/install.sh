#!/bin/sh
# Installs recall on macOS and Linux from a release on GitHub. Refuses a file whose checksum is wrong.
#
#   curl -fsSL https://raw.githubusercontent.com/tamld/openpatina/main/scripts/install.sh | sh
#
# RECALL_VERSION      for example v0.2.1 [default: the latest]
# RECALL_INSTALL_DIR  [default: ~/.local/bin]
# RECALL_VERIFY=1     also check with cosign or gh that the file was built by this repository
# RECALL_URL          folder with the files of the release, for a mirror or a test
set -eu
repo=tamld/openpatina
stop() { echo "install: $*" >&2; exit 1; }

main() {
    command -v curl >/dev/null || stop "curl is needed"
    case "$(uname -s)" in
        Darwin) system=darwin_all ;;
        Linux)
            case "$(uname -m)" in
                x86_64 | amd64) system=linux_amd64 ;;
                aarch64 | arm64) system=linux_arm64 ;;
                *) stop "no ready-made file for $(uname -m); build it: scripts/install-from-source.sh" ;;
            esac ;;
        *) stop "no ready-made file for $(uname -s); on Windows use scripts/install.ps1" ;;
    esac
    version="${RECALL_VERSION:-}"
    if [ -z "$version" ]; then
        # The address that /latest leads to ends with the tag. This needs no API and no token.
        version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest")"
        version="${version##*/}"
    fi
    case "$version" in v[0-9]*) ;; *) stop "cannot find the latest version; set RECALL_VERSION=vX.Y.Z" ;; esac
    file="openpatina_${version#v}_$system.tar.gz"
    from="${RECALL_URL:-https://github.com/$repo/releases/download/$version}"
    to="${RECALL_INSTALL_DIR:-$HOME/.local/bin}"

    dir="$(mktemp -d)"
    trap 'rm -rf "$dir"' EXIT
    curl -fsSL -o "$dir/$file" "$from/$file" || stop "cannot load $from/$file"
    curl -fsSL -o "$dir/checksums.txt" "$from/checksums.txt" || stop "cannot load the checksums; nothing installed"
    (cd "$dir" && awk -v f="$file" '$2 == f' checksums.txt > wanted && [ -s wanted ]) || stop "$file is not in checksums.txt; nothing installed"
    if command -v sha256sum >/dev/null; then sum="sha256sum"; else sum="shasum -a 256"; fi
    (cd "$dir" && $sum -c wanted >/dev/null 2>&1) || stop "wrong checksum for $file; nothing installed"
    [ "${RECALL_VERIFY:-0}" != 1 ] || verify

    tar -xzf "$dir/$file" -C "$dir"
    [ -s "$dir/recall" ] || stop "no program in $file; nothing installed"
    "$dir/recall" --version >/dev/null || stop "the program does not run on this system; nothing installed"
    # A new file, not an overwrite: running sessions keep the old program.
    mkdir -p "$to" || stop "cannot create $to"
    if ! { cp "$dir/recall" "$to/.recall.new" && chmod 755 "$to/.recall.new" && mv -f "$to/.recall.new" "$to/recall"; }; then
        rm -f "$to/.recall.new"
        stop "cannot write to $to; nothing installed"
    fi
    echo "installed $("$to/recall" --version) in $to"
    case ":$PATH:" in *":$to:"*) ;; *) echo "note: $to is not in PATH" ;; esac
    echo "next: recall guide"
}

verify() {
    if command -v cosign >/dev/null; then
        curl -fsSL -o "$dir/bundle.json" "$from/checksums.txt.sigstore.json" || stop "no signature; nothing installed"
        cosign verify-blob --bundle "$dir/bundle.json" \
            --certificate-identity "https://github.com/$repo/.github/workflows/release.yml@refs/tags/$version" \
            --certificate-oidc-issuer https://token.actions.githubusercontent.com "$dir/checksums.txt" || stop "wrong signature; nothing installed"
    elif command -v gh >/dev/null; then
        gh attestation verify "$dir/$file" -R "$repo" || stop "origin not confirmed; nothing installed"
    else
        stop "RECALL_VERIFY=1 needs cosign or gh"
    fi
}

main # at the end, so that a half loaded script does nothing
