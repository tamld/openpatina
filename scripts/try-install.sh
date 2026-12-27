#!/bin/sh
# Installs the one packed file in dist/ with the installer of this system, from a web server on this machine.
# The installer must refuse a wrong checksum, accept the right one, and leave a working program alone when it fails.
set -eu
cd "$(dirname "$0")/.."
work="$(mktemp -d)"
server=
trap '[ -z "$server" ] || kill "$server" 2>/dev/null || true; rm -rf "$work"' EXIT
mkdir "$work/web"
cp dist/openpatina_* "$work/web/"
file="$(cd "$work/web" && echo openpatina_*)"
python="$(command -v python3 || command -v python)"
port=8377
"$python" -m http.server "$port" --bind 127.0.0.1 --directory "$work/web" >/dev/null 2>&1 &
server=$!
RECALL_VERSION="v$(scripts/version.sh)" RECALL_URL="http://127.0.0.1:$port" RECALL_INSTALL_DIR="$work/bin"
export RECALL_VERSION RECALL_URL RECALL_INSTALL_DIR
install() {
    case "$file" in
        *.zip)
            RECALL_INSTALL_DIR="$(cygpath -w "$work/bin")" "$1" -NoProfile -ExecutionPolicy Bypass -File scripts/install.ps1 ;;
        *) "$1" scripts/install.sh ;;
    esac
}
case "$file" in *.zip) shells="powershell pwsh" ;; *) shells="sh bash" ;; esac
echo "0000000000000000000000000000000000000000000000000000000000000000  $file" >"$work/web/checksums.txt"
curl -fsS --retry 10 --retry-delay 1 --retry-connrefused "$RECALL_URL/checksums.txt" >/dev/null
for shell in $shells; do
    if install "$shell" >"$work/refused.txt" 2>&1; then echo "$shell installed a file with a wrong checksum" >&2; exit 1; fi
    grep -q "wrong checksum" "$work/refused.txt" || { cat "$work/refused.txt" >&2; exit 1; }
    [ ! -e "$work/bin" ] || { echo "$shell left something behind" >&2; exit 1; }
done
if command -v sha256sum >/dev/null; then sum=sha256sum; else sum="shasum -a 256"; fi
sums() { (cd "$work/web" && $sum "$file" | sed 's/ \*/  /' >checksums.txt); }
works() { "$work/bin/recall" --version | tr -d '\r' | grep -x "recall $(scripts/version.sh)"; }
sums
for shell in $shells; do # the second one updates what the first one installed
    install "$shell"
    works
done
# A file with the right checksum, but the program in it does not run.
mkdir "$work/broken" && echo "not a program" >"$work/broken/recall" && chmod 755 "$work/broken/recall"
case "$file" in
    *.zip)
        mv "$work/broken/recall" "$work/broken/recall.exe" && rm "$work/web/$file"
        RECALL_FROM="$(cygpath -w "$work/broken/recall.exe")" RECALL_ZIP="$(cygpath -w "$work/web/$file")" \
            powershell -NoProfile -Command 'Compress-Archive -Path $env:RECALL_FROM -DestinationPath $env:RECALL_ZIP' ;;
    *) tar -czf "$work/web/$file" -C "$work/broken" recall ;;
esac
sums
for shell in $shells; do
    if install "$shell" >/dev/null 2>&1; then echo "$shell installed a program that does not run" >&2; exit 1; fi
    works
done
