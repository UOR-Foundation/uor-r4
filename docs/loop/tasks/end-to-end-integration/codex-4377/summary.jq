# jq -n --slurpfile pairs grades/pairs.json --slurpfile cases cases/cases.jsonl -f summary.jq
def count(test): map(select(test)) | length;
def tally:
  {pairs:length, strict_pairs:count(.both_first_correct), exact_pairs:count(.both_exact),
   correct_stops:count(.stop.first_correct), correct_continuations:count(.continue.first_correct),
   exact_stops:count(.stop.exact), exact_continuations:count(.continue.exact),
   correct_action_pairs:count(.stop.elected=="eos" and .continue.elected=="advance" and .continue.authenticated),
   inverted_action_pairs:count(.stop.elected=="advance" and .continue.elected=="eos"),
   tied_head_rows:([.[]|(.stop,.continue)|select(.elected=="abstain")]|length),
   proper_direction:count(.delta!=null and .delta>0), wrong_direction:count(.delta!=null and .delta<0),
   zero_direction:count(.delta==0),
   ordered_but_not_separated:count(.delta!=null and .delta>0 and (.both_first_correct|not)),
   first_free_token_correct_then_error:count(.continue.first_correct and (.continue.exact|not)),
   stop_lost_at_release:count(.stop.first_wrong.offset==.stop.release_offset),
   continue_wrong_at_release:count(.continue.first_wrong.offset==.continue.release_offset)};
def by_arm: group_by(.arm)|map({key:.[0].arm,value:tally})|from_entries;
def small: {elected, effective, authenticated, first_correct, exact, release_offset, expected, emitted, first_wrong, stop};
($cases | group_by(.pair) | map(
  if length!=2 or .[0].prior_case_id!=.[1].prior_case_id or
     .[0].control_family!=.[1].control_family or .[0].affirmative_clause_first!=.[1].affirmative_clause_first
  then error("pair metadata") else .[0] end) | INDEX(.pair|tostring)) as $meta
| [ $pairs[0][] as $p | $meta[$p.pair|tostring] as $m | $p.arms[] |
   {pair:$p.pair,source:$m.prior_case_id,family:($m.control_family|join("/")),
    order:(if $m.affirmative_clause_first then "request_first" else "rejection_first" end),
    feature_words_changed:$p.feature_word_differences, carry_words_changed:$p.state_word_differences.after.carry,
    feature_l1:$p.feature_l1,arm,both_first_correct,both_exact,delta:.continue_minus_stop_advance_margin,
    stop_margin:.stop.distances.advance_margin,continue_margin:.continue.distances.advance_margin,
    stop:(.stop|small),continue:(.continue|small)} ] as $r
| if ($r|length)!=48 or ($meta|length)!=16 or
     ($r|group_by(.arm)|map(length)!=[16,16,16]) or
     ($r|group_by(.source,.family,.order)|length)!=16 then error("missing factorial cells") else
  {arms:($r|by_arm),
   by_order:($r|group_by(.order)|map({key:.[0].order,value:by_arm})|from_entries),
   by_family:($r|group_by(.family)|map({key:.[0].family,value:by_arm})|from_entries),
   by_source:($r|group_by(.source)|map({key:(.[0].source|tostring),value:by_arm})|from_entries),
   order_reverses_margin_sign:($r|map(select(.arm=="aligned"))|group_by(.source,.family)
      |count(length==2 and (.[0].delta*.[1].delta)<0)),
   unchanged_projected_inputs:($r|count(.arm=="aligned" and .feature_words_changed==0)),
   unchanged_complete_carry:($r|count(.arm=="aligned" and .carry_words_changed==0)),
   gate_passes:(($r|count(.arm=="aligned" and .both_first_correct and .stop.elected=="eos" and
                     .continue.elected=="advance" and .continue.authenticated))==16 and
                ($r|count(.arm=="exchanged" and .both_first_correct))<16),
   pair_details:$r}
  end
