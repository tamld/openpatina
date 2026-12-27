#!/bin/sh
# Puts the programs that CI needs into its path (Linux x86-64). usage: scripts/tool.sh <name> ...
# All versions in one place, each with its checksum. Dependabot does not see these: look here before a release.
set -eu
for tool in "$@"; do
    case "$tool" in
        actionlint)
            url=https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_linux_amd64.tar.gz
            sum=8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8 ;;
        cargo-deny)
            url=https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-x86_64-unknown-linux-musl.tar.gz
            sum=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c ;;
        gitleaks)
            url=https://github.com/gitleaks/gitleaks/releases/download/v8.30.1/gitleaks_8.30.1_linux_x64.tar.gz
            sum=551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb ;;
        syft)
            url=https://github.com/anchore/syft/releases/download/v1.57.2/syft_1.57.2_linux_amd64.tar.gz
            sum=ad92bd3ec1b94a3df01d4d0aec199afa9c42b72e86da436ff5f837914d32706b ;;
        *) echo "unknown tool: $tool" >&2; exit 1 ;;
    esac
    dir="${RUNNER_TEMP:?only for CI}/$tool" && mkdir -p "$dir/bin"
    curl -fsSL --retry 3 -o "$dir/file.tgz" "$url"
    echo "$sum  $dir/file.tgz" | sha256sum -c -
    tar -xzf "$dir/file.tgz" -C "$dir"
    find "$dir" -type f -name "$tool" -exec install -m 755 {} "$dir/bin/$tool" \;
    echo "$dir/bin" >>"${GITHUB_PATH:?only for CI}"
done
