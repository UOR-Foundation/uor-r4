#!/usr/bin/env bash
# Ordinary serving observation on Wick, before the separate qualified GPU replay.
set -euo pipefail
umask 077
go=$(realpath "${1:?GO.json}")
[[ ${2:-} =~ ^[0-9a-f]{64}$ ]]
printf '%s  %s\n' "$2" "$go" | sha256sum --strict --status -c -
jq -e '.schema=="uor-r4.4418-frozen-ordinary-go/1" and .decision=="GO" and .cap==32 and (.rows==16)' "$go" >/dev/null
jq -r '[.script,.fit,.scope,.client,.artifact,.tokenizer,.blind][]|"\(.sha256)  \(.path)"' "$go" | sha256sum --strict --status -c -
path() { jq -er --arg k "$1" '.[$k].path' "$go"; }
[[ $(realpath "$0") == "$(path script)" ]]
jq -e --arg scope "$(jq -r '.scope.sha256' "$go")" '.verdict=="FIT" and .scope_sha256==$scope and (.reviewer|length)>0' "$(path fit)" >/dev/null
jq -e --slurpfile s "$(path scope)" '(.|{client,artifact,tokenizer,blind,script,rows,cap})==$s[0]' "$go" >/dev/null
blind=$(path blind)
jq -es 'length==16 and (map(.id)|unique|length)==16 and all(.[];
  keys==["id","messages"] and (.id|test("^[0-9a-f]{64}$")) and
  (.messages|length)==1 and .messages[0].role=="user" and (.messages[0].content|type)=="string")' "$blind" >/dev/null
out=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/codex-4418-frozen-cold.XXXXXXXX)
printf '%s\n' "$out"
cp "$go" "$out/GO.json"
client=$(path client); model=$(path artifact); tokenizer=$(path tokenizer)
while read -r row; do
  id=$(jq -er .id <<<"$row")
  jq -c '.messages' <<<"$row" > "$out/$id.input.json"
  "$client" --discrete "$model" --tokenizer "$tokenizer" --messages "$out/$id.input.json" \
    --protocol 2 --max-tokens 32 --p1-trace > "$out/$id.stdout.json" 2> "$out/$id.stderr"
  jq -e '.generated_ids|length>0 and length<=32' "$out/$id.stdout.json" >/dev/null
done < "$blind"
(cd "$out" && sha256sum * > members.sha256 && sha256sum --strict --status -c members.sha256 && sha256sum members.sha256)
