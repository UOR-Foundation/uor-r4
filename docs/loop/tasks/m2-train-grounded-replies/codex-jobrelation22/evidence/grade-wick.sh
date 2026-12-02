#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c="$r/capture"
mkdir "$a"
cd "$r/results"
sha256sum -c inputs.sha256 raw.sha256 > "$a/verified"
arms=(handoff-key relation-veto relation-source relation-wrong)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile gold "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" \
    "$arm.json" > "$a/$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" "${arms[@]/%/.json}" > paired.json
jq -ef "$e/outcomes.jq" paired.json > outcomes.json
jq -ef "$e/phase.jq" paired.json > phase.json
jq -cf "$e/rows.jq" paired.json > rows.jsonl
jq -ef "$e/examples.jq" paired.json > examples.json
sha256sum rows.jsonl outcomes.json phase.json examples.json > grade.sha256
for arm in "${arms[@]}"; do
 jq -ef "$e/transition.jq" --slurpfile refs "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" \
  "$r/results/$arm.json" > "transition-$arm.json"
 sha256sum "transition-$arm.json" >> grade.sha256
done
for arm in relation-veto relation-source relation-wrong; do
 jq -ef "$e/parity.jq" --slurpfile base "$r/results/handoff-key.json" --slurpfile refs "$c/reference-final.json" \
   "$r/results/$arm.json" > "parity-$arm.json"
 sha256sum "parity-$arm.json" >> grade.sha256
done
for arm in relation-veto relation-source relation-wrong; do
 jq -ef "$e/evidence.jq" --slurpfile relation "$c/relation-spans.json" --slurpfile spans "$c/source-spans.json" "$r/results/$arm.json" > "evidence-$arm.json"
 sha256sum "evidence-$arm.json" >> grade.sha256
done
for arm in "${arms[@]}"; do
 jq -ef "$e/boundary.jq" --slurpfile refs "$c/reference-final.json" "$r/results/$arm.json" > "boundary-$arm.json"
 sha256sum "boundary-$arm.json" >> grade.sha256
done
for arm in "${arms[@]}"; do
 jq -ef "$e/retry.jq" "$r/results/$arm.json" > "retry-$arm.json"
 sha256sum "retry-$arm.json" >> grade.sha256
done
