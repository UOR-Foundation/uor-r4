#!/usr/bin/env bash
# Serve one locked reader through the regular client for each held message.
set -euo pipefail
umask 077
if [[ $# != 5 ]]; then
    echo "usage: $0 CLIENT ATTACHMENT BASELINE_DIR PACKET NEW_OUTPUT_DIR" >&2
    exit 2
fi
client=$(realpath "$1")
attachment=$(realpath "$2")
baseline=$(realpath "$3")
packet=$(realpath "$4")
out=$(realpath -m "$5")
root=/mnt/plexpool/uor-r4-corpus/runs
scope=$root/codex-4418-writer-cold.7CMYrfXa/scope.json
interval=$root/codex-learned-end-client.GAKeBqqx/geometry.end
(cd "$packet"; sha256sum --strict --status -c members.sha256)
(cd "$baseline"; sha256sum --strict --status -c members.sha256)
mkdir "$out" "$out/raw"
cd "$out"
sha256sum "$client" "$attachment" "$scope" "$interval" "$baseline/members.sha256" "$packet/members.sha256" > inputs.sha256
args=(--discrete "$(jq -er .artifact.path "$scope")" --tokenizer "$(jq -er .tokenizer.path "$scope")" --protocol 2 --max-tokens 32 --p4-source-writer "$(jq -er '.bundles[]|select(.seed==441600 and .arm=="exposed").path' "$scope")" --p4-extract-interval "$interval" --p4-question-span "$attachment" --p1-trace)
for split in fresh retention; do
    while IFS= read -r id; do
        [[ $id =~ ^[A-Za-z0-9-]+$ ]]
        base="$baseline/raw/$id.stdout.json"
        "$client" "${args[@]}" --messages "$baseline/messages/$id.json" > "raw/$id.json"
        # Both clients see bit-identical prompt tokens and frozen model files.
        jq -se 'length==2 and (.[0].prompt_ids==.[1].prompt_ids) and (.[0].artifact_sha256==.[1].artifact_sha256) and (.[0].tokenizer_sha256==.[1].tokenizer_sha256) and (.[1].p4_extract_interval!=null)' "$base" "raw/$id.json" >/dev/null
        jq -c --arg id "$id" '{case_id:$id,ordinary:.}' "raw/$id.json" >> "$split.jsonl"
    done < <(jq -r .case_id "$packet/$split-input.jsonl")
done
jq -es 'length==14 and (map(.case_id)|unique|length)==14' fresh.jsonl retention.jsonl >/dev/null
find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict --status -c members.sha256
