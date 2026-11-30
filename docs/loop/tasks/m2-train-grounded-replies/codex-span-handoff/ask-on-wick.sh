#!/usr/bin/env bash
# Read one user message from stdin on Wick. Print the ordinary client's reply.
set -euo pipefail
root=/mnt/plexpool/uor-r4-corpus/runs
stage=$root/codex-learned-end-client.GAKeBqqx
scope=$root/codex-4418-writer-cold.7CMYrfXa/scope.json
model=$(jq -er .artifact.path "$scope")
tokenizer=$(jq -er .tokenizer.path "$scope")
writer=$(jq -er '.bundles[] | select(.seed == 441600 and .arm == "exposed").path' "$scope")
message=$(mktemp)
trap 'rm -f -- "$message"' EXIT
jq -Rse 'if test("\\S") then [{role:"user",content:.}] else error("empty user message") end' > "$message"
"$stage/build/release/uor-chat" --discrete "$model" --tokenizer "$tokenizer" \
    --protocol 2 --messages "$message" --max-tokens 32 --p4-source-writer "$writer" \
    --p4-extract-interval "$stage/geometry.end" | jq -er '.text'
