#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?root}")
packet=$(realpath "${2:?packet}")
native=$(realpath "${3:?clean predecessor}")
peer=$(realpath "${4:?condition before extra reason}")
oracle=$(realpath "${5:?predecessor wrong-source native oracle}")
raw=$(realpath "${6:?selected arm}")
arm=${7:?arm}
prefix=${8:?prefix}
limit=48
if [[ $arm == cap-* ]]; then limit=21; fi
store=$(dirname "$root")
# The preceding grader assumes the ordinary 48-token cap. Parameterize only that comparison.
base="$store/20261123-codex-homeseed/grade/score.jq"
test "$(rg -Fo '(.reply|length)==48' "$base" | wc -l)" -eq 1
jq -ce --argjson limit "$limit" --arg arm verified --slurpfile pieces "$store/20261122-codex-negator-action/audit/token-pieces.json" \
 --slurpfile raw "$raw" -f <(sed 's/(.reply|length)==48/(.reply|length)==$limit/' "$base") "$packet" > "$prefix.base.json"
jq -ce --arg arm "$arm" --slurpfile native "$native" --slurpfile peer "$peer" --slurpfile oracle "$oracle" --slurpfile raw "$raw" \
 --slurpfile scores "$prefix.base.json" -f "$root/grade/exhaust.jq" "$packet" > "$prefix.rows.json"
