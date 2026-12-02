#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
out=$(realpath -m "$2")
prev=$(dirname "$r")/20261123-codex-homeseed
mkdir "$out"
for arm in native next evidence both next-wrong evidence-wrong; do
 jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" -f "$prev/analysis/cross-check.jq" "$r/recount/$arm.jsonl" > "$out/$arm.cross-check.json"
 jq -s --slurpfile grade "$r/grade/results/$arm.rows.json" --slurpfile cond "$r/capture/conditions.json" --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile raw "$r/results/$arm.json" --slurpfile tokens "$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json" -f "$(dirname "$r")/20261123-codex-retryseed/analysis/movement.jq" "$r/recount/$arm.jsonl" > "$out/$arm.movement.json"
done
for arm in native next evidence both next-wrong evidence-wrong; do
 jq -s --slurpfile base "$r/recount/native.jsonl" --slurpfile raw "$r/results/$arm.json" --slurpfile native "$r/results/native.json" \
   --slurpfile cond "$r/capture/conditions.json" --slurpfile tokens "$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json" \
   -f "$r/analysis/factorial.jq" "$r/recount/$arm.jsonl" > "$out/$arm.factorial.json"
done
jq --slurpfile a "$r/results/next.json" --slurpfile b "$r/results/evidence.json" --slurpfile ab "$r/results/both.json" \
 --slurpfile aw "$r/results/next-wrong.json" --slurpfile bw "$r/results/evidence-wrong.json" \
 -f "$r/analysis/operator-check.jq" "$r/results/native.json" > "$out/operator-check.json"
for arm in native next evidence both; do
 jq --slurpfile refs "$r/capture/reference-with-history.json" --slurpfile conditions "$r/capture/conditions.json" \
   --slurpfile words "$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json" -f "$r/analysis/home-read.jq" "$r/results/$arm.json" > "$out/$arm.home-read.json"
done
