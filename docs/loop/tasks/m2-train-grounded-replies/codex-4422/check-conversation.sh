#!/usr/bin/env bash
# Run on Wick. Reuse an actual assistant reply and the corresponding original user message.
set -euo pipefail
if (( $# != 2 )); then echo "usage: $0 PRIOR_REPLIES_JSON NEW_OUTPUT_DIR" >&2; exit 2; fi
replies=$1
out=$2
mkdir "$out"
p=/mnt/plexpool/uor-r4-corpus/runs
incumbent="$p/codex-learned-end-client.GAKeBqqx"
scope="$p/codex-4418-writer-cold.7CMYrfXa/scope.json"
jq -e '[.rows[] | select((.id|startswith("6baf6a5")) and .after.stop=="eos")] | if length != 1 then error("missing prior conversation") else .[0] end |
  .messages + [{role:"assistant",content:.after.text},{role:"user",content:"How many named authors were identified in that passage? Reply with the number spelled out."}]' "$replies" > "$out/messages.json"
args=(--discrete "$(jq -er .artifact.path "$scope")" --tokenizer "$(jq -er .tokenizer.path "$scope")" --protocol 2 --messages "$out/messages.json" --max-tokens 32 --p4-source-writer "$(jq -er '.bundles[] | select(.seed==441600 and .arm=="exposed").path' "$scope")")
"$incumbent/build/release/uor-chat" "${args[@]}" > "$out/base.json"
if "$incumbent/build/release/uor-chat" "${args[@]}" --p4-extract-interval "$incumbent/geometry.end" > "$out/extract.json" 2> "$out/extract.stderr"; then
   echo 0 > "$out/extract.exit"
else
   echo "$?" > "$out/extract.exit"
fi
