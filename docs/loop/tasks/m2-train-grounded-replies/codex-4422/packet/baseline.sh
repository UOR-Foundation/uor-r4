#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
test "$(hostname -s)" = wick
test ! -e members.sha256
packet=$(realpath "${1:?packet directory}")
seal=bc76bc495704b4acb954d0aa13aec64b5ddaeb6247e6df7f8f594c2fa51e5a76
(cd "$packet"
 printf '%s  members.sha256\n' "$seal" | sha256sum --strict --status -c -
 sha256sum --strict --status -c members.sha256)
root=/mnt/plexpool/uor-r4-corpus/runs
stage=$root/codex-learned-end-client.GAKeBqqx
scope=$root/codex-4418-writer-cold.7CMYrfXa/scope.json
client=$stage/build/release/uor-chat
interval=$stage/geometry.end
printf '%s  %s\n' \
    47326401b5226ecff27d84101313d2df9098261684ac902fcf96be3a0f7c618a "$scope" \
    22de8ac5089820182855317315407d56f0754ca1f87cddb522fdfa60ffbdbe6a "$client" \
    476ce32a3d6bce7fee720402e857c179d64167949da460dc69c322cdf6d1acd7 "$interval" |
    sha256sum --strict -c > scope-check.log
jq -r '[.artifact,.tokenizer,(.bundles[]|select(.seed==441600 and .arm=="exposed"))][]|
    "\(.sha256)  \(.path)"' "$scope" | sha256sum --strict -c >> scope-check.log
model=$(jq -er .artifact.path "$scope")
tokenizer=$(jq -er .tokenizer.path "$scope")
writer=$(jq -er '.bundles[]|select(.seed==441600 and .arm=="exposed").path' "$scope")
mkdir messages raw
for split in fresh retention; do
    while IFS= read -r line; do
        id=$(jq -er '.case_id | select(test("^[A-Za-z0-9-]+$"))' <<< "$line")
        test ! -e "messages/$id.json"
        jq -c '[{role:"user",content:.text}]' <<< "$line" > "messages/$id.json"
    done < "$packet/$split-input.jsonl"
done
capture() {
    set -euo pipefail
    local id=$1
    "$client" --discrete "$model" --tokenizer "$tokenizer" --protocol 2 \
        --p1-trace --messages "messages/$id.json" --max-tokens 32 \
        --p4-source-writer "$writer" --p4-extract-interval "$interval" \
        > "raw/$id.stdout.json" 2> "raw/$id.stderr"
    jq -c --arg id "$id" '{case_id:$id,ordinary:.}' "raw/$id.stdout.json" > "raw/$id.capture.json"
}
workers=1
if awk '$1=="MemAvailable:" {exit !($2>=16777216)}' /proc/meminfo; then workers=2; fi
export client model tokenizer writer interval
export -f capture
jq -r .case_id "$packet/fresh-input.jsonl" "$packet/retention-input.jsonl" |
    xargs -r -n 1 -P "$workers" bash -c 'capture "$1"' _
for split in fresh retention; do
    jq -r .case_id "$packet/$split-input.jsonl" |
        while IFS= read -r id; do cat "raw/$id.capture.json"; done > "$split.jsonl"
done
jq -s -e 'length==14 and (map(.case_id)|unique|length)==14 and all(.[];
    (.ordinary.generated_ids|length)>0 and (.ordinary.generated_ids|length)<=32 and
    ((.ordinary.generated_ids[-1]==1 and .ordinary.stop=="eos") or
    (.ordinary.generated_ids[-1]!=1 and .ordinary.stop=="max_tokens" and (.ordinary.generated_ids|length)==32)))' \
    fresh.jsonl retention.jsonl >/dev/null
printf '%s  %s/members.sha256\n' "$seal" "$packet" > input.sha256
find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256
