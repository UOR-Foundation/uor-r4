#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?provide the Wick run}")
audit="$run/audit"
capture="$run/capture"
results="$run/results"
cd "$audit"
: > raw-parity.txt
for state in nothing home; do
  cmp "$results/$state-base.json" "$results/prior-$state.json"
  printf '%s-base byte-identical to #4151 on fresh input\n' "$state" >> raw-parity.txt
  for factor in base entry eos both; do
    arm="$state-$factor"
    cmp "$results/$arm.json" "$results/clean-$arm.json"
    printf '%s primary and clean byte-identical\n' "$arm" >> raw-parity.txt
  done
done
for prefix in '' clean-; do
  jq -n --slurpfile nothing "$results/prior-nothing.json" \
    --slurpfile home "$results/prior-home.json" '{nothing:$nothing[0],home:$home[0]}' > prior.json
  jq -n --slurpfile nb "$results/${prefix}nothing-base.json" \
    --slurpfile ne "$results/${prefix}nothing-entry.json" \
    --slurpfile nz "$results/${prefix}nothing-eos.json" \
    --slurpfile nx "$results/${prefix}nothing-both.json" \
    --slurpfile hb "$results/${prefix}home-base.json" \
    --slurpfile he "$results/${prefix}home-entry.json" \
    --slurpfile hz "$results/${prefix}home-eos.json" \
    --slurpfile hx "$results/${prefix}home-both.json" \
    '{"nothing-base":$nb[0],"nothing-entry":$ne[0],"nothing-eos":$nz[0],"nothing-both":$nx[0],
      "home-base":$hb[0],"home-entry":$he[0],"home-eos":$hz[0],"home-both":$hx[0]}' > arms.json
  jq -ne -L tools --slurpfile gold gold.json \
    --slurpfile dispatch "$capture/home-writer-input.json" \
    --slurpfile spans "$capture/home-source-spans.json" --slurpfile arms arms.json \
    --slurpfile prior prior.json -f tools/grade.jq > "${prefix}grade.json"
  jq '.summary' "${prefix}grade.json" > "${prefix}summary.json"
done
cmp grade.json clean-grade.json
cmp summary.json clean-summary.json
