#!/usr/bin/env bash
# Produce a reviewer packet on Wick after all current ordinary outputs are sealed.
set -euo pipefail
umask 077
[[ $# == 2 ]] || exit 2
outdir=$(realpath "$1"); manifest=$2
r=/mnt/plexpool/uor-r4-corpus/runs
packet=$r/codex-4416-ordinary-packet.aGuvvpLR
(cd "$outdir" && printf '%s  members.sha256\n' "$manifest" | sha256sum --strict --status -c - && sha256sum --strict --status -c members.sha256)
(cd "$packet" && printf '%s  members.sha256\n' 537caa447f8ecbf7b686c797ff1aee06702297463c321aaa819301a843a85271 | sha256sum --strict --status -c - && sha256sum --strict --status -c members.sha256)
dest=$(mktemp -d "$r/codex-4416-blind-replies.XXXXXXXX")
cd "$dest"
while read -r id; do
  for arm in frozen zero aligned-441600 exchanged-441600 aligned-441601 exchanged-441601; do
    raw=$outdir/$arm/$id.stdout.json
    key=$(jq -cj --arg id "$id" '[$id,.text]' "$raw" | sha256sum|cut -d ' ' -f1)
    jq -nc --arg id "$id" --arg a "$arm" --arg k "$key" '{case_id:$id,arm:$a,review_id:$k}' >> mapping.jsonl
    jq -c --slurpfile msg "$outdir/input/$id.json" --arg k "$key" '{review_id:$k,prompt:$msg[0][0].content,reply:.text}' "$raw" >> duplicates.jsonl
  done
done < <(jq -r 'select(.expected_ids==null)|.case_id' "$packet/truth.jsonl")
[[ $(wc -l < mapping.jsonl) == 12 ]]
jq -cs 'unique_by(.review_id)[]' duplicates.jsonl > review.jsonl
sha256sum review.jsonl mapping.jsonl duplicates.jsonl > members.sha256
printf '%s\n' "$dest"
sha256sum review.jsonl members.sha256
