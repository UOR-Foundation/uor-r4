#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
out=$(realpath "$2")
recipes=$(cd "$(dirname "$0")" && pwd)
cd "$root"
for item in nothing:stop home:continue; do
  jq --arg intent "${item#*:}" --slurpfile gold capture/reference-final.json --slurpfile span capture/terminal-role-spans.json \
    -f "$recipes/error-origin.jq" "results/both-${item%:*}.json" > "$out/origin-${item%:*}.json"
done
jq -s 'add|group_by([.ending,.valid_previous_sentences,.source_region,.action])|map({ending:.[0].ending,rows:length,
  preceding_sentences_exact:.[0].valid_previous_sentences,source:.[0].source_region,action:.[0].action,example:.[0]})' \
   "$out/origin-nothing.json" "$out/origin-home.json" > "$out/error-origin.json"
