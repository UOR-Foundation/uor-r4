#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
bash "$e/recount-wick.sh" "$r"
cd "$r/recount"
jq -s -f "$e/admissions.jq" content.json command.json other.json > admissions.json
jq -s --slurpfile conditions "$r/capture/conditions.json" -f "$e/paired-examples.jq" positional.json content.json command.json other.json > paired-examples.json
bash "$e/trajectory-wick.sh" "$r"
sha256sum admissions.json paired-examples.json trajectory.sha256 trajectory-differences.txt > secondary.sha256
