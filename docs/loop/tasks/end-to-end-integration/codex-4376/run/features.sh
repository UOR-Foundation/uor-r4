#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
cases=${1:?cases}
device=${2:?CUDA capture}
out=${3:?fresh feature output}
base=${4:?panel-specific id offset}
panel=${5:?panel name}
mkdir "$out"
jq -s --slurpfile cases "$cases/cases.jsonl" --argjson base "$base" --arg panel "$panel" -f "$here/features.jq" "$device" > "$out/features.json"
jq -r '.[]|[.id,.carry[]]|@tsv' "$out/features.json" > "$out/score.tsv"
if [[ "$panel" == natural ]]; then
    jq -r '.[]|select(.partition=="train")|[.id,(if .condition=="stop" then 0 else 1 end),.carry[]]|@tsv' "$out/features.json" > "$out/fit.tsv"
    jq -r '.[]|select(.partition=="train")|[.id,(if .condition=="stop" then 1 else 0 end),.carry[]]|@tsv' "$out/features.json" > "$out/exchanged.tsv"
    test -s "$out/fit.tsv"; test -s "$out/exchanged.tsv"
fi
(cd "$out" && sha256sum *.json *.tsv > members.sha256 && sha256sum --strict --status -c members.sha256)
