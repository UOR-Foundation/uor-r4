# Compare saved teacher rows. Inputs are masked and exposed from the same seed.
# Both arms have the reference prefix, so an absent source gives the same slots.
def identity: [.turn_id,.turn,.step,.target,.prefix_len,.source_route,.source_carry,
  .evaluation.carry_code,.evaluation.gold_prior_q48,.evaluation.frozen_token];
def counts: {positions:length,
  different_winners:map(select(.masked!=.exposed))|length,
  exposed_only_correct:map(select(.exposed==.target and .masked!=.target))|length,
  masked_only_correct:map(select(.masked==.target and .exposed!=.target))|length};
if ($masked|length)!=670 or ($exposed|length)!=670 then error("incomplete matched seed") else . end
| [range(670) as $i | $masked[$i] as $m | $exposed[$i] as $x |
   if ($m|identity)!=($x|identity) or $m.step!=$i or $m.evaluation.applied_carry!=$m.evaluation.carry_code
      then error("unmatched reference prefix, route or prior")
   elif $x.source_route!=1 and ($x.evaluation.applied_carry!=$x.evaluation.carry_code
     or $x.evaluation.gold_addresses!=$m.evaluation.gold_addresses)
      then error("unaddressed source changed carry or slots")
   else {source_addressed:($x.source_route==1), turn:$x.turn, target:$x.target,
         masked:$m.evaluation.token, exposed:$x.evaluation.token} end]
| group_by(.source_addressed)
| map({source_addressed:.[0].source_addressed, turns:([.[].turn]|unique|length),
       all:counts, opening:(group_by(.turn)|map(first)|counts),
       eos:(map(select(.target==1))|counts)})
