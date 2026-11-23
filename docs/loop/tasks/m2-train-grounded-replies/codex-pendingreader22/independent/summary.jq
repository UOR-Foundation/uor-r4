def n($rows;filter): [$rows[]|select(filter)]|length;
def phases: [0,-1];
def summarize($rows;$a;$i):
  [$rows[] | {owed,phase:.arms[$a][$i]}] as $p |
  {cases:($p|length),opening_correct:n($p;.phase.opener_ok),two_physical:n($p;.phase.first_two),
   gate:n($p;.phase.pending.opportunity!=null),
   parsed:n($p;.phase.pending.effective!=null),
   parsed_correct:n($p;.phase.pending.effective==.owed),
   parsed_wrong:n($p;.phase.pending.effective!=null and .phase.pending.effective!=.owed),
   abstention:n($p;.phase.pending.effective==null),
   consumed:n($p;.phase.pending.opportunity!=null and .phase.pending.effective!=null),
   consumed_correct:n($p;.phase.pending.opportunity!=null and .phase.pending.effective==.owed),
   fallback:n($p;.phase.pending.opportunity.branch=="native_fallback"),
   fallback_branch_correct:n($p;.phase.pending.opportunity.branch=="native_fallback" and .phase.branch_ok),
   right_branch:n($p;.phase.branch_ok),eos:n($p;.phase.terminal=="eos"),
   exact:n($p;.phase.exact),exact_physical:n($p;.phase.exact_physical),retry:n($p;.phase.retry),
   missing_at_first_divergence:n($p;.phase.wrong!=null and .phase.wrong[2]==null)};
def pairs($rows;$a;$i):
  ($rows|group_by(.repeat_pair)) as $intent |
  ($rows|group_by(.wording_group)) as $wording |
  ($rows|group_by(.variant_pair)|map(select(.[0].variant_pair!=null))) as $variants |
  {intent_pairs_both_branch:n($intent; all(.[];.arms[$a][$i].branch_ok)),
   intent_pairs_both_physical:n($intent; all(.[];.arms[$a][$i].exact_physical)),
   intent_pairs_identical_reply:n($intent; (map(.arms[$a][$i].reply)|unique|length)==1),
   wording_sets_all_branch:n($wording; all(.[];.arms[$a][$i].branch_ok)),
   wording_sets_all_physical:n($wording; all(.[];.arms[$a][$i].exact_physical)),
   wording_sets_same_reply:n($wording; (map(.arms[$a][$i].reply)|unique|length)==1),
   variant_twins_both_branch:n($variants; all(.[];.arms[$a][$i].branch_ok)),
   variant_twins_both_physical:n($variants; all(.[];.arms[$a][$i].exact_physical)),
   variant_twins_same_reply:n($variants; (map(.arms[$a][$i].reply)|unique|length)==1),
   regained:n($rows;.arms.native[$i].exact_physical==false and .arms[$a][$i].exact_physical),
   lost:n($rows;.arms.native[$i].exact_physical and .arms[$a][$i].exact_physical==false),
   same_correct_reply:n($rows;.arms.correct[$i].reply==.arms[$a][$i].reply)};
def errors($rows;$i):
  $rows|group_by([.arms.native[$i].wrong,.arms.reader[$i].wrong,.arms.correct[$i].wrong,
                  .arms.reader[$i].pending.opportunity.branch,.order,.terminal_action,.owed]) |
  map({native:first.arms.native[$i].wrong,reader:first.arms.reader[$i].wrong,correct:first.arms.correct[$i].wrong,
       branch:first.arms.reader[$i].pending.opportunity.branch,
       order:first.order,terminal_action:first.terminal_action,owed:first.owed,n:length});
. as $rows |
($rows[0].arms|keys) as $arms |
{cases:length,ordinary:{eos:n($rows;.ordinary_eos),exact:n($rows;.ordinary_exact)},
 phases:(phases|map(. as $i|
   {phase:(if $i==0 then "initial" else "returned" end),
    overall:[$arms[] as $a|{arm:$a}+summarize($rows;$a;$i)],
    matched:[$arms[] as $a|{arm:$a}+pairs($rows;$a;$i)],
    cells:($rows|group_by([.repeat_wording,.variant,.order,.owed,.terminal_action])|
      map(. as $g | {cell:(.[0]|{repeat_wording,variant,order,owed,terminal_action}),
        arms:[$arms[] as $a|{arm:$a}+summarize($g;$a;$i)]})),
    wording:($rows|group_by([.repeat_wording,.variant])|map(. as $g|{
      cell:(.[0]|{repeat_wording,variant}),arms:[$arms[] as $a|{arm:$a}+summarize($g;$a;$i)]})),
    reader_inference:($rows|group_by([.repeat_wording,.variant,.owed,.arms.reader[$i].pending.effective,.arms.reader[$i].pending.reader_inference.status])|
      map({wording:first.repeat_wording,variant:first.variant,owed:first.owed,bit:first.arms.reader[$i].pending.effective,
           status:first.arms.reader[$i].pending.reader_inference.status,n:length})),
    movement:errors($rows;$i)
   }))}
