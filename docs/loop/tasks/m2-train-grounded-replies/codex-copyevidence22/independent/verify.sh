#!/usr/bin/env bash
set -euo pipefail

capture=$(realpath "${1:?capture directory}")
raw=$(realpath "${2:?sealed raw output directory}")
out=$(realpath -m "${3:?new independent output directory}")
prior=$(realpath "${4:-$raw}")
raw_manifest=${5:-raw.sha256}
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"

(
  cd "$out"
  (cd "$capture" && sha256sum -c CAPTURE.sha256 QUESTION.sha256) > capture.check
  (cd "$raw" && sha256sum -c "$raw_manifest") > raw.check
  if [[ $prior != "$raw" ]]; then
    (cd "$prior" && sha256sum -c raw.sha256) > prior.check
  fi
  modes=(prior baseline entry advance both wrong stale)
  for state in nothing home; do
    for mode in "${modes[@]}"; do
      raw_file="$raw/$mode-$state.json"
      if [[ $mode == prior && $prior != "$raw" ]]; then
        raw_file="$prior/authenticated-$state.json"
      fi
      jq -cSe --arg arm "$mode" --slurpfile wire "$capture/home-writer-input.json" \
        --slurpfile gold "$capture/reference-final.json" -f "$recipes/trace.jq" "$raw_file" |
        awk -v stem="$mode-$state" '
          /^{"tag":"score","value":/ {sub(/^{"tag":"score","value":/,"");sub(/}$/,"");print > (stem ".scores.jsonl"); next}
          /^{"tag":"first","value":/ {print | ("gzip -n > " stem ".native-first.jsonl.gz"); next}
          /^{"tag":"retry","value":/ {print | ("gzip -n > " stem ".native-retry.jsonl.gz"); next}
          /^{"tag":"prior","value":/ {print | ("gzip -n > " stem ".prior-readback.jsonl.gz"); next}
        '
      test -s "$mode-$state.scores.jsonl"
      gzip -t "$mode-$state.native-first.jsonl.gz"
      if [[ ! -e $mode-$state.native-retry.jsonl.gz ]]; then
        gzip -n < /dev/null > "$mode-$state.native-retry.jsonl.gz"
      fi
      gzip -t "$mode-$state.native-retry.jsonl.gz"
      if [[ $mode != prior ]]; then
        cmp "$mode-$state.native-first.jsonl.gz" "prior-$state.native-first.jsonl.gz"
        awk -F '"' 'FILENAME == ARGV[1] {expected[$10]=$0; next}
          {if (!($10 in expected) || expected[$10] != $0) exit 1}' \
          <(gzip -dc "prior-$state.native-retry.jsonl.gz") <(gzip -dc "$mode-$state.native-retry.jsonl.gz")
      fi
    done
    cmp "prior-$state.prior-readback.jsonl.gz" "baseline-$state.prior-readback.jsonl.gz"
    for mode in "${modes[@]:1}"; do
      jq -ne --arg arm "$mode" --slurpfile prior "prior-$state.scores.jsonl" \
        --slurpfile current "$mode-$state.scores.jsonl" -f "$recipes/evidence.jq" > "$mode-$state.controls.json"
    done
  done
  for mode in "${modes[@]}"; do
    jq -s '.' "$mode-nothing.scores.jsonl" > "$mode-nothing.scores.json"
    jq -s '.' "$mode-home.scores.jsonl" > "$mode-home.scores.json"
    jq -se -f "$recipes/counts.jq" "$mode-nothing.scores.json" "$mode-home.scores.json" > "$mode-counts.json"
  done
  sha256sum "$recipes/"{trace.jq,evidence.jq,counts.jq,verify.sh} ./*.check ./*.json ./*.jsonl ./*.jsonl.gz > AUDIT.sha256
  sha256sum -c AUDIT.sha256 >/dev/null
)
