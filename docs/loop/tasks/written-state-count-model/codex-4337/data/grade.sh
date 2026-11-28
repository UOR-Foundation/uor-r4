#!/usr/bin/env bash
set -euo pipefail
umask 077
gold=$(realpath "${1:?gold JSONL}")
truth=$(realpath "${2:?independent truth JSONL}")
records=$(realpath "${3:?ordinary client JSONL}")
arm=${4:?arm}
out=${5:?new output directory}
visible=${6:-/dev/null}
here=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
jq -es 'all(.[];(.grade|IN("visible_abstention","false_factual_claim","no_decipherable_claim","empty_reply")) and (.reason|type=="string" and length>0)) and (map(.case_id)| length == (unique|length))' "$visible" > /dev/null
jq -esc --arg arm "$arm" --slurpfile gold "$gold" --slurpfile truth "$truth" --slurpfile visible "$visible" -f "$here/client-grade.jq" "$records" > "$out/grade.json"
jq 'del(.rows,.matched_pairs)' "$out/grade.json" > "$out/summary.json"
sha256sum "$gold" "$truth" "$records" "$here/client-grade.jq" "$here/grade.sh" "$visible" > "$out/INPUTS.sha256"
(cd "$out" && sha256sum grade.json summary.json INPUTS.sha256 > OUTPUTS.sha256 && sha256sum --check --strict OUTPUTS.sha256)
