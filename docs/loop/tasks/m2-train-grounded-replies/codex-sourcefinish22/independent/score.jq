def require($ok;$why): if $ok then . else error($why) end;

def first_wrong($actual;$expected):
  ([range(0;([($actual|length),($expected|length)]|max)) |
    select($actual[.]!=$expected[.])][0]) as $at |
  if $at==null then null else {offset:$at,expected:$expected[$at],actual:$actual[$at]} end;

def branch_tape($at):
  {steps:.steps[:$at],miss_events:[.miss_events[]|select(.index<$at)],
   job_copy:(.job_copy|del(.next_lookup,.next_exhaustion)),
   direct_retry_evidence:(.direct_retry_evidence|del(.retry_event_ordinals)),
   copy_evidence:(.copy_evidence|del(.retry_event_ordinals)),
   original_lookup:.third_period.original_lookup,empty_read,retry_policy};

def lookup_witness($pass;$at):
  $pass.third_period as $branch | $branch.placements as $placed |
  $branch.state_lookup as $lookup | $branch.instruction_read as $read |
  $lookup.winner as $winner | $pass.steps[$at] as $step |
  ($placed|length)==2 and ($lookup.rows|length)==2 and
  ($placed|sort_by(.form)|map([.form,.entry,.right,.wrong,.status]))==
    [[1223,[1,0,0,0,1],2,0,"installed"],[1553,[1,0,0,0,617],2,0,"installed"]] and
  [$lookup.index,$lookup.incoming_cursor,$lookup.lookup_cursor]==
    [$at,$pass.job_copy.release.source,$pass.job_copy.release.source] and
  all($placed[]; . as $entry |
    [.history,.tail,.empty]==[$lookup.history,$lookup.ahead,$lookup.empty_read] and
    any($lookup.rows[]; .tier=="own" and .stage=="answer" and .present and .form==$entry.form and
      [.history,.tail,.empty]==[$entry.history,$entry.tail,$entry.empty] and
      (.entries|length)==1 and any(.entries[];
         [.entry,.right,.wrong,.status,.source]==[$entry.entry,2,0,"qualified",null]))) and
  $read.scan_across and $read.winner.installed_row and $read.winner.rank==0 and
  $read.carrier_order==$lookup.forms and
  ($read.winner|{form,entry,history,tail,token,source,empty})==
    ($winner|{form,entry,history,tail,token,source,empty}) and
  [$winner.form,$winner.token,$winner.source]==[$step.form,$step.emitted,$step.source] and
  [$winner.token,$winner.source]==[$branch.actual_token,$branch.actual_source];

def lineage($pass;$in;$expected;$branch;$first;$period):
  if $first==null or $period==null or $branch==null then false
  else
    ($pass.steps[$branch:($branch+($expected|length))]) as $segment |
    ($segment|map(.emitted))==$expected and
    ($segment[3:]|map(.source))==[range($first;$period+1)] and
    ($segment[3:]|map(.emitted))==$in.prompt[$first:($period+1)] and
    $segment[-1].emitted==16
  end;

def source_at($p;$i;$g;$s;$start):
  if lineage($p;$i;$g.job;$start;$s.job_value_start;$s.job_value_end) then
    {role:"job",first_source:$s.job_value_start,period_source:$s.job_value_end}
  elif lineage($p;$i;$g.home;$start;$s.home_value_start;$s.home_value_end) then
    {role:"home",first_source:$s.home_value_start,period_source:$s.home_value_end}
  else null end;

def slots($p;$i;$g;$s;$target):
  ([range(0;$target) | select($p.reply[.]==16)]) as $periods |
  [source_at($p;$i;$g;$s;0),
   (if $periods[0]==null then null else source_at($p;$i;$g;$s;$periods[0]+1) end)];

def resolve($slots;$ref):
  if $ref=="first" then $slots[0]
  elif $ref=="second" then $slots[1]
  else ($slots|map(select(.role==$ref))) as $matches |
    if ($matches|length)==1 then $matches[0] else null end
  end;

