#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?sealed panel}")
out=$(realpath -m "${2:?new control output}")
recipe=$(realpath "$(dirname "$0")")
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
mkdir "$out"
cd "$out"

jq -n '[
 {id:"finite-check",pair:"finite-check",cohort:"control",role:"job",wording:"synthetic",
  turns:["A","B"],first_prompt:[0,98],second_suffix:[77,78,435,91,92,16,0,91,73,16],
  expected:[2997,1541,435,91,92,16,1],
  units:[{role:"job",value:"fiction",output_start:0,opener:[2997,1541,435],
          body:[91,92,16],source_start:3,source_period:5,decoy_offsets:[7]}]}]' > reference.json

for arm in good early missing decoy extra; do
    jq -c --arg arm "$arm" '
      def steps($ids):
        [range(0; $ids|length) as $i | {words:([range(0; 21)|0]+[
          (if $arm=="decoy" and $i==3 then 11 else $i+4 end),$ids[$i]])}];
      .[0] as $r |
      (if $arm=="early" then $r.expected[:3]+[1]
       elif $arm=="missing" then $r.expected[:-1]
       elif $arm=="extra" then $r.expected+[1]
       else $r.expected end) as $ids |
      {id:$r.id,exit:0,record:{
       schema:"uor-r4.uor-chat-discrete-script/1",
       artifact_sha256:"2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302",
       tokenizer_sha256:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
       question_reader_sha256:"9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b",
       protocol:"uor-r4.literal-role-dialogue/2",requested_turns:2,
       completed_turns:(if $arm=="missing" then 1 else 2 end),
       turns:[
        {user:$r.turns[0], prompt_ids:$r.first_prompt, reply_ids:[617,1],stop:"eos",
         question_reader_trace:{first:steps([617,1])}},
        {user:$r.turns[1], prompt_ids:($r.first_prompt+[617,1]+$r.second_suffix),
         reply_ids:$ids,stop:(if $arm=="missing" then "reader_exhausted" else "eos" end),
         question_reader_trace:{first:steps($ids)}}]}}' reference.json > "$arm.jsonl"
done

grade() {
    jq -en --argjson test false --slurpfile reference reference.json \
        --slurpfile baseline "$1.jsonl" --slurpfile role early.jsonl \
        --slurpfile cursor missing.jsonl --slurpfile combined decoy.jsonl -f "$recipe/grade.jq"
}
grade good > rows.json
jq -ef "$recipe/summarize.jq" rows.json > summary.json
jq -e '.[0] | {
    exact_gold:(.baseline.returned.exact and .baseline.returned.units[0].through_period),
    early_eos:(.role_only.returned.first_wrong == {offset:3,expected:91,actual:1,reason:"early_eos"}),
    missing_eos:(.cursor_only.returned.first_wrong == {offset:6,expected:1,actual:null,reason:"missing"}),
    false_source_despite_exact_output:(.combined.returned.exact and
      (.combined.returned.units[0] |
       .equal_id_wrong_address and .named_decoy and .false_transfer and (.through_period|not)))
  } | if all(.[]; .==true) then . else error(tostring) end' rows.json > checks.json
if grade extra > extra.out 2> extra.err; then
    echo "Expected malformed double EOS to fail transcript validation" >&2
    exit 1
fi
rg -q -F "invalid ordinary transcript: finite-check" extra.err
sha256sum "$recipe/grade.jq" "$recipe/summarize.jq" "$panel/freeze.sha256" ./* > checks.sha256
