#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
out=$(realpath -m "$2")
capture=$(realpath "${3:-$run/capture}")
results=$(realpath "${4:-$run/results}")
recipes=$(cd "$(dirname "$0")" && pwd)
tok=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
bin="$run/independent/target/release"
mkdir "$out"
cd "$out"
"$bin/check-job-source" --entry "$tok" "$capture" "$capture/dispatch.json" 128 > job-source.json
"$bin/grade-release" --fourth-home "$tok" "$capture" "$results" grades.json
for arm in base entry eos both; do
  for state in nothing home; do
    p="$state-$arm"
    jq --arg policy "$p" --slurpfile grades grades.json --slurpfile jobs "$capture/source-spans.json" -f "$recipes/addresses.jq" "$results/$p.json" > "$p-rows.json"
    jq --arg arm "$arm" --slurpfile base "$results/$state-base.json" --slurpfile grades grades.json -f "$recipes/causality.jq" "$results/$p.json" > "$p-parity.json"
  done
  jq -ns --slurpfile stop "nothing-$arm-rows.json" --slurpfile more "home-$arm-rows.json" \
    '[$stop[0][]|select(.intent=="stop")]+[$more[0][]|select(.intent=="continue")]|sort_by(.id)' > "$arm-correct.json"
done
for report in outcomes ledger; do
  jq -n --slurpfile a base-correct.json --slurpfile b entry-correct.json --slurpfile c eos-correct.json --slurpfile d both-correct.json \
  '{base:$a[0],entry:$b[0],eos:$c[0],both:$d[0]}' | jq -f "$recipes/$report.jq" > "$report.json"
done
jq -f "$recipes/transitions.jq" ledger.json > transitions.json
sha256sum ./*.json > grade.sha256
