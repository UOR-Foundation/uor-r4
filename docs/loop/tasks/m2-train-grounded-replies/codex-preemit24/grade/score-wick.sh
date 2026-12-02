#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}"); packet=$(realpath "${2:?packet}")
clean=$(realpath "${3:?prior clean}"); persist=$(realpath "${4:?prior persistent}"); fix=$(realpath "${5:?prior transient}")
raw=$(realpath "${6:?actual}"); arm=${7:?arm}; prefix=${8:?output}
store=$(dirname "$r"); words="$store/20261122-codex-negator-action/audit/token-pieces.json"
base="$store/20261123-codex-homeseed/grade/score.jq"
test "$(rg -c 'elif .terminal=="exhausted"' "$base")" -eq 1
jq -ce --arg arm verified --slurpfile pieces "$words" --slurpfile raw "$raw" \
 -f <(sed '/elif .terminal=="exhausted"/i\
      elif .terminal=="preemit_abstained" then .exhaustion==null and .empty_read and .preemit.emitted==false and (.steps|length)==.preemit.index and all(.reply[];.!=1)
' "$base") "$packet" > "$prefix.base.json"
jq -ce -L "$r/grade" --slurpfile words "$words" --arg arm "$arm" --slurpfile clean "$clean" --slurpfile persist "$persist" \
 --slurpfile fix "$fix" --slurpfile raw "$raw" --slurpfile scores "$prefix.base.json" -f "$r/grade/preemit.jq" "$packet" > "$prefix.rows.json"
