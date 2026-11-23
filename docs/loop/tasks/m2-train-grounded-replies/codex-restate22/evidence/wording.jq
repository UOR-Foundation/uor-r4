def hist:group_by(.)|map({value:.[0],n:length});
def summarize:
 {n:length,bits:map([.owed,.bit,.recognition])|hist,native_correct_bit:map(select(.bit==.owed))|length,
  abstain:map(select(.bit==null))|length,wrong_bit:map(select(.bit!=null and .bit!=.owed))|length,
  outcomes:map([.native_exact,.correct_exact,.swapped_exact])|hist,
  opportunities:map([.physical_two,.native_branch,.correct_branch,.swapped_branch])|hist,
  exact_native:map(select(.native_exact))|length,exact_correct:map(select(.correct_exact))|length,exact_swapped:map(select(.swapped_exact))|length,
  native_moves:map([.native_wrong,.correct_wrong])|hist};
map(. as $r|.arms.native[-1] as $n|.arms.correct[-1] as $c|.arms.swapped[-1] as $s|
 {id,family:.repeat_wording,wording,order,owed,terminal_action,repeat_pair,wording_group,physical_two:$n.first_two,
  bit:$n.pending.bit,recognition:$n.pending.inference.status,at:$n.pending.opportunity.index,
  period_source:$n.pending.opportunity.second_period.source,native_consumption:$n.pending.opportunity.branch,
  correct_consumption:$c.pending.intervention.consumption,swapped_consumption:$s.pending.intervention.consumption,
  native_branch:$n.branch_ok,correct_branch:$c.branch_ok,swapped_branch:$s.branch_ok,
  native_exact:$n.exact,correct_exact:$c.exact,swapped_exact:$s.exact,native_wrong:$n.wrong,correct_wrong:$c.wrong,swapped_wrong:$s.wrong}) as $rows|
{overall:($rows|summarize),families:[$rows|group_by(.family)[]|{family:first.family,results:summarize}],
 intent_pairs:[$rows|group_by(.family)[]|{family:first.family,
  bits:(group_by(.repeat_pair)|map(sort_by(.owed)|map(.bit))|hist),
  both_exact:(group_by(.repeat_pair)|map([all(.[];.native_exact),all(.[];.correct_exact),all(.[];.swapped_exact)])|hist)}],
 examples:[$rows|group_by([.family,.owed,.order,.terminal_action,.native_exact,.correct_exact])[]|first]}
