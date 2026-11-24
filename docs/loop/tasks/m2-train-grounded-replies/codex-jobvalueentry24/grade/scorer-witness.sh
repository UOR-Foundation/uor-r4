#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
a=$(realpath "${2:?archived grade fixture}")
g="$r/grade"
jq -en --argjson budget 48 -L "$g" -L "$g/inherited" \
  --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$r/shared/tokenizer.json") \
  --slurpfile donor "$r/shared/donors.json" --slurpfile refs "$a/input/reference.json" \
  --slurpfile old "$a/input/opener-reference.json" --slurpfile next "$a/input/successor-rival.json" \
  --slurpfile raw "$a/predecessor.json" -f "$g/scorer-witness.jq"
