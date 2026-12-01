#!/usr/bin/env bash
# [codex] Rebuild the recorded public comparison from sealed cold results.
set -euo pipefail
[[ $# == 4 ]] || { echo 'usage: verify.sh GO SHA CAPTURE_DIR NEW_SUMMARY_DIR' >&2; exit 2; }
go=$1
out=$3
summary=$4
unit=$(cd "$(dirname "$0")" && pwd)
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
test "$(sha "$go")" = "$2"
jq -r '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
(cd "$out"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
test "$(cat "$out/exit-code")" = 0
mkdir "$summary"
for panel in primary crossover; do
  count=128
  if [[ $panel == crossover ]]; then count=16; fi
  for arm in band0 band1; do
    d="$out/$panel/$arm"
    model=$(jq -er --arg k "$arm" '.pins[$k].sha256' "$go")
    test "$(jq -er .checkpoint_sha256 "$d/ordinary/manifest.json")" = "$model"
    test "$(jq -er .tokenizer_sha256 "$d/ordinary/manifest.json")" = "$(jq -er .pins.tokenizer.sha256 "$go")"
    jq -e -s --argjson n "$count" 'map(.id)==[range($n)]' "$d/ordinary/capture.jsonl" >/dev/null
    jq -e --arg m "$model" --arg c "$arm" --argjson n "$count" '.condition==$c and .checkpoint_sha256==$m and (.rows|length)==2*$n' "$d/observation.json" >/dev/null
    blind=$(jq -er --arg k "${panel}_boundaries" '.pins[$k].sha256' "$go")
    jq -e --arg m "$model" --arg b "$blind" --arg r "$(sha "$d/reads.jsonl")" --argjson n "$count" '.checkpoint_sha256==$m and .requests_sha256==$b and .observer_sha256==$r and .rows==2*$n and .ordered_slot_comparisons==2*$n*192 and .all_routes_winners_carry_shift_match' "$d/read-parity.json" >/dev/null
    jq -n --slurpfile observed "$d/observation.json" --slurpfile result "$d/grade.json" -f "$unit/read-changes.jq" > "$summary/$panel-$arm-reads.json"
    cmp "$d/read-changes.json" "$summary/$panel-$arm-reads.json"
  done
  base="$out/$panel/band0"
  band="$out/$panel/band1"
  jq -n --slurpfile a "$base/grade.json" --slurpfile b "$band/grade.json" --slurpfile r0 "$base/read-changes.json" --slurpfile r1 "$band/read-changes.json" -f "$unit/compare.jq" > "$summary/$panel.json"
done
