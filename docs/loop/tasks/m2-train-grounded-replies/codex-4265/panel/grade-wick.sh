#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?frozen panel directory}")
cohort=${2:?held, role-order, regress, stops, or prior}
raw=$(realpath "${3:?raw capture directory}")
out=$(realpath -m "${4:?new grading directory}")
case "$cohort" in held|role-order|regress|stops|prior) ;; *) exit 2 ;; esac
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256 dispatch.sha256)
test ! -s "$raw/failure-ids.txt"
artifact=$(awk 'NR==2 {print $1}' "$raw/dispatch.sha256")
codec=$(awk 'NR==3 {print $1}' "$raw/dispatch.sha256")
mkdir "$out"
jq -en -L "$recipe" --arg group "$cohort" --arg artifact "$artifact" --arg codec "$codec" \
    --slurpfile reference "$panel/$cohort/reference.json" --slurpfile raw "$raw/rows.jsonl" \
    -f "$recipe/grade.jq" > "$out/rows.json"
jq -e -f "$recipe/summary.jq" "$out/rows.json" > "$out/summary.json"
jq -Rn '
  [inputs | split("\t") | map(tonumber) | {elapsed:.[0],user:.[1],system:.[2],maxrss_kib:.[3]}] |
  {processes:length,elapsed_sum_s:(map(.elapsed)|add),cpu_user_sum_s:(map(.user)|add),
   cpu_system_sum_s:(map(.system)|add),maxrss_kib:(map(.maxrss_kib)|max)}' \
    < <(cat "$raw"/plain/*.resources) > "$out/plain-cost.json"
start_ns=$(date -d "$(cat "$raw/start.utc")" +%s%N)
finish_ns=$(date -d "$(cat "$raw/end.utc")" +%s%N)
printf '%s\n' "$((finish_ns-start_ns))" > "$out/capture-wall-ns.txt"
sha256sum "$raw/raw.sha256" "$panel/freeze.sha256" > "$out/references.sha256"
(cd "$out" && sha256sum rows.json summary.json plain-cost.json capture-wall-ns.txt references.sha256 > grade.sha256)
