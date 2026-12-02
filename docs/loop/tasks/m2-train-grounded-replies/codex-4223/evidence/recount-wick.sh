#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$out"
for arm in supplied literal relation; do
 jq -c --arg arm "$arm" --slurpfile refs "$root/capture/reference-with-history.json" --slurpfile inputs "$root/capture/home-writer-input.json" -f "$root/analysis/recount.jq" "$root/results/$arm.json" > "$arm.jsonl"
 jq -s . "$arm.jsonl" > "$arm.json"
done
jq -s --slurpfile conditions "$root/capture/conditions.json" -f "$root/analysis/compare.jq" supplied.json literal.json relation.json > compare.json
for arm in literal relation; do
 jq -c --slurpfile ids "$arm.json" '($ids[0]|map(select(.locator.admitted_start==.home))|INDEX(.id)) as $ix|.[]|select($ix[.id])|del(.home_locator)' "$root/results/$arm.json" > "$arm.normalized"
 jq -c --slurpfile ids "$arm.json" '($ids[0]|map(select(.locator.admitted_start==.home))|INDEX(.id)) as $ix|.[]|select($ix[.id])|del(.home_locator)' "$root/results/supplied.json" > "$arm.oracle"
 cmp "$arm.normalized" "$arm.oracle"
 printf '%s %d raw traces matched supplied after dropping only home_locator\n' "$arm" "$(wc -l < "$arm.normalized")"
done > raw-parity.check
sha256sum *.jsonl compare.json raw-parity.check > recount.sha256
