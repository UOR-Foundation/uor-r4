# jq -es -f opening-decomposition.jq endpoint/eval/rows.jsonl
def demand($ok; $why): if $ok then . else error($why) end;
def absword: if . < 0 then -. else . end;
def near_mid: sort | {lower:.[(length-1)/2|floor],upper:.[length/2|floor]};
def summarize:

 {pairs:length, positive_source_interaction:map(select(.interaction>0))|length,
  sum_satisfies_training_margin:map(select(.interaction>=256))|length,
  sum_satisfied_with_losing_side:map(select(.interaction>=256 and .min_gap<0))|length,
  sum_satisfied_with_tied_worst_side:map(select(.interaction>=256 and .min_gap==0))|length,
  both_strictly_beat_partner:map(select(.min_gap>0))|length,
  both_meet_individual_margin:map(select(.min_gap>=256))|length,
  both_fine_winners_if_gold_groups_supplied:map(select(.both_fine))|length,
  pair_specific_coarse_offsets_can_recover_both_first_ids:
    map(select(.both_fine and .interaction>=1))|length,
  both_groups_elected:map(select(.groups==2))|length,
  both_first_ids_emitted:map(select(.first==2))|length,
  both_groups_elected_but_missing_a_fine_win:map(select(.groups==2 and .first<2))|length,
  median_interaction_q15:map(.interaction)|near_mid,
  median_absolute_twice_bias_q15:map(.twice_bias|absword)|near_mid,
  median_weaker_gap_q15:map(.min_gap)|near_mid};
demand(length==178; "requires fully evaluated TRAIN endpoint") |
 [range(0;length;2) as $i | .[$i:$i+2] |
   . as [$a,$b] |
   demand($a.side=="A" and $b.side=="B" and $a.pair==$b.pair and
     $a.id==($i+1) and $b.id==($i+2) and $a.family_sha256==$b.family_sha256 and
     $a.top_family==$b.top_family and $a.gold_group==$b.partner_group and
     $b.gold_group==$a.partner_group and $a.gold_group!=$b.gold_group and
     all(.[]; .pair_stage=="coarse" and
       (.raw_coarse_q15[.gold_group]-.raw_coarse_q15[.partner_group])==.gold_minus_partner_q15 and
       (.gold_fine.target|type)=="number" and (.gold_fine.winner|type)=="number" and
       .gold_group_admitted==(.elected_group==.gold_group) and
       .first_id_match==(.gold_opening_id==.actual_opening_id)); "source or election mismatch") |
   ($a.gold_minus_partner_q15+$b.gold_minus_partner_q15) as $interaction |
   ($a.gold_minus_partner_q15-$b.gold_minus_partner_q15) as $twice_bias |
   (map(.gold_minus_partner_q15)|min) as $weaker |
   demand(($interaction-($twice_bias|absword))==2*$weaker; "contrast decomposition mismatch") |
   {top:$a.top_family,interaction:$interaction,twice_bias:$twice_bias,min_gap:$weaker,
    both_fine:all(.[]; .gold_fine.target==.gold_fine.winner),
    groups:map(select(.gold_group_admitted))|length,first:map(select(.first_id_match))|length}] |
 {schema:"uor-matched-human-opening-contrast/1",all:summarize,
  largest_family:(map(select(.top))|summarize),other_families:(map(select(.top|not))|summarize)}
