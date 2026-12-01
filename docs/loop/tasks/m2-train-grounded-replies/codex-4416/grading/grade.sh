#!/usr/bin/env bash
# Grade sealed device rows against independently authenticated source-only input and detached gold.
set -euo pipefail
umask 077
[[ $# == 2 ]] || exit 2
device=$(realpath "$1"); pin=$2
here=$(cd "$(dirname "$0")" && pwd)
root=/mnt/plexpool/uor-r4-corpus/runs
packet=$root/private-4416-p4-source-entry-packet.eYbbtkkn
(cd "$packet" && printf '%s  members.sha256\n' 60af9ced06108ea6f27e7867eb3949f97fe69bc2d4320ae120599589e935a3be | sha256sum -c --strict --status - && sha256sum -c --strict --status members.sha256)
(cd "$device" && printf '%s  members.sha256\n' "$pin" | sha256sum -c --strict --status - && sha256sum -c --strict --status members.sha256)
out=$(mktemp -d "$root/codex-4416-source-grade.XXXXXXXX")
cd "$out"
for split in fit internal controls; do
  case $split in fit) name=fit;; internal) name=internal-eval;; controls) name=protected-controls;; esac
  jq -c '{case_id, prefix_sha256,addresses:([.candidates[].address|[.position,.token_id,.same_id_ordinal]]+[null])}' "$packet/packet/$name.input.jsonl" > "$split.fields.jsonl"
  jq -c '{case_id,group_id,partner_id,article:.article_group_id,address:(.address|if .==null then null else [.position,.token_id,.same_id_ordinal] end)}' "$packet/packet/$name.truth.jsonl" > "$split.truth.jsonl"
  for arm in zero aligned-441600 exchanged-441600 aligned-441601 exchanged-441601; do
    raw=$device/cold-$arm-$split.jsonl
    if [[ $arm == zero ]]; then
      jq -es 'all(.[]; .decision=="prior" and all(.candidates[]; .score==0))' "$raw" >/dev/null
    fi
    jq -en --arg split "$split" --arg arm "$arm" --slurpfile raw "$raw" --slurpfile truth "$split.truth.jsonl" --slurpfile fields "$split.fields.jsonl" -f "$here/source.jq" > "graded-$arm-$split.json"
  done
done
jq -s 'map(del(.rows))' graded-*.json > summary.json
sha256sum graded-*.json summary.json *.jsonl > members.sha256
printf '%s\n' "$out"
sha256sum members.sha256 summary.json
