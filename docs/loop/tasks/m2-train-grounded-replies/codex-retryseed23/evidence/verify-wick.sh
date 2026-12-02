#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out=$(realpath -m "$2")
prev=$(dirname "$r")/20261123-codex-homeseed
mkdir "$out"
for arm in native verified rival; do
 jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$prev/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
 jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" --slurpfile cond "$r/capture/conditions.json" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile raw "$r/results/$arm.json" --slurpfile tokens "$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json" -f "$r/analysis/movement.jq" "$r/recount/$arm.jsonl" > "$out/$arm.movement.json"
done
jq -e '.overall | [.same_prompt_and_read,.same_full_first_attempt,.same_retry_decision,.same_prefix_or_whole_retry,.native_vs_wrong_steps_equal,.native_vs_wrong_output_equal] == [.rows,.rows,.rows,.rows,.rows,.rows]' "$r/recount/isolation.json" >/dev/null
