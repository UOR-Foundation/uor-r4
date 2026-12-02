#!/usr/bin/env bash
# Historical scorer controls only. The test keeps the correct value tokens and
# removes their source addresses. No model sees the synthesized trace.
set -euo pipefail
prior=$(realpath "$1")
recipes=$(cd "$(dirname "$0")" && pwd)
out=$(realpath -m "$2")
mkdir "$out"
jq -s -f "$recipes/addresses.jq" "$prior/capture/records.jsonl" > "$out/addresses.json"
args=(--arg intent continue --slurpfile gold "$prior/audit/reference.json" --slurpfile input "$prior/capture/home-writer-input.json"
      --slurpfile homes "$prior/capture/home-source-spans.json" --slurpfile addresses "$out/addresses.json" -f "$recipes/grade.jq")
jq "${args[@]}" "$prior/results/same-home.json" | jq -f "$recipes/summary.jq" > "$out/original.json"
jq -c 'map(.baseline.passes |= map(.post_job.index as $j | if $j==null or (.steps|length)<=$j+3 then . else .steps[$j+3].source=null end))' \
  "$prior/results/same-home.json" | jq "${args[@]}" | jq -f "$recipes/summary.jq" > "$out/no-value-entry.json"
jq -ne --slurpfile a "$out/original.json" --slurpfile b "$out/no-value-entry.json" '
 $a[0].all.retained as $real | $b[0].all.retained as $mutant |
 $real.exact==32 and $real.second_home_copy==32 and $mutant.exact==32 and
 $mutant.second_home_text==32 and $mutant.second_home_copy==0 and $mutant.fourth_home_copy==32'
