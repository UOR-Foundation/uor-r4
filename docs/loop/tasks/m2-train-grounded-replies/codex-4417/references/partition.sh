#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
stage=${1:?private natural reference stage}
out=${2:?new output directory}
mkdir "$out"
reader=/mnt/plexpool/uor-r4-corpus/runs/private-4416-p4-source-entry-packet.eYbbtkkn/packet
(cd "$reader" && sha256sum --check --strict --status <<'SUM'
5cab62ebc29c1428d71dc6767ed9e3b82ada11b181fd01dbb5ba0660b24d010f  fit.truth.jsonl
6bce949205176a9bcf0e523b466880b375f0f0757de82fc81063f478b605616b  internal-eval.truth.jsonl
SUM
)
(cd "$stage" && sha256sum --check --strict --status inputs.sha256)
jq -r 'group_by(.article)[]|.[0].article' "$stage/roster.json" |
while IFS= read -r article; do
  hash=$(printf %s "$article" | sha256sum | cut -d' ' -f1)
  split=$(jq -nsr --arg h "$hash" --slurpfile f "$reader/fit.truth.jsonl" --slurpfile i "$reader/internal-eval.truth.jsonl" '
    [($f[]|select(.article_group_id==$h)|"fit"),($i[]|select(.article_group_id==$h)|"internal")]|unique
    | if length==1 then .[0] else error("article membership") end')
  jq -nc --arg article "$article" --arg hash "$hash" --arg split "$split" '{key:$article,value:{hash:$hash,split:$split}}'
done > "$out/reader.jsonl"
jq -n --slurpfile roster "$stage/roster.json" --slurpfile reader "$out/reader.jsonl" --rawfile tags "$here/families.tsv" '
  ($reader|from_entries) as $r
  | ($tags|split("\n")|map(select(length>0)|split("\t")|{key:.[0],value:{wording:(.[1]|split(",")),intervention:(.[2]|split(","))}})|from_entries) as $f
  | $roster[0]|to_entries|group_by(.value.article)
  | map(. as $rows | [ .[]|select(.value.supported)|.key+1 ] as $p
      | if ($rows|length)!=2 or ($p|length)!=1 then error("broken pair") else . end
      | $r[$rows[0].value.article] as $a | $f[$p[0]|tostring] +
        {pair:$p[0],reader:$a.split,article:[$a.hash],stem:([$rows[].value.question|ascii_downcase|[scan("[a-z]+")]|map(select(IN("what","when","where","who","which","how","do","does","did")))|.[0]//error("unknown question stem")]|unique),
         literal:[$rows[].value.question|ascii_downcase|[scan("[a-z]+")]|join(" ")]})' > "$out/pairs.json"
jq -e -f "$here/partition.jq" "$out/pairs.json" > "$out/partition.json"