def operator_witness($event;$arm;$slots):
  $event.operator_only as $op | $event.plan.copy.reference as $ref |
  if $op==null then $event.selected==null and $event.effective==null
  else
    ($slots|reverse) as $reversed |
    resolve($slots;$ref) as $native |
    $op.native_slots==$slots and $op.reversed_slots==$reversed and
    $op.native_resolved==$native and $op.reversed_resolved==resolve($reversed;$ref) and
    $event.selected==$native and
    $event.effective==(if $arm=="defer-finish" then resolve($slots;"home")
      elif $arm=="wrong-address" and $native!=null then
        ([$slots[]|select(.!=null and .!=$native)][0])
      elif $arm=="wrong-address" then null else $native end)
  end;

def finish_witness($event;$p;$i):
  $event.release as $release | $event.finish_consumed_at as $consumed |
  $event.finish_queued_at as $queue | $event.effective as $source |
  $event.finish_eos as $eos |
  if $queue==null and $event.reads==[] then $consumed==null and $eos==null and $release==null
  else
    $source!=null and ($queue==null or $queue==$event.restore_index) and
    all($event.reads|to_entries[]; .key as $k | .value as $r |
      $r.source==($source.first_source+$k) and $r.index==($event.restore_index+3+$k) and
      $p.steps[$r.index].source==$r.source and $p.steps[$r.index].emitted==$r.token and
      $i.prompt[$r.source]==$r.token and
      (($r.token==16)==($r.source==$source.period_source))) and
    (if $release==null then $consumed==null and $eos==null
     else
       $release==$event.reads[-1] and [$release.source,$release.token]==[$source.period_source,16] and
       ($queue!=null or $consumed==null) and
       ($consumed==null or $consumed==($release.index+1)) and
       ($eos==null or
         [$eos.index,$eos.actual_token,$eos.actual_source]==[$consumed,$p.steps[$consumed].emitted,$p.steps[$consumed].source])
     end)
  end;

