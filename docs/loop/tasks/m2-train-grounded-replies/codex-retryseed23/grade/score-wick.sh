#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?Wick root}")
packet=$(realpath "${2:?independent packet}")
native=$(realpath "${3:?prior executable raw}")
raw=$(realpath "${4:?arm raw}")
arm=${5:?native, verified or rival}
out=${6:?new arm output prefix}
store=$(dirname "$root")
# Every first-pass/ordinary handoff uses the preceding verified mode.
jq -ce --arg arm verified --slurpfile pieces "$store/20261122-codex-negator-action/audit/token-pieces.json" \
 --slurpfile raw "$raw" -f "$store/20261123-codex-homeseed/grade/score.jq" "$packet" > "$out.base.json"
jq -ce --arg arm "$arm" --slurpfile scores "$out.base.json" --slurpfile raw "$raw" --slurpfile native "$native" \
 -f "$root/grade/retry.jq" "$packet" > "$out.rows.json"
