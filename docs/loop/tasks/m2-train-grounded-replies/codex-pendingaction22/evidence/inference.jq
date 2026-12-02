def hist:group_by(.)|map({value:.[0],n:length});
def classify($t;$owed): if $t.bit==null then "abstain" elif $t.bit==$owed then "right" else "wrong" end;
def summary:
 map(. as $r|.arms.inferred[-1] as $p|$p.pending as $t|.arms.correct[-1] as $c|.arms.baseline[-1] as $b|
 {id,order,owed,terminal_action,repeat_wording,wording,stratum,
  inferred:classify($t;$r.owed),predicted:$t.bit,inference:$t.inference.status,
  candidate_opportunity:$t.opportunity.branch,actual_order:$t.opportunity.order,correct_two:$p.first_two,
  exact:$p.exact,correct_bit_exact:$c.exact,baseline:$b.exact,first_wrong:$p.wrong,correct_bit_wrong:$c.wrong})|
 {n:length,classification:map([.owed,.predicted,.inference])|hist,
  by_order:group_by([.order,.owed,.terminal_action,.inferred])|map({order:first.order,owed:first.owed,terminal:first.terminal_action,
    inference:first.inferred,n:length,exact:map(select(.exact))|length,correct_bit_exact:map(select(.correct_bit_exact))|length}),
  differences:map([.inferred,.exact,.correct_bit_exact,.baseline])|hist,
  by_family:group_by([.repeat_wording,.owed])|map({wording:first.repeat_wording,owed:first.owed,n:length,
    state:map([.predicted,.inference])|hist,exact_vs_supplied:map([.exact,.correct_bit_exact])|hist})};
summary