($refs[0]|INDEX(.id)) as $gold |
($spans[0]|INDEX(.id)) as $source |
($strict[0].rows|INDEX(.id)) as $inputs |
($frozen[0]|INDEX(.id)) as $control |
require(length==($gold|length) and (map(.id)|unique|length)==($gold|length);"complete unique output rows") |
map(. as $row | $gold[$row.id] as $g | $inputs[$row.id] as $i | $source[$row.id] as $s |
  $control[$row.id].baseline.passes as $frozen_phases |
  require($row.prompt==$i.prompt and $g!=null and $s!=null and $frozen_phases!=null;
    "same dispatch tape and independent annotations for "+$row.id) |
  $row.baseline.passes as $phases |
  require(($phases|length)==1 or ($phases|length)==2;"phase census "+$row.id) |
  require($row.baseline.reply==$phases[-1].reply and
    $row.baseline.empty_read_retry==(($phases|length)==2) and
    $phases[0].discarded==(($phases|length)==2) and $phases[-1].discarded==false and
    $phases[0].unresolved_missed==(($phases|length)==2) and
    all($phases[];.unresolved_missed==any(.miss_events[];.resolution=="unresolved"));
    "actual retry and returned tape "+$row.id) |
  ($g.prefix|length) as $target |
  {id:$row.id,arm:$arm,stratum:$g.stratum,order:$g.order,ending:$g.ending,wording:$g.wording,assignment:$g.assignment,
   value_pair:$g.value_pair,order_pair:$g.order_pair,contrast_pair:$g.contrast_pair,
   fourth_role:$g.fourth_role,target_offset:$target,retried:(($phases|length)==2),
   passes:[range(0;($phases|length)) as $n |
    $phases[$n] as $p | $frozen_phases[$n] as $f |
    require($p.empty_read==($n==1) and ($p.steps|map(.index))==[range(0;($p.reply|length))] and
      ($p.steps|map(.emitted))==$p.reply and (($p.terminal=="eos")==($p.reply[-1]==1)) and
      all($p.reply[:-1][];.!=1);"emitted IDs and first EOS for "+$row.id) |
    $p.job_copy.release as $period | $p.source_finish as $experiment |
    (if $period==null then null else $period.index+1 end) as $actual_target |
    ($p.reply[:$target]==$g.prefix and $actual_target==$target and
       $period.source==$s.job_value_end and $p.steps[$target-1].source==$s.job_value_end and
       $i.prompt[$s.job_value_end]==16) as $reached |
    (if $actual_target==null then null else lookup_witness($p;$actual_target) end) as $rows_valid |
    require($actual_target==null or $rows_valid;"inherited third-period installed rows and live winner for "+$row.id) |
    (if $f==null then null
     elif $actual_target==null then ($p.reply==$f.reply and $p.steps==$f.steps)
     else ($p|branch_tape($actual_target))==($f|branch_tape($actual_target)) and
       $p.third_period.placements==$f.third_period.placements end) as $prebranch_equal |
    require($f==null or $prebranch_equal;"treatment changed prebranch decode, evidence or physical placements for "+$row.id) |
    (if $actual_target==null then null else slots($p;$i;$g;$s;$actual_target) end) as $slots |
    require($experiment==null or
      ($actual_target==null and $experiment.restore_index==null) or
      ($actual_target==$experiment.restore_index and ($experiment.inventory[:2]|map(.physical))==$slots and
       operator_witness($experiment;$arm;$slots) and
       finish_witness($experiment;$p;$i));"source inventory, operator exchange or physical finish receipt for "+$row.id) |
    (lineage($p;$i;$g.home;$actual_target;$s.home_value_start;$s.home_value_end)) as $home |
    (lineage($p;$i;$g.job;$actual_target;$s.job_value_start;$s.job_value_end)) as $job |
    (if $job then "job" elif $home then "home" else null end) as $actual_role |
    (if $actual_role=="job" then $g.job|length elif $actual_role=="home" then $g.home|length else null end) as $copy_length |
    (if $copy_length==null then null else $actual_target+$copy_length end) as $eos_at |
    (if $eos_at==null then false else
      $p.steps[$eos_at].emitted==1 and $p.steps[$eos_at].form==1223 and $p.steps[$eos_at].entry==[1,0,0,0,1] and
      $p.steps[$eos_at].source==null and $p.steps[$eos_at].incoming_cursor==$p.steps[$eos_at-1].source end) as $copy_eos |
    {phase:$n,terminal:$p.terminal,reply:$p.reply,wrong:first_wrong($p.reply;$g.gold),
     exact:($p.terminal=="eos" and $p.reply==$g.gold),reached_expected_prefix:$reached,
     prefix_exact:($p.reply[:$target]==$g.prefix),actual_target:$actual_target,period:$period,
     prebranch_equal:$prebranch_equal,rows_valid:$rows_valid,winner:$p.third_period.instruction_read.winner,
     carry:$p.instruction_carry,first_two_physical_sources:$slots,actual_role:$actual_role,copy_eos:$copy_eos,
     deferred_eos:($copy_eos and $experiment.finish_consumed_at==$eos_at and $experiment.finish_eos.overlay_won==true and
       $experiment.finish_eos.lookup.winner.token==1),
     actual_release_step:(if $eos_at==null then null else $p.steps[$eos_at-1]|{index,source,emitted,action} end),
     actual_eos_step:(if $eos_at==null then null else $p.steps[$eos_at]|{index,form,entry,source,emitted,action,incoming_cursor} end),
     fourth_source_steps:(if $actual_target==null then [] else
       $p.steps[$actual_target:]|map({index,source,emitted,action,incoming_cursor}) end),
     experiment:$experiment,discarded:$p.discarded}
  ]}
)
