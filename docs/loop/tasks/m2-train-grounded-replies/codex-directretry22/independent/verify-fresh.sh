#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?sealed Wick run directory}")
fit=$(realpath "${2:?FIT checksum manifest}")
audit=$(dirname "$fit")
recipes=$(cd "$(dirname "$0")" && pwd)
capture="$run/capture"
results="$run/results"
out="$audit/independent/fresh"

mkdir "$out"
(cd "$audit" && sha256sum -c "$(basename "$fit")" dispatch-inputs.sha256) > "$out/fit.check"
cd "$results"
sha256sum -c inputs.sha256 raw.sha256 > "$out/results.check"
cmp "$audit/dispatch-inputs.sha256" <(head -4 inputs.sha256)
test "$(wc -l < inputs.sha256)" -eq 5
test "$(wc -l < raw.sha256)" -eq 10
fit_time=$(cat "$audit/FIT.utc")
for state in nothing home; do
  cmp "prior-$state.json" "baseline-$state.json"
done
for arm in prior baseline form advance both; do
  for state in nothing home; do
    name="$arm-$state"
    test ! -s "$name.stderr"
    start=$(cat "$name.start.utc")
    finish=$(cat "$name.end.utc")
    [[ ${fit_time%Z} < "$start" && $start < $finish ]]
    if [[ $arm != prior ]]; then
      jq -ce --arg arm "$arm" --arg state "$state" \
        --slurpfile packet "$capture/home-writer-input.json" \
        --slurpfile gold "$capture/reference-final.json" \
        --slurpfile spans "$capture/terminal-role-spans.json" \
        --slurpfile prior "prior-$state.json" \
        -f "$recipes/readback.jq" "$name.json" > "$out/$name.jsonl"
    fi
  done
done
cd "$out"
jq -se -f "$recipes/counts.jq" ./*.jsonl > counts.json
sha256sum "$results"/{inputs,raw}.sha256 "$fit" ./*.check ./*.jsonl counts.json > FRESH.sha256
sha256sum -c FRESH.sha256
