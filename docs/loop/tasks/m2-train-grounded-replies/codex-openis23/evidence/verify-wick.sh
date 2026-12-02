#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out=$(realpath -m "$2")
prev=$(dirname "$r")/20261123-codex-homeseed
mkdir "$out"
for arm in native verified rival; do
 jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$prev/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
 jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" --slurpfile cond "$r/capture/conditions.json" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile raw "$r/results/$arm.json" --slurpfile tokens "$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json" -f "$(dirname "$r")/20261123-codex-retryseed/analysis/movement.jq" "$r/recount/$arm.jsonl" > "$out/$arm.movement.json"
done
taroot=$(dirname "$r")
for arm in native verified rival; do
 jq --slurpfile vocab "$taroot/20261122-codex-negator-action/audit/token-pieces.json" \
    --slurpfile n "$r/results/native.json" --slurpfile c "$r/capture/conditions.json" \
    --slurpfile g "$r/capture/reference-with-history.json" -f "$r/analysis/trace.jq" "$r/results/$arm.json" > "$out/$arm.trace.json"
done
jq -s --slurpfile v "$r/recount/verified.jsonl" --slurpfile w "$r/recount/rival.jsonl" --slurpfile conditions "$r/capture/conditions.json" \
 -f "$r/analysis/pair-changes.jq" "$r/recount/native.jsonl" > "$out/pair-changes.json"
jq -e '.overall|.reader_prompt_same==.rows and .common_prefix==.rows and .untouched_non_target==.rows-.reached and .matched_control_native_steps==.rows and .matched_control_retry_decision==.rows' "$r/recount/isolation.json" >/dev/null
