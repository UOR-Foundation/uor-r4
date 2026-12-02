#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?Wick root}")
packet=$(realpath "${2:?packet}")
native=$(realpath "${3:?old output}")
raw=$(realpath "${4:?arm output}")
arm=${5:?arm}
prefix=${6:?output prefix}
store=$(dirname "$root")
jq -ce --arg arm verified --slurpfile pieces "$store/20261122-codex-negator-action/audit/token-pieces.json" \
  --slurpfile raw "$raw" -f "$store/20261123-codex-homeseed/grade/score.jq" "$packet" > "$prefix.base.json"
jq -ce -L "$root/grade" --arg arm "$arm" --slurpfile native "$native" --slurpfile raw "$raw" --slurpfile scores "$prefix.base.json" -f "$root/grade/period.jq" "$packet" > "$prefix.rows.json"
