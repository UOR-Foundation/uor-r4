#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
e=$(cd "$(dirname "$0")" && pwd)
a="$r/grade"
c="$r/capture"
mkdir "$a"
cd "$r/results"
sha256sum --strict --quiet -c inputs.sha256 raw.sha256
readers=(pending-reader pending-scope pending-job-ref pending-scope-job)
arms=("${readers[@]}" pending-force-true pending-force-false)
for arm in "${arms[@]}"; do
 jq -ecf "$e/score.jq" --slurpfile refs "$c/reference-final.json" --slurpfile spans "$c/source-spans.json" "$arm.json" > "$a/$arm.json"
done
for arm in "${arms[@]}" slot-bind; do
 jq -ecf "$e/prefix.jq" "$arm.json" > "$a/prefix-$arm.json"
done
cd "$a"
jq -escf "$e/join.jq" --slurpfile refs "$c/reference-final.json" "${arms[@]/%/.json}" > paired.json
for metric in outcomes effects; do jq -ef "$e/$metric.jq" paired.json > "$metric.json"; done
jq -ef "$e/cases.jq" --slurpfile manifest "$c/manifest.json" paired.json > cases.json
jq -esf "$e/parity.jq" prefix-slot-bind.json prefix-pending-force-true.json prefix-pending-force-false.json > controls-parity.json
for arm in "${readers[@]}"; do
 jq -esf "$e/reader-parity.jq" prefix-slot-bind.json "prefix-$arm.json" prefix-pending-force-true.json prefix-pending-force-false.json > "$arm-parity.json"
done
jq -c '.[]|{id,scope_wording,job_wording,factor_block,location,repeat_pair,owed,order,terminal_action,repeat_wording,results:(.arms|with_entries(.value|=map({bit:.pending.reader_inference.bit,exact,exact_physical,wrong,first_two,branch_ok,terminal})))}' paired.json > rows.jsonl
sha256sum outcomes.json effects.json cases.json *-parity.json rows.jsonl > grade.sha256
if test -e "$r/results/pending-scope-job.start.utc"; then
 jq -ef "$e/matching.jq" paired.json > matching.json
 sha256sum matching.json >> grade.sha256
fi
if test -e "$r/results/pending-scope-job.start.utc"; then
 pieces="$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json"
 for arm in "${readers[@]}"; do
  jq -ef "$e/spans.jq" --slurpfile annotations "$c/order-annotations.json" --slurpfile refs "$c/reference-final.json" --slurpfile pieces "$pieces" "$r/results/$arm.json" > "$arm-spans.json"
  sha256sum "$arm-spans.json" >> grade.sha256
 done
fi
if test -e "$r/results/pending-scope-job.start.utc"; then
 jq -ef "$e/capabilities.jq" paired.json > capabilities.json
 sha256sum capabilities.json >> grade.sha256
fi
