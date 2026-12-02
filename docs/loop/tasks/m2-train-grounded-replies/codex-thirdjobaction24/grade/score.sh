#!/usr/bin/env bash
# Score existing files only. All runtime directions are already in the raw packets.
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd)
c=$(realpath "${1:?capture packet}")
raw=$(realpath "${2:?raw directory}")
out=$(realpath -m "${3:?new score directory}")
data=$(realpath "${4:?tokenizer and donor directory}")
budget=${5:-48}
jq -en --argjson budget "$budget" '$budget > 0 and ($budget|floor)==$budget' >/dev/null
mkdir "$out"
jq -e --argjson budget "$budget" -L "$g" -L "$g/inherited" \
  --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$data/tokenizer.json") \
  --slurpfile donor "$data/donors.json" \
  --slurpfile blind "$c/blind.json" --slurpfile spans "$c/spans.json" --slurpfile first "$c/first-home.json" \
  --slurpfile pending "$c/pending.json" --slurpfile rival "$c/rival.json" --slurpfile opener "$c/opener-reference.json" \
  --slurpfile next "$c/successor-rival.json" \
  --slurpfile predecessor "$raw/predecessor.json" --slurpfile native "$raw/native.json" \
  --slurpfile stop "$raw/stop.json" --slurpfile home "$raw/home.json" \
  -f "$g/grade.jq" "$c/reference.json" > "$out/rows.json"
jq -e -f "$g/summary.jq" "$out/rows.json" > "$out/summary.json"
(cd "$out" && sha256sum rows.json summary.json > SCORES.sha256)
