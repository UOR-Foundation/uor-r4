def short: if .==null then null else {index,action,emitted,source,incoming_cursor,lookup_cursor,entry} end;
def require($ok;$msg):if $ok then . else error($msg) end;
($summary[0]|INDEX(.id)) as $scored|($gold[0]|INDEX(.id)) as $gs|($span[0]|INDEX(.id)) as $ss|
($vocab[0].model.vocab|to_entries|INDEX(.value)) as $vocab|
def piece($id):if $id==null then null else $vocab[($id|tostring)].key end;
map(. as $r|$scored[.id] as $b|select($b!=null)|$gs[.id] as $g|$ss[.id] as $s|
 .baseline.passes as $ps|($ps|length) as $n|
 require(($n==1 or $n==2) and $ps[0].discarded==($n==2) and $ps[0].unresolved_missed==($n==2) and
   $ps[-1].discarded==false and $r.baseline.reply==$ps[-1].reply and
   all($ps[];.unresolved_missed==any(.miss_events[];.resolution=="unresolved"));"retry disposition")|
 {id,pair:$b.pair,ending:$b.ending,intent:$b.intent,wording:$b.wording,
  passes:[range(0;$n) as $k|$ps[$k] as $p|$b.passes[$k] as $z|$z.value_index as $i|
   $s.job_value_start as $lo|$s.job_period as $hi|
   (if $i==null then null else $i+$hi-$lo end) as $pi|
   (if $i==null then [] else [$p.steps[$i:$pi+1][]|short] end) as $reads|
   $z.first_wrong as $w|
   {exact:$z.exact,terminal:$z.terminal,unresolved:([$p.miss_events[]|select(.resolution=="unresolved")|. as $m|
      {index,form,slot,action:$p.steps[$m.index].action,entry,reason:.dependency.failure}]),
    first_wrong:(if $w==null then null else {index:$w.index,expected:$w.expected,actual:$w.actual,
       expected_piece:piece($w.expected),actual_piece:piece($w.actual),source:$w.step.source,action:$w.step.action,
       relative_to_entry:$w.relative,relative_to_period:(if $pi!=null then $w.index-$pi else null end)} end),
    entry:$z.value_index,is_source:$z.is_source,source_start:$lo,source_period:$hi,reads:$reads,
    consecutive:($i!=null and ($reads|map(.source))==[range($lo;$hi+1)] and ($reads|map(.emitted))==$g.job[3:]),
    copy_mode:$p.job_copy.mode,arm_index:$p.job_copy.arm_index,release:$p.job_copy.release,
    next:(if $pi==null then null else ($p.steps[$pi+1] // ($p.exhaustion|select(.index==$pi+1)) // null)|short end),
    entry_evidence:$p.copy_evidence.entry.outcome,advance_evidence:[$p.copy_evidence.advance[]?.outcome],
    is_evidence:$p.is_witness.outcome} ]})
