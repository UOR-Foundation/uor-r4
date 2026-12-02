#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?root}")
packet=$(realpath "${2:?paired packet}")
native=$(realpath "${3:?clean predecessor}")
peer=$(realpath "${4:?same writer without observation}")
raw=$(realpath "${5:?arm output}")
arm=${6:?arm}
prefix=${7:?prefix}
store=$(dirname "$root")
jq -ce --arg arm verified --slurpfile pieces "$store/20261122-codex-negator-action/audit/token-pieces.json" \
 --slurpfile raw "$raw" -f "$store/20261123-codex-homeseed/grade/score.jq" "$packet" > "$prefix.base.json"
jq -ce -L "$root/grade" --arg arm "$arm" --slurpfile native "$native" --slurpfile peer "$peer" --slurpfile raw "$raw" \
 --slurpfile scores "$prefix.base.json" -f "$root/grade/action.jq" "$packet" > "$prefix.rows.json"
