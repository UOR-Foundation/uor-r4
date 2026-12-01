#!/usr/bin/env bash
# Run one fitted ordinary turn from a one-user protocol-2 message file.
set -euo pipefail
[[ $# == 3 ]] || { echo "usage: capture-one.sh MESSAGES ATTACHMENT ATTACHMENT_SHA" >&2; exit 2; }
messages=$(realpath "$1")
attachment=$(realpath "$2")
[[ $3 =~ ^[a-f0-9]{64}$ ]]
root=/mnt/plexpool/uor-r4-corpus/runs
scope=$root/codex-4418-writer-cold.7CMYrfXa/scope.json
client=$root/private-question-span-client.FaOeNP8p/build/release/uor-chat
geometry=$root/codex-learned-end-client.GAKeBqqx/geometry.end
printf '%s  %s\n' \
    47326401b5226ecff27d84101313d2df9098261684ac902fcf96be3a0f7c618a "$scope" \
    0b9a76d9b1fd0fd1856f10f72bd38d1b2bce807c580f60af55dbfa1e368336b5 "$client" \
    476ce32a3d6bce7fee720402e857c179d64167949da460dc69c322cdf6d1acd7 "$geometry" \
    "$3" "$attachment" | sha256sum --strict --status -c -
jq -e 'length==1 and (.[0]|keys)==["content","role"] and .[0].role=="user" and (.[0].content|type)=="string"' "$messages" >/dev/null
model=$(jq -er .artifact.path "$scope")
tokenizer=$(jq -er .tokenizer.path "$scope")
writer=$(jq -er '.bundles[]|select(.seed==441600 and .arm=="exposed").path' "$scope")
"$client" --discrete "$model" --tokenizer "$tokenizer" --protocol 2 \
    --p1-trace --messages "$messages" --max-tokens 32 --p4-source-writer "$writer" \
    --p4-extract-interval "$geometry" --p4-question-span "$attachment"
