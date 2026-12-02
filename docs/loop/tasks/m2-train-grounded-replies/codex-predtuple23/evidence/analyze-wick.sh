#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1"); e=$(cd "$(dirname "$0")" && pwd)
bash "$e/recount-wick.sh" "$r"
cd "$r/recount"
jq -s -f "$e/witness.jq" baseline.json native.json eq1.json eq2.json eq3.json ge1.json ge2.json ge3.json > witness.json
jq -s -f "$e/paired.jq" baseline.json native.json eq1.json eq2.json eq3.json ge1.json ge2.json ge3.json > paired.json
jq --slurpfile conditions "$r/capture/conditions.json" -f "$e/wording.jq" witness.json > wording.json
bash "$e/trajectory-wick.sh" "$r"
sha256sum witness.json paired.json wording.json trajectory.json > secondary.sha256
