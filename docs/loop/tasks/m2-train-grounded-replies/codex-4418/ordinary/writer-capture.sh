#!/usr/bin/env bash
set -euo pipefail
umask 077
go=$(realpath "${1:?GO.json}")
[[ ${2:-} =~ ^[0-9a-f]{64}$ ]]
echo "$2  $go" | sha256sum --strict --status -c -
jq -e '.schema=="uor-r4.4418-ordinary-writer-go/1" and .decision=="GO"' "$go" >/dev/null
pin() { jq -er --arg key "$1" '.[$key].path' "$go"; }
scope=$(pin scope); fit=$(pin fit)
jq -r '[.scope,.fit][]|"\(.sha256)  \(.path)"' "$go" | sha256sum --strict --status -c -
jq -e --arg scope "$(jq -r .scope.sha256 "$go")" '.verdict=="FIT" and .scope_sha256==$scope and (.reviewer|length)>0' "$fit" >/dev/null
path() { jq -er --arg key "$1" '.[$key].path' "$scope"; }
jq -e '
 .cap==32 and .concurrency==1 and
 ([.bundles[]|[.seed,.arm]]|sort) ==
 (if .phase=="prefit" and .rows==4 then
 [[441600,"exposed"],[441600,"masked"],[441601,"exposed"],[441601,"masked"]]
 elif .phase=="trained" and .rows==16 then
 [[441600,"exposed"],[441600,"frozen"],[441600,"masked"],[441601,"exposed"],[441601,"masked"]]
 else error("invalid phase/rows") end)' "$scope" >/dev/null
jq -r '([.client,.artifact,.tokenizer,.blind,.script]+[.bundles[]])[]|"\(.sha256)  \(.path)"' "$scope" | sha256sum --strict --status -c -
[[ $(realpath "$0") == "$(path script)" ]]
blind=$(path blind); client=$(path client); model=$(path artifact); tokenizer=$(path tokenizer)
jq -es --argjson n "$(jq .rows "$scope")" 'length==$n and (map(.id)|unique|length)==$n and all(.[];
 keys==["id","messages"] and (.id|test("^[a-f0-9]{64}$")) and (.messages|length)==1 and
 (.messages[0]|keys)==["content","role"] and .messages[0].role=="user" and (.messages[0].content|type)=="string")' "$blind" >/dev/null
out=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/codex-4418-writer-cold.XXXXXXXX)
echo "$out"
cp "$go" "$out/GO.json"; cp "$scope" "$out/scope.json"; cp "$fit" "$out/FIT.json"
mkdir "$out/input"
while IFS= read -r row; do
  id=$(jq -r .id <<< "$row"); jq -c .messages <<< "$row" > "$out/input/$id.json"
done < "$blind"
while IFS= read -r arm; do
  seed=$(jq -er .seed <<< "$arm"); name=$(jq -er .arm <<< "$arm"); bundle=$(jq -er .path <<< "$arm")
  dst="$out/$seed-$name"; mkdir "$dst"
  while IFS= read -r id; do
    "$client" --discrete "$model" --tokenizer "$tokenizer" --protocol 2 --p1-trace --max-tokens 32 \
      --messages "$out/input/$id.json" --p4-source-writer "$bundle" > "$dst/$id.stdout.json" 2> "$dst/$id.stderr"
    jq -cn --arg id "$id" --arg arm "$name" --argjson seed "$seed" --slurpfile m "$out/input/$id.json" \
      --slurpfile o "$dst/$id.stdout.json" 'if ($o|length)==1 then {id:$id,arm:$arm,seed:$seed,messages:$m[0],ordinary:$o[0]} else error("invalid ordinary output") end' >> "$out/captures.jsonl"
  done < <(jq -r .id "$blind")
done < <(jq -c '.bundles[]' "$scope")
(cd "$out" && find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256 && sha256sum --strict --status -c members.sha256 && sha256sum members.sha256)
