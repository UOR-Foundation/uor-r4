def require($ok;$why):if $ok then . else error($why) end;
def step: if .==null then null else {index,action,source,emitted,form,form_index,incoming_cursor,lookup_cursor} end;
($summary[0]|INDEX(.id)) as $by|
map(. as $r|$by[.id] as $b|select($b!=null)|.baseline.passes as $ps|($ps|length) as $n|
 require(($n==1 or $n==2) and (.baseline.reply==$ps[-1].reply) and ($ps[-1].discarded==false)
    and $ps[0].discarded==($n==2) and $ps[0].unresolved_missed==($n==2)
    and all($ps[];.unresolved_missed==any(.miss_events[];.resolution=="unresolved"));"actual retry or retained mismatch")|
 {id,pair:$b.pair,ending:$b.ending,intent:$b.intent,wording:$b.wording,
  passes:[range(0;$n) as $i|$ps[$i] as $p|$b.passes[$i] as $s|
   {exact:$s.exact,terminal:$s.terminal,wrong:($s.first_wrong|if .==null then null else {index,expected,actual,relative,source:.step.source,action:.step.action} end),
    reply:$p.reply,form_step:($p.steps[1]|step),is_source:$s.is_source,entry:$s.value.source,
    old_entry:$p.copy_evidence.entry.outcome,old_advances:[$p.copy_evidence.advance[]?.outcome],
    copy_mode:$p.job_copy.mode,physical_reads:[$p.job_copy.reads[]?|{index,source,token}],release:$p.job_copy.release,
    events:[$p.miss_events[]|. as $m|($p.steps[$m.index] // $p.exhaustion) as $d|
      select(.resolution=="unresolved" or (.index==1 and .form==123) or $d.action=="job_value_copy")|
      {index,form,form_index,tier,rank,slot,entry,reason:.dependency.failure,action:$d.action,emitted:$d.emitted,source:$d.source,resolution}]
   }]})
