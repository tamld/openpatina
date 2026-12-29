#!/bin/sh
# All checks that need no build, the same here and in CI: scripts/check.sh
# On your machine a missing program is named and left out. In CI it is an error.
set -eu
cd "$(dirname "$0")/.."
failed=
run() { # run <program> <command ...>
    if ! command -v "$1" >/dev/null; then
        echo "-- $1 is not installed, left out"
        [ -z "${CI:-}" ] || failed="$failed $1"
        return
    fi
    shift
    echo "-- $*"
    "$@" || failed="$failed $1"
}
export OPENSPEC_TELEMETRY=0 DO_NOT_TRACK=1 npm_config_ignore_scripts=true
if command -v pnpm >/dev/null; then npx="pnpm dlx"; else npx="npx --yes"; fi
if command -v uvx >/dev/null; then zizmor="uvx zizmor@1.33.1"; else zizmor="pipx run zizmor==1.33.1"; fi

run python3 python3 scripts/test_names.py
run python3 python3 scripts/check.py
run shellcheck shellcheck -S warning scripts/*.sh evals/*.sh
run actionlint actionlint
# shellcheck disable=SC2086 # several words on purpose
run "${zizmor%% *}" $zizmor --offline --quiet --config .github/zizmor.yml .github
run gitleaks gitleaks git . --no-banner --redact
run cargo-deny cargo-deny --locked check bans licenses sources
# shellcheck disable=SC2086
run "${npx%% *}" $npx @fission-ai/openspec@2.4.2 validate --all --strict
[ -z "$failed" ] || { echo "failed:$failed" >&2; exit 1; }
echo "all checks passed"
