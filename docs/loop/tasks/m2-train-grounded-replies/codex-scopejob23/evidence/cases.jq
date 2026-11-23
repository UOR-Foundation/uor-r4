($manifest[0]|INDEX(.id)) as $m|
def names:"baseline","scope","job","both","correct","swapped";
map(. as $r|{id,factor_block,repeat_pair,family:.repeat_wording,scope:.scope_wording,job:.job_wording,location,owed,order,terminal_action,
 phrase:$m[.id].repeat_instruction,
 arms:([names as $a|.arms[$a][-1] as $p|$p.pending.reader_inference as $v|
 {key:$a,value:{bit:$v.bit,status:$v.status,scope_status:$v.scope_evidence.status,reference_status:$v.job_reference_evidence.status,
 consumed:(if $v!=null then $v.consumption.consumed_bit else $p.pending.intervention.consumption.consumed_bit end),
 gate:$p.pending.opportunity.second_period,exact:$p.exact,wrong:$p.wrong,branch:$p.branch_ok,read:$p.pending.opportunity.branch}}]|from_entries)}) as $rows|
 {examples:[$rows|group_by([.scope,.job,.family,.location,.owed,.order,.terminal_action])[]|first],
 errors:[$rows|map([.arms.baseline.wrong,.arms.scope.wrong,.arms.job.wrong,.arms.both.wrong,.arms.correct.wrong])|group_by(.)[]|{tuple:first,n:length}],
 evidence:[$rows|group_by([.family,.location,.scope,.job,.owed,.phrase,.arms.both.status,.arms.both.scope_status,.arms.both.reference_status])[]|
 {n:length,sample:first|{id,family,location,scope,job,owed,phrase,decision:.arms.both}}]}
