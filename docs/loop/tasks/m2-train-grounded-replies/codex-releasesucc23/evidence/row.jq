def mismatch($actual;$gold):
  first(range(0;([$actual,$gold]|map(length)|max)) as $i |
    select($actual[$i]!=$gold[$i]) | [$i,$gold[$i],$actual[$i]]) // null;
def attempt($p;$g;$c;$addr;$input;$row):
  $p.role_handoff.pending_action as $a | $a.reader_inference as $rd |
  $rd.consumption.index as $i | (if $i!=null then $p.steps[$i-1] else null end) as $end |
  (if $i!=null then $p.steps[$i] else null end) as $s |
  (first($rd.locator.candidates[]? | select(.span==[$addr.start,$addr.end])) // null) as $cand |
  (if $g.gold==null then null else mismatch($p.reply;$g.gold) end) as $bad |
  (if $g.gold==null then null else $bad==null and $p.terminal=="eos" and $p.reply[-1]==1 end) as $exact |
  ([range(0;($p.reply|length)) as $j | select($p.reply[$j]==16) | $j]) as $periods |
  (if $exact!=true then $exact else
   all(range(0;($periods|length)); . as $k |
     (if $k==0 then 0 else $periods[$k-1]+1 end) as $start |
     (if $p.reply[$start]==2997 then "job" elif $p.reply[$start]==617 then "home" else null end) as $role |
     ($input[($role // "")+"_entry_start"]) as $lo |
     ($role!=null and $lo!=null and $p.reply[$start:($periods[$k]+1)]==$g[$role] and
       ($p.steps[($start+3):($periods[$k]+1)]|map(.source))==[range($lo;$lo+($g[$role]|length)-3)])) end) as $physical |
  if [$p.steps[].emitted]!=$p.reply or ($i!=null and ($a.opportunity.index!=$i or $end.emitted!=16 or $end.source!=$a.opportunity.second_period.source))
  then error("broken reply or release "+$row.id) else
  {i:$i, branch:$a.opportunity.branch, read:$rd.consumption.consumed_bit,
   applied:$cand.scope_gate.opening_tuple.applied_result, period:$end.source,
   form:$s.form,entry:$s.entry,source:$s.source,actual:$s.emitted,stock_source:$s.stock_source,
   stock_token:$s.stock_token,expected:(if $i!=null then $g.gold[$i] else null end),
   crossing:($i!=null and $s.form==123 and $end.source!=null and $s.source==$end.source+1
     and $s.source==$s.stock_source and $s.incoming_cursor==$end.source and $s.lookup_cursor==$end.source
     and $s.source==$c.clauses[0].spans.clause.token_range[0] and $s.emitted==$row.prompt[$s.source]),
   receipt:$a.release_successor,wrong:$bad,exact:$exact,physical:$physical,terminal:$p.terminal} end;
($refs[0]|INDEX(.id)) as $refs | ($conditions[0]|INDEX(.id)) as $conds |
($primary|INDEX(.id)) as $addresses | ($inputs[0].rows|INDEX(.id)) as $inputs |
.[] | . as $r | $refs[.id] as $g | $conds[.id] as $c | $inputs[.id] as $in |
if $g==null or $c==null or $in==null or $r.baseline.reply!=$r.baseline.passes[-1].reply then error("bad join "+.id) else
{id,arm:$arm,block:$c.block_id,cohort:(if $c.preserved_successor then "preserved_successor" else $c.condition end),sign:$c.requested_action,outcome:$c.expected_outcome,stop:$g.terminal_action,
 order:$g.role_order,determinate:($g.gold!=null),origin:$c.clauses[0].activity,
 first_clause:$c.clauses[0].spans.clause.token_range[0],job:$in.job_entry_start,home:$in.home_entry_start,
 passes:[$r.baseline.passes[] | attempt(.;$g;$c;$addresses[$r.id];$in;$r)]} end
