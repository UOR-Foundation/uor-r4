def digest($n): ("0" * 63) + ($n|tostring);
def cells:
  [range(8) | . as $i |
    (if $i < 4 then 33 else 120 end) as $pair |
    (if ($i % 4) < 2 then "A" else "B" end) as $passage |
    (if ($i % 2) == 0 then "A" else "B" end) as $history |
    {pair:$pair,passage:$passage,history:$history, prefix:[0,($i+11)],
     a_id:128,b_id:192}];
cells as $prompts |
{
  perm:[range(4096)],
  prompts:$prompts,
  intake:[{rows:[$prompts | to_entries[] | .key as $i | .value |
    {pair,passage,history,length:2,prefix_u16le_sha256:digest($i),
     final_question_sha256:digest(8), article_sha256:digest(if .passage == "A" then 0 else 1 end),
     first_question_sha256:digest(if .history == "A" then 2 else 3 end)}]}],
  provenance:[{checkpoint_step:3334,artifact_sha256:digest(8),gpu:"NVIDIA GeForce RTX 4090",prompts:8,
    native_transition_matches:8,blind_sham_matches:8,elected_diagnostic_transition_matches:8}],
  tape:[$prompts[] | select(.passage == .history)] | map(. + {id:((if .pair == 33 then 0 else 2 end) +
    (if .passage == "A" then 1 else 2 end)),expected:(if .passage == "A" then [128] else [192] end)}),
  rows:[$prompts | to_entries[] | .key as $i | .value |
    ([10,4,-1,2][$i%4]) as $delta |
    {pair,passage,history,prefix_tokens:2,prefix_u16le_sha256:digest($i),native_transition_sha256:digest($i),
     raw_coarse_q15:([0,0,(20+$delta),20,50,50]+[range(58)|0]),
     raw_elected_fine_q15:([10,10]+[range(62)|0]),
     elected_coarse_cell:4,elected_fine_slot:0,actual_opening_id:256,coarse_tied_maxima:[4,5],
     strongest_third:{group:4,score_q15:50,tied_groups:[4,5]},
     a_opening:{token:128,group:2,score_q15:(20+$delta)},b_opening:{token:192,group:3,score_q15:20},
     a_minus_b_q15:$delta,checkpoint_step:3334,checkpoint_sha256:digest(8),blind_sham_match:true,
     native_transition_match:true,elected_diagnostic_transition_match:true}]
}
