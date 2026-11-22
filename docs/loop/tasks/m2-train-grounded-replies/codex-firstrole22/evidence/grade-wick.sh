#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c=$(realpath "${2:-$r/capture}")
mkdir "$a"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$a/verified"
arms=(source-finish first-neutral first-role first-inverted first-job first-home first-stored)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile gold "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" \
   "$arm.json" > "$a/$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" "${arms[@]/%/.json}" > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -c '.[]|.arms|=with_entries(.value|=map(del(.receipt,.steps,.reply,.first.actual_read,.second.actual_read)))' paired.json > rows.jsonl
sha256sum rows.jsonl outcomes.json > grade.sha256
for readback in lookup examples; do
 jq -ef "$e/$readback.jq" paired.json > "$readback.json"
 sha256sum "$readback.json" >> grade.sha256
done
jq -ef "$e/signals.jq" --slurpfile ann "$c/order-annotations.json" paired.json > signals.json
sha256sum signals.json >> grade.sha256
jq -ef "$e/stored.jq" paired.json > stored.json
sha256sum stored.json >> grade.sha256
jq -ef "$e/entry.jq" paired.json > entry.json
sha256sum entry.json >> grade.sha256
jq -ef "$e/controls.jq" paired.json > controls.json
sha256sum controls.json >> grade.sha256
