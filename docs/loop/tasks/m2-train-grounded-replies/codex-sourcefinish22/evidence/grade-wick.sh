#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
mkdir "$a"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$a/verified"
arms=(bound-negator resolve-source defer-finish source-finish wrong-address early-finish)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile gold "$r/capture-combined/reference-final.json" \
   --slurpfile spans "$r/capture-combined/source-spans.json" "$arm.json" > "$a/$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" "${arms[@]/%/.json}" > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -c '.[]|.arms|=with_entries(.value|=map(del(.release,.source_trace,.finish,.reply)))' paired.json > rows.jsonl
sha256sum rows.jsonl outcomes.json > grade.sha256
jq -ef "$e/trace.jq" paired.json > trace.json
sha256sum trace.json >> grade.sha256
jq -ef "$e/examples.jq" paired.json > examples.json
sha256sum examples.json >> grade.sha256
