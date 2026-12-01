#!/usr/bin/env bash
set -euo pipefail
# Finite scoring fixtures from sealed target tapes. This does not run a model.
[[ $# == 3 ]] || { echo 'usage: check-grader.sh PANEL_BINARY PANEL NEW_OUTPUT' >&2; exit 2; }
binary=$1
panel=$2
out=$3
mkdir "$out"
for arm in frozen single crossed fact_insensitive; do
  dir=$out/$arm
  mkdir "$dir"
  jq --arg arm "$arm" '{schema:"uor-r4.butterfly-v4-chat/1",dialogue_protocol:2,
    tokenizer_sha256,bos_id:0,eos_id:1,vocab_size:4096,checkpoint_sha256:$arm}' "$panel/projection.json" > "$dir/manifest.json"
  jq -cn --arg arm "$arm" --slurpfile p "$panel/projection.json" --slurpfile t "$panel/truth.json" '
    $t[0].rows[]| . as $r | $p[0].rows[$r.id].prefix|length as $n |
    (if $arm=="frozen" then [1] elif $arm=="fact_insensitive" and $r.facts=="swapped" then $r.opposite_target elif $arm=="single" then ($r.opposite_target // $r.target) else $r.target end) as $out |
    (if ($out|length)>32 then $out[:32] else $out end) as $emitted |
    {id:$r.id,prefix_u16le_sha256:$r.prefix_u16le_sha256,emitted:$emitted,
     stop:(if $emitted[-1]==1 then "eos" else "cap" end),
     state_boundaries:[range(0; (if $emitted[-1]==1 then ($emitted|length) else ($emitted|length)+1 end))|{tokens_seen:($n+.)}]}' > "$dir/capture.jsonl"
done
"$binary" "$panel" 32 "$out/frozen" "$out/single" "$out/crossed" "$out/grade.json"
"$binary" "$panel" 32 "$out/frozen" "$out/fact_insensitive" "$out/crossed" "$out/invariance.json"
jq -e '([.arms[1].fact_pairs[] | select(.original_exact)]|length)==28
  and ([.arms[1].fact_pairs[] | select(.both_exact_through_eos or .both_discriminating_prefixes)]|length)==0' "$out/invariance.json" >/dev/null
jq -e '[.arms[]|[.fact_pairs[]|select(.both_exact_through_eos)]|length]==[0,0,28]
  and [.arms[]|[.fact_pairs[]|select(.both_discriminating_prefixes)]|length]==[0,0,28]
  and ([.arms[1].rows[]|select(.cohort!="guard" and .follows_opposite_exactly)]|length)==56
  and ([.arms[1].rows[]|select((.passage=="date" or .passage=="fresh_date") and .measure.first_wrong.index==3)]|length)==28' "$out/grade.json" >/dev/null
