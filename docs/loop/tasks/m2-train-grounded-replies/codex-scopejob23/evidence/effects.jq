def hist:group_by(.)|map({val:.[0],n:length});
def names:"baseline","scope","job","both";
def classify($p):
 if $p.exact then "exact" elif ($p.first_two|not) then "first two"
 elif ($p.branch_ok|not) then "second-period branch"
 elif $p.wrong[1:]==[2097,null] and $p.terminal_detail.next[0].emitted==617 and $p.terminal_detail.index+1==$p.wrong[0] then "terminal home successor"
 else "later" end;
def delta($a;$b):
 [ .[]|.arms[$a][-1] as $x|.arms[$b][-1] as $y|
 {id,family:.repeat_wording,scope:.scope_wording,job:.job_wording,location,owed,order,terminal_action,
  from:$x.wrong,to:$y.wrong,old_stage:classify($x),new_stage:classify($y),bit:$x.pending.reader_inference.bit,nextbit:$y.pending.reader_inference.bit,
  moved:(if $x.exact and $y.exact then "both exact" elif $x.exact then "loss" elif $y.exact then "recovered"
  elif $x.wrong==$y.wrong then "unchanged" elif $x.wrong[0]<$y.wrong[0] then "later" elif $x.wrong[0]>$y.wrong[0] then "earlier" else "different token" end)}] |
 {from:$a,to:$b,changes:map(.moved)|hist,stages:map([.old_stage,.new_stage])|hist,errors:map([.from,.to])|hist,
 examples:group_by([.moved,.old_stage,.new_stage,.owed,.scope,.job])|map(first)};
def categories:
 {n:length,known:map(.read)|hist,exact:map(.pass)|hist,branch:map(.branch)|hist,status:map(.statuses)|hist,
  bit_recoveries_by_intent:map([.owed,.read])|hist};
. as $all|map(. as $r|{scope:.scope_wording,job:.job_wording,location,owed,family:.repeat_wording,
  read:[names as $a|.arms[$a][-1].pending.reader_inference.bit==$r.owed],pass:[names as $a|.arms[$a][-1].exact],
  branch:[names as $a|.arms[$a][-1].branch_ok],statuses:[names as $a|.arms[$a][-1].pending.reader_inference.status]}) as $bits|
 {arm_order:[names],overall:($bits|categories),
 cells:[$bits|group_by([.scope,.job])[]|{scope:first.scope,job:first.job,results:categories}],
 strata:[$bits|group_by([.scope,.job,.location,.family])[]|{scope:first.scope,job:first.job,location:first.location,family:first.family,results:categories}],
 moves:[["baseline","scope"],["baseline","job"],["baseline","both"],["scope","both"],["job","both"],["both","correct"],["baseline","swapped"]]|map(. as [$a,$b]|$all|delta($a;$b))}
