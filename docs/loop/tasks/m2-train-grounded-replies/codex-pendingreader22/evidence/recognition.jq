def hist:group_by(.)|map({value:.[0],n:length});
def count(f):map(select(f))|length;
def measure: {n:length,decisions:map([.owed,.old,.new,.status])|hist,
 native_right:count(.old==.owed),reader_right:count(.new==.owed),reader_wrong:count(.new!=null and .new!=.owed),
 abstain:count(.new==null),native_branch:count(.native_branch),reader_branch:count(.reader_branch),
 native_exact:count(.native_exact),reader_exact:count(.reader_exact),correct_exact:count(.correct_exact),
 reader_matches_correct:count(.matches_correct),native_to_reader:map([.native_wrong,.reader_wrong_token])|hist};
($manifest[0]|INDEX(.id)) as $m|
map(.arms.native[-1] as $n|.arms.reader[-1] as $p|.arms.correct[-1] as $c|
 {id,family:.repeat_wording,variant,repeat_pair,variant_pair,wording_group,owed,order,terminal_action,
 phrase:$m[.id].repeat_instruction,old:$p.pending.bit,new:$p.pending.reader_inference.bit,status:$p.pending.reader_inference.status,
  native_branch:$n.branch_ok,reader_branch:$p.branch_ok,native_exact:$n.exact,reader_exact:$p.exact,correct_exact:$c.exact,
  matches_correct:($p.reply==$c.reply and $p.terminal==$c.terminal),
  native_wrong:$n.wrong,reader_wrong_token:$p.wrong,correct_wrong:$c.wrong,swapped_wrong:.arms.swapped[-1].wrong,
  release:$p.pending.opportunity.second_period,consumption:$p.pending.reader_inference.consumption}) as $rows|
 {overall:($rows|measure),cells:[$rows|group_by([.family,.variant])[]|{family:first.family,variant:first.variant,results:measure}],
 pairs:[$rows|group_by([.family,.variant])[]|{family:first.family,variant:first.variant,bits:(group_by(.repeat_pair)|map(sort_by(.owed)|map(.new))|hist)}],
 examples:[$rows|group_by([.family,.variant,.order,.terminal_action,.owed,.native_exact,.reader_exact])[]|first]}
