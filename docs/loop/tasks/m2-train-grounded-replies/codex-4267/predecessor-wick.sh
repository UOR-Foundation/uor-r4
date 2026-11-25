#!/usr/bin/env bash
set -euo pipefail
previous=$(realpath "${1:?previous Wick measurement}")
archive=$(realpath "${2:?sealed previous archive}")/payload
out=$(realpath -m "${3:?new output directory}")
mkdir "$out"
binary="$archive/bin/uor-chat-role-action-final"
model="$previous/trained/joint.d11"
codec="$archive/portable/tokenizer.json"
test "$(sha256sum "$model" | cut -d' ' -f1)" = 0cb1cfa3560f20b5b02a4421dbc125bb15701897ed1cacaa9c1e1549e4743cd1
test "$(sha256sum "$binary" | cut -d' ' -f1)" = abbf1725677aca8fbd0bf590c2970ff622ff4397fc8a2ccd2ffc34a767fce09e
test "$(sha256sum "$codec" | cut -d' ' -f1)" = a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
held="$archive/panel/frozen-v2/held"
regress="$archive/panel/frozen-v2/regress"
for id in ba41a31dcbca58199a921e4b3598d0d21b454671dbbf21b96146565a0a00088d 2c1f15f0776c442e5a53edb94af35f02b7e18d5af37b956df439260fbdfa0ffd prior-290908d3582d44d6d1606e944c1552af2d3374608eef30680879172e5bb0cb45; do
    cohort=held
    input="$held"
    if [[ "$id" == prior-* ]]; then cohort=regress; input="$regress"; fi
    "$binary" --discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48 --question-reader-trace \
        --script "$input/scripts/$id.json" >"$out/$id.json" 2>"$out/$id.stderr"
    cmp "$out/$id.json" "$archive/raw/joint/$cohort/trace/$id.json"
    cmp "$out/$id.stderr" "$archive/raw/joint/$cohort/trace/$id.stderr"
done
probe="$previous/diagnosis/selector-probe"
"$probe/selector_probe" "$model" "$probe/fixture.json" "$probe/train-key-map.json" >"$out/release.json"
cmp "$out/release.json" "$probe/result.json"
jq -en --slurpfile refs "$held/reference.json" --slurpfile stop "$out/ba41a31dcbca58199a921e4b3598d0d21b454671dbbf21b96146565a0a00088d.json" \
    --slurpfile more "$out/2c1f15f0776c442e5a53edb94af35f02b7e18d5af37b956df439260fbdfa0ffd.json" \
    --slurpfile past "$out/prior-290908d3582d44d6d1606e944c1552af2d3374608eef30680879172e5bb0cb45.json" \
    --slurpfile check "$out/release.json" '
  ($refs[0] | map(select(.pair=="held-0-0-postcards-job-home")) | INDEX(.completion)) as $r |
  $stop[0].turns[1] as $s | $more[0].turns[1] as $m | $past[0] as $p |
  [$s.role_action_trace.steps[]|select(.candidate.action.kind==2)|[.candidate.source,.candidate.period]] as $spans |
  if $spans==[[37,44],[53,60],[37,44],[53,60]] and $r.stop.expected[33]==1 and $s.reply_ids[33]==617 and
    $s.reply_ids[:33]==$r.stop.expected[:33] and $m.reply_ids==$r.home.expected and $m.stop=="eos" and
    $p.requested_turns==2 and ($p.turns|length)==1 and $p.completed_turns==0 and $p.turns[0].stop=="reader_exhausted" and
    $check[0].announcement_job_3.token_id==1 and $check[0].bulletin_job_4.token_id==617
  then {schema:"uor-r4.admission-phase-predecessor/1",artifact:$stop[0].artifact_sha256,
    trace_comparisons:3,original_user_spans:$spans,stop_error:{offset:33,expected:1,actual:617},
    continuation_exact_through_eos:true,prior_fact_turn:{requested:$p.requested_turns,issued:($p.turns|length),completed:$p.completed_turns,
    stop:$p.turns[0].stop,text:$p.turns[0].reply_text},supplied_key_probe:
    {release:$check[0].capture_release_offset,stop:$check[0].announcement_job_3.token_id,continue:$check[0].bulletin_job_4.token_id}}
  else error("previous positive or negative control failed") end' > "$out/receipt.json"
(cd "$out" && sha256sum *.json *.stderr > SHA256SUMS)
