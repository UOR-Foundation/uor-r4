def names:"baseline","scope","job","both","correct","swapped";
def count(f):map(select(f))|length;
def hist:group_by(.)|map({val:.[0],n:length});
def phase($arm;$i):
 map(.owed as $owed|.arms[$arm][$i] as $p|$p.pending.reader_inference as $r|
 {right:($r!=null and $r.bit==$owed),wrong:($r!=null and $r.bit!=null and $r.bit!=$owed),abstain:($r!=null and $r.bit==null),
  candidate:($r!=null),yes:($r.bit==true),no:($r.bit==false),open:$p.opener_ok,two:$p.first_two,gate:($p.pending.opportunity!=null),
  branch:$p.branch_ok,exact:$p.exact,physical:$p.exact_physical,eos:($p.terminal=="eos")})|
 {n:length,recognized:(if first.candidate then count(.right) else null end),wrong_bit:(if first.candidate then count(.wrong) else null end),
 abstained:(if first.candidate then count(.abstain) else null end),yes:count(.yes),no:count(.no),
 open:count(.open),physical_two:count(.two),gate:count(.gate),branch:count(.branch),
 exact:count(.exact),physical_exact:count(.physical),eos:count(.eos)};
def summary:[names as $a|{arm:$a,initial:phase($a;0),returned:phase($a;-1),retried:count((.arms[$a]|length)>1),
 gained:count((.arms.baseline[-1].exact|not) and .arms[$a][-1].exact),lost:count(.arms.baseline[-1].exact and (.arms[$a][-1].exact|not))}];
def matched($gs):[names as $a|$gs|map(map(.arms[$a][-1]))|
 {arm:$a,n:length,all_exact:count(all(.[];.exact)),all_branch:count(all(.[];.branch_ok)),same_reply:count((map(.reply)|unique|length)==1)}];
group_by(.factor_block) as $blocks|group_by(.repeat_pair) as $intents|
if any($blocks[];length!=4 or first.factor_block==null or (map([.scope_wording,.job_wording])|unique|length)!=4 or
 (map([.gold,.owed,.order,.ending,.terminal_action,.repeat_wording,.location])|unique|length)!=1)
 or any($intents[];length!=2 or first.repeat_pair==null or (map(.owed)|unique|length)!=2 or
 (map([.scope_wording,.job_wording,.order,.ending,.terminal_action,.repeat_wording,.location])|unique|length)!=1)
 then error("factorial completeness or matching") else . end|
 {overall:summary,cells:[group_by([.scope_wording,.job_wording])[]|{scope:first.scope_wording,job:first.job_wording,results:summary}],
 by_location:[group_by(.location)[]|{location:first.location,results:summary}],
 by_family:[group_by(.repeat_wording)[]|{family:first.repeat_wording,results:summary}],
 by_intent:[group_by(.owed)[]|{owed:first.owed,results:summary}],
 intent_pairs:matched($intents),all_four:matched($blocks)}
