#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?sealed ordinary panel}"); shift
setname=${1:?roles or regress or long}; shift
bin=$(realpath "${1:?ordinary client}"); shift
out=$(realpath -m "${1:?new output}"); shift
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
if [[ $setname == long ]]; then (cd "$panel/long" && sha256sum --strict --quiet -c long.sha256); fi
mapfile -t fixed < <(awk '{print $2}' "$panel/fixed.sha256")
dir="$panel/$setname"
mkdir "$out"
mkdir "$out"/{exits,stderr,raw}
sha256sum "$bin" "${fixed[1]}" "${fixed[2]}" "$dir/reference.json" "$recipe/run-wick.sh" > "$out/runtime.sha256"
date -u +%FT%T.%NZ > "$out/start.utc"
export out bin dir MODEL="${fixed[1]}" CODEC="${fixed[2]}"
jq -r '.[].id' "$dir/reference.json" | xargs -P4 -I '{}' bash -c '
  id=$1; shift
  code=0
  "$bin" --discrete "$MODEL" --tokenizer "$CODEC" --protocol 2 --max-tokens 48 "$@" --script "$dir/scripts/$id.json" > "$out/raw/$id.json" 2> "$out/stderr/$id.txt" || code=$?
  echo "$code" > "$out/exits/$id.txt"
' _ '{}' "$@"
date -u +%FT%T.%NZ > "$out/end.utc"
while read -r id; do
  code=$(cat "$out/exits/$id.txt")
  if [[ $code == 0 ]]; then
    jq -ce --arg id "$id" --slurpfile ui "$dir/scripts/$id.json" '
      def validstop:
        (.reply_ids|length)<=48 and
        (if .stop=="eos" then .reply_ids[-1]==1 and (.reply_ids|map(select(.==1))|length)==1
         elif .stop=="max_tokens" then (.reply_ids|length)==48 and (.reply_ids|index(1))==null
         elif .stop=="reader_exhausted" then (.reply_ids|length)<48 and (.reply_ids|index(1))==null else false end);
      def continuous:
        .turns as $t|($t[0].prompt_ids+$t[0].reply_ids) as $prefix |
        if ($t|length)==2 then ($t[0].stop=="eos" and $t[1].prompt_ids[:($prefix|length)]==$prefix) else true end;
      if (.schema=="uor-r4.uor-chat-discrete-script/1" and
          .artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
          .tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
          .protocol=="uor-r4.literal-role-dialogue/2" and .requested_turns==2 and (.turns|length)>=1 and
          (.turns|length)<=2 and (.turns|all(.[];validstop)) and continuous and
          ([.turns[].user]==[$ui[0].turns[].user][: (.turns|length)]))
        then {id:$id,exit:0,record:.} else error("invalid ordinary transcript "+$id) end' "$out/raw/$id.json"
  else
    jq -nc --arg id "$id" --argjson code "$code" '{id:$id,exit:$code,record:null}'
  fi
done < <(jq -r '.[].id' "$dir/reference.json") > "$out/rows.jsonl"
(cd "$out" && sha256sum raw/*.json stderr/*.txt exits/*.txt rows.jsonl > raw.sha256)
