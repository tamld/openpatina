#!/bin/bash
# Does `decide` notice an older decision on the same subject? Pairs that were not used to write the rule.
# usage: evals/same-subject.sh target/release/recall
R=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
cd "$(mktemp -d)" || exit 1 # inside a project the decisions would be written into its files
same=0; ns=0; alarm=0; no=0
t(){ h=$(mktemp -d); mk(){ printf '{"title":"%s","choice":"c","reason":"r","trade_off":"t","applies_when":["w"],"rejected":[{"option":"%s","why_not":"n"}],"evidence":["e"],"decided_by":"agent"}' "$1" "$2"; }
 mk "$1" "$2" | $R --home $h/d decide >/dev/null 2>&1; mk "$3" "$4" | $R --home $h/d decide >/dev/null 2>&1; r=$?; rm -rf $h; return $r; }
S(){ ns=$((ns+1)); if t "$@"; then echo "MISSED: $1 / $3"; else same=$((same+1)); fi; }
N(){ no=$((no+1)); if t "$@"; then :; else alarm=$((alarm+1)); echo "ALARM: $1 / $3"; fi; }
S "Serve images from the CDN" "local disk" "Serve images from local disk" "CDN"
S "Require review for every merge" "no review" "Skip review for small merges" "review everything"
S "Pin the base image to a digest" "latest tag" "Follow the latest base image tag" "pinning"
S "Send alerts to email" "chat" "Send alerts to the chat room" "email"
S "Give the agent write access" "read only" "Limit the agent to read access" "write access"
S "Deploy every Friday" "daily" "Release each commit at once" "weekly deploy"
S "Encrypt the disk" "no encryption" "Leave disk encryption off" "encryption"
S "Tabs for indentation" "spaces" "Indent with spaces" "tabs"
S "Expose the panel through a tunnel" "reverse proxy" "Put the panel behind the reverse proxy" "tunnel"
S "Cache answers in memory" "Redis" "Cache answers in Redis" "memory"
N "Serve images from the CDN" "local disk" "Resize images on upload" "on request"
N "Require review for every merge" "no review" "Require tests for every module" "none"
N "Pin the base image to a digest" "latest tag" "Build images on the server" "CI"
N "Send alerts to email" "chat" "Send invoices by post" "email"
N "Give the agent write access" "read only" "Name agents after birds" "numbers"
N "Encrypt the disk" "no encryption" "Replace the disk every four years" "on failure"
N "Tabs for indentation" "spaces" "Snake case for names" "camel case"
N "Expose the panel through a tunnel" "reverse proxy" "Show the panel in dark mode" "light"
N "Cache answers in memory" "Redis" "Log answers to a file" "database"
N "Deploy every Friday" "daily" "Rotate keys every quarter" "yearly"
echo "found $same of $ns, false alarms $alarm of $no"
