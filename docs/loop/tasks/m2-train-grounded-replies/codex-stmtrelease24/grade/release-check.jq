def need($q;$m):if $q then . else error($m) end;
def ix:.rows|INDEX(.id);
def called($p):$p.release_receipts//[];
def rawseq($p):[($p.steps//[])[]|.raw];
($native[0]|ix) as $b|($gold[0]|ix) as $g|($swap[0]|ix) as $s|
($pending[0]|ix) as $a|($opposite[0]|ix) as $o|
[.rows[]|select(.reached)|. as $w|.id as $id|$b[$id] as $base|($w.first_period+1) as $j|
 need($a[$id].pending==$w.pending and $o[$id].pending==(if $w.pending=="stop" then "home" else "stop" end);
  "bad pending swap "+$id)|
 [[$g[$id],$a[$id].pending],[$s[$id],$o[$id].pending]]|map(.[0] as $x|.[1] as $state|
 need($x.role==$base.role and $x.span==$base.span and $x.reader==$base.reader and
   (rawseq($x.passes[0])[:$j]==rawseq($base.passes[0])[:$j]);
   "changed first-pass source, role, or pre-release prefix "+$id)|
 need(all($x.passes[];(called(.)|length)<=1);"duplicate release receipt "+$id)|
 [$x.passes|to_entries[]|.key as $n|.value as $p|called($p)[] as $t|
 need($t.index==$j and $t.period_index==$j-1 and $t.period_source==$w.sources.job.period and
     $t.first_role==$x.role and $t.pending==$state and
     $t.desired_token==(if $state=="stop" then 1 else 617 end) and
     ($t.status!="selected" or $p.reply[$j]==$t.desired_token) and
     all(range(3;$j);. as $k|$p.steps[$k].source==$w.copy[$k] and $p.steps[$k].emitted==$w.expected[$k]) and
     $p.reply[:$j]==$w.expected[:$j]; "receipt before verified first period or wrong action "+$id)|
 {attempt:$n,index:$t.index,period_source:$t.period_source,status:$t.status,lookup:$t.lookup,form:$t.selected_key.form,
  slot:$t.selected_slot,count:$t.selected_count,emitted:$p.reply[$j],source:$p.steps[$j].source}] as $receipt|
 {state:$state,receipts:$receipt,first_prefix_equal:true,
  passes:($x.passes|length),retained_receipts:($receipt|map(select(.attempt==($x.passes|length)-1)))}) as $out|
 {id:$id,pair:$w.pair,truth:$w.pending,boundary:$j,correct:$out[0],swapped:$out[1]}]
