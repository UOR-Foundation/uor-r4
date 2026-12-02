def hist: group_by(.)|map({value:.[0],n:length});
def counts: {n:length,status:map(.status)|hist,fallback:map(select(.fallback))|length,
  fully_assigned:map(select(.assigned))|length,selected_requested:map(select(.right))|length,
  opener_correct:map(select(.opener))|length,actual_row:map([.form,.token])|hist,
  relations:map(.relations)|hist};
[.[] as $r|($r.order|split("_")[0]) as $requested|
 ("bound","correct","swapped") as $a|$r.arms[$a]|to_entries[]|.key as $pass|.value as $p|
 $p.slot_trace as $s|$p.opening_winner as $w|
 if $s==null or $w.token!=$p.opening.emitted then error("missing binding or opening receipt "+$r.id) else . end|
 {id:$r.id,arm:$a,pass:$pass,wording:$r.wording,order:$r.order,mention:$r.mention_first,
  status:$s.status,fallback:$s.fallback,assigned:($s.bindings!=null and ($s.bindings|length)==2),
  right:($s.effective_first==$requested),opener:$p.opener_ok,form:$w.form,token:$w.token,
  relations:([$s.evidence[].relation]|unique)}] as $all|
 {initial:[$all|map(select(.pass==0))|group_by(.arm)[]|{arm:first.arm,results:counts}],
  attempts:[$all|group_by(.arm)[]|{arm:first.arm,results:counts}],
  wording:[$all|map(select(.pass==0 and .arm=="bound"))|group_by([.wording,.order,.mention])[]|
  {wording:first.wording,order:first.order,mention:first.mention,results:counts}]}
