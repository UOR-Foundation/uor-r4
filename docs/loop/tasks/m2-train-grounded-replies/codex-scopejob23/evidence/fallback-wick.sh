#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
mkdir "$r/grade-supplement"
cd "$r/grade-supplement"
for mode in pending-reader pending-scope pending-job-ref pending-scope-job; do
 jq -esf "$e/fallback.jq" "$r/grade"/prefix-{slot-bind,pending-reader,"$mode",pending-force-true,pending-force-false}.json > "$mode-fallback.json"
done
sha256sum *.json > supplement.sha256
