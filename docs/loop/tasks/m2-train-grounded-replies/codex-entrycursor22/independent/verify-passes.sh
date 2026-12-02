#!/usr/bin/env bash
set -euo pipefail

capture=$(realpath "${1:?sealed capture directory}")
raw=$(realpath "${2:?raw output directory}")
prior=$(realpath "${3:?frozen output directory}")
prior_arm=${4:?frozen output prefix}
out=$(realpath -m "${5:?unused output directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
cd "$out"
for state in nothing home; do
  jq -cS '.[]' "$prior/$prior_arm-$state.json" | sha256sum | cut -d' ' -f1 > "$state-prior.canonical"
  jq -cS '.[]' "$raw/baseline-$state.json" | sha256sum | cut -d' ' -f1 > "$state-baseline.canonical"
  cmp "$state-prior.canonical" "$state-baseline.canonical"
  for arm in baseline direct; do
    input="$raw/$arm-$state.json"
    test ! -s "$raw/$arm-$state.stderr"
    jq -cSe --arg arm "$arm" --arg state "$state" \
      --slurpfile packet "$capture/home-writer-input.json" \
      --slurpfile gold "$capture/reference-final.json" \
      --slurpfile spans "$capture/terminal-role-spans.json" \
      -f "$recipes/readback.jq" "$input" > "$arm-$state.scores.jsonl"
    jq -cSe -f "$recipes/native.jq" "$input" | gzip -n > "$arm-$state.native.jsonl.gz"
  done
  jq -ne --slurpfile baseline <(gzip -dc "baseline-$state.native.jsonl.gz") \
    --slurpfile direct <(gzip -dc "direct-$state.native.jsonl.gz") \
    -f "$recipes/native-pairs.jq" > "$state-native-pairs.json"
done
jq -se -f "$recipes/counts.jq" {baseline,direct}-{nothing,home}.scores.jsonl > counts.json
sha256sum "$recipes/"{readback.jq,native.jq,native-pairs.jq,counts.jq,verify-passes.sh} \
  ./*.canonical ./*.json ./*.jsonl ./*.jsonl.gz > AUDIT.sha256
sha256sum -c AUDIT.sha256
