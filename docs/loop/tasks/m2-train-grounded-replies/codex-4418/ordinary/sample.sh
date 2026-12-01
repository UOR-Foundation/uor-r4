#!/usr/bin/env bash
# Select complete article groups once; the serving process only receives messages.
set -euo pipefail
umask 077
runs=/mnt/plexpool/uor-r4-corpus/runs
packet=$runs/codex-4417-writer-target-admission.Cznrkyir
stage=$(mktemp -d "$runs/codex-4418-ordinary-packet.XXXXXXXX")
(cd "$packet" && echo '741cd931bfa95dc8e618dcfe6ba8b4b252a5f2422ea1fd2b7cc926c63b80c7a4  members.sha256' | sha256sum --strict --status -c - && sha256sum --strict --status -c members.sha256)
for side in fit internal; do
  jq -sc --arg side "$side" '
    (map(.pair)|unique|sort) as $pairs
    | if $side=="fit" and $pairs[:2]!=[2,7] then error("changed fit sample") else . end
    | map(select($side=="internal" or .pair==2 or .pair==7))
    | if length!=8 or (map(.id)|unique|length)!=8
        or any(group_by(.pair)[];length!=4 or (map(.case_id)|unique|length)!=2)
      then error("incomplete paired sample") else .[] end' "$packet/packet/$side.truth.jsonl" > "$stage/$side.truth.jsonl"
  jq -sc --slurpfile truth "$stage/$side.truth.jsonl" '
    ($truth|map(.id)) as $ids|map(select(.id as $id|$ids|index($id)!=null))
    | if (map(.id)|sort)!=($ids|sort) then error("input join failed") else sort_by(.id)[] end
    | {id,messages}' "$packet/packet/$side.input.jsonl" > "$stage/$side.input.jsonl"
done
cat "$stage/"{fit,internal}.input.jsonl | jq -sc 'sort_by(.id)[]' > "$stage/blind.jsonl"
(cd "$stage" && sha256sum *.jsonl > members.sha256 && sha256sum --strict --status -c members.sha256)
printf '%s\n' "$stage"
