def n(test): map(select(test))|length;
def counts: sort|group_by(.)|map({value:.[0],count:length});
def compare:
  {issued:length, same_earlier_model_reply:n(.anchor.earlier_reply==.arm.earlier_reply
      and .anchor.earlier_stop==.arm.earlier_stop),
   first_exact_gains:n((.anchor.first.exact|not) and .arm.first.exact),
   first_exact_losses:n(.anchor.first.exact and (.arm.first.exact|not)),
   retained_exact_gains:n((.anchor.returned.exact|not) and .arm.returned.exact),
   retained_exact_losses:n(.anchor.returned.exact and (.arm.returned.exact|not)),
   lost_legitimate_stop:n(.completion=="stop" and .anchor.returned.exact and (.arm.returned.exact|not)),
   same_tokens_first:n(.anchor.first.ids==.arm.first.ids and .anchor.first.stop==.arm.first.stop),
   same_tokens_returned:n(.anchor.returned.ids==.arm.returned.ids and .anchor.returned.stop==.arm.returned.stop),
   retained_error_movement:([.[] |
     if .anchor.returned.exact and .arm.returned.exact then "kept_exact"
     elif .anchor.returned.exact then "regressed"
     elif .arm.returned.exact then "became_exact"
     elif .arm.returned.first_wrong.offset > .anchor.returned.first_wrong.offset then "later"
     elif .arm.returned.first_wrong.offset < .anchor.returned.first_wrong.offset then "earlier"
     else "same_offset" end] | counts)};
($baseline[0]|INDEX(.id)) as $old |
if (map(.id)|sort)!=($baseline[0]|map(.id)|sort) then error("comparison inventory mismatch")
else
  map(. as $row | {id, horizon, completion, arm:.grade, anchor:$old[$row.id].grade}) as $joined |
  ($joined|{overall:compare, by_horizon:(group_by(.horizon)|map({horizon:.[0].horizon}+compare)),
      by_horizon_and_completion:(group_by([.horizon,.completion])|
        map({horizon:.[0].horizon,completion:.[0].completion}+compare)),
      changed_rows:[.[] | select(.anchor.returned.exact!=.arm.returned.exact) |
        {id,horizon,completion,anchor_exact:.anchor.returned.exact,arm_exact:.arm.returned.exact}]})
end
